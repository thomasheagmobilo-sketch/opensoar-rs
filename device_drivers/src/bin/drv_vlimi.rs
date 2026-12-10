// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für device_drivers (Rust-Seite, w8b: Volkslogger + IMI); Format siehe vergleich/drv_vlimi.cpp.
use basis_core::time::BrokenDateTime;
use device_drivers::crc16::{update_crc16_ccitt, update_crc16_ccitt_byte, crc16_ccitt_table};
use device_drivers::imi_checksum::{crc16_checksum, fix_checksum};
use device_drivers::imi_message_parser::MessageParser;
use device_drivers::imi_types::TMsg;
use device_drivers::vl_grecord::Grecord;
use device_drivers::vl_util::{copy_padded, copy_padded_upper, copy_terminated_upper};
use device_drivers::vl_vlapihlp::{igc_filter, pressure2altitude, wordtoserno};
use device_drivers::vl_vlconv::{conv_dir, convert_gcs, DirEntry};
use device_drivers::imi_igc::{get_device_name, get_gps_name, get_sensor_name, write_fix, write_header, write_serial_number, write_signature, IgcState};
use device_drivers::imi_types::{SIZEOF_DECLARATION, SIZEOF_FIX, SIZEOF_SIGNATURE};
use device_drivers::imi_communication::{self as icom, ImiCtx};
use device_drivers::imi_protocol as ip;
use device_drivers::imi_device::ImiDevice;
use device_drivers::vl_device::{bulkrate_for, VolksloggerDevice};
use device_drivers::decl::{static_string, Declaration as DDecl, RecordedFlightInfo, RecordedFlightList};
use device_drivers::decl::{Shape, TurnPoint, Waypoint};
use device_drivers::imi_conversion::{angle_converter_value, convert_oz, convert_to_char, convert_to_date_time, convert_waypoint, TWaypoint};
use device_drivers::imi_types::SIZEOF_WAYPOINT;
use geo_core::GeoPoint;
use math_core::Angle;
use device_drivers::vl_dbbconv::{Dbb, FRM_BEG, SIZE as DBB_ALL};
use device_drivers::vl_vlapi2::{Database, DclWpt, Declaration, Pilot, Route, Wpt};
use device_drivers::port::{Env, PResult, Port, PortError, TimeoutClock, SEC};
use device_drivers::vl_protocol as proto;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::rc::Rc;

struct W(String);

impl W {
    fn u(&mut self, x: u64) {
        self.0.push_str(&format!("{:x} ", x));
    }
    fn i(&mut self, x: i64) {
        self.u(x as u64);
    }
    fn sb(&mut self, b: &[u8]) {
        self.0.push('s');
        for c in b {
            self.0.push_str(&format!("{:02x}", c));
        }
        self.0.push(' ');
    }
    fn dt(&mut self, t: &BrokenDateTime) {
        self.u(t.date.year as u64);
        self.u(t.date.month as u64);
        self.u(t.date.day as u64);
        self.i(t.date.day_of_week as i64);
        self.u(t.time.hour as u64);
        self.u(t.time.minute as u64);
        self.u(t.time.second as u64);
    }
    fn msg(&mut self, m: &TMsg) {
        self.u(m.sync_char1 as u64);
        self.u(m.sync_char2 as u64);
        self.u(m.sn as u64);
        self.u(m.msg_id as u64);
        self.u(m.parameter1 as u64);
        self.u(m.parameter2 as u64);
        self.u(m.parameter3 as u64);
        self.u(m.payload_size as u64);
        self.sb(&m.payload[..m.payload_size as usize]);
    }
}

fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return vec![];
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

type Args<'a> = Vec<&'a str>;

fn c_crc(w: &mut W, a: &Args) {
    let d = unhex(a[1]);
    let init: u16 = a[2].parse::<u64>().unwrap() as u16;
    w.u(update_crc16_ccitt(&d, init) as u64);
    let mut c = init;
    for &b in &d {
        c = update_crc16_ccitt_byte(b, c);
    }
    w.u(c as u64);
    w.u(c as u64);
}

fn c_crctab(w: &mut W, _a: &Args) {
    for i in 0..256 {
        w.u(crc16_ccitt_table()[i] as u64);
    }
}

fn c_icrc(w: &mut W, a: &Args) {
    let d = unhex(a[1]);
    w.u(crc16_checksum(&d) as u64);
    w.u(fix_checksum(&d) as u64);
}

fn c_imsg(w: &mut W, a: &Args) {
    let mut mp = MessageParser::new();
    mp.reset();
    for ch in a[1].split(',') {
        let d = unhex(ch);
        match mp.parse(&d) {
            None => w.0.push_str("- "),
            Some(m) => {
                w.0.push_str("m ");
                w.msg(&m);
            }
        }
    }
}

fn c_grec(w: &mut W, a: &Args) {
    let d = unhex(a[1]);
    let mut o = Vec::new();
    {
        let mut g = Grecord::new(&mut o);
        for &b in &d {
            g.update(b);
        }
        g.finish();
    }
    w.sb(&o);
}

fn c_vlconv(w: &mut W, a: &Args) {
    let mut d = unhex(a[1]);
    let len = d.len();
    d.resize(len + 64, if a[2] == "2" || a[2] == "3" { 0xff } else { 0x5a }); // Argument 2: 2/3 = Fuellbyte 0xff (wie read_bulk im Betrieb)
    let fill = a[2] == "1" || a[2] == "3";
    let mut o = Vec::new();
    let ret = convert_gcs(&mut o, &d, len, fill);
    w.u(ret as u64);
    w.sb(&o);
}

fn c_vldir(w: &mut W, a: &Args) {
    let mut d = unhex(a[1]);
    let len = d.len();
    d.resize(len + 64, 0x5a);
    let mut fl: Vec<DirEntry> = Vec::new();
    let ok = conv_dir(&mut fl, &d, len);
    w.u(ok as u64);
    w.u(fl.len() as u64);
    for e in &fl {
        w.u(e.serno as u64);
        w.dt(&e.firsttime);
        w.dt(&e.lasttime);
        w.i(e.recordingtime);
        w.i(e.takeoff as i64);
        w.sb(&e.pilot);
        w.sb(&e.competitionid);
        w.sb(&e.gliderid);
    }
}

fn c_igcf(w: &mut W, a: &Args) {
    let mut v = unhex(a[1]);
    igc_filter(&mut v);
    w.sb(&v);
}
fn c_w2s(w: &mut W, a: &Args) {
    w.sb(&wordtoserno(a[1].parse::<u64>().unwrap() as u32));
}
fn c_p2a(w: &mut W, a: &Args) {
    w.i(pressure2altitude(a[1].parse::<u64>().unwrap() as u32));
}
fn c_cpad(w: &mut W, a: &Args) {
    let s = unhex(a[1]);
    let n: usize = a[2].parse().unwrap();
    let mut dst = vec![b'Q'; n + 1];
    copy_padded(&mut dst, n, &s);
    w.sb(&dst);
}
fn c_cpadup(w: &mut W, a: &Args) {
    let s = unhex(a[1]);
    let n: usize = a[2].parse().unwrap();
    let mut dst = vec![b'Q'; n + 1];
    copy_padded_upper(&mut dst, n, &s);
    w.sb(&dst);
}
fn c_cterm(w: &mut W, a: &Args) {
    let mut src = unhex(a[1]);
    let n: usize = a[2].parse().unwrap();
    if src.len() < n {
        src.resize(n, b'Z');
    }
    let mut dst = vec![b'Q'; n + 2];
    copy_terminated_upper(&mut dst, &src, n);
    w.sb(&dst);
}

fn padded(d: Vec<u8>, n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    let k = d.len().min(n);
    b[..k].copy_from_slice(&d[..k]);
    b
}
fn c_ihdr(st: &mut IgcState, w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), SIZEOF_DECLARATION);
    let mut os = device_drivers::imi_out::Os::new();
    write_header(st, &mut os, &d, a[2].parse::<u64>().unwrap() as u8);
    w.sb(&os.buf);
}
fn c_ifix(st: &mut IgcState, w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), SIZEOF_FIX);
    let mut f = [0u8; SIZEOF_FIX];
    f.copy_from_slice(&d);
    let mut os = device_drivers::imi_out::Os::new();
    write_fix(st, &mut os, &f, a[2].parse::<i32>().unwrap() != 0, a[3].parse::<i32>().unwrap());
    w.sb(&os.buf);
}
fn c_isig(w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), SIZEOF_SIGNATURE);
    let mut os = device_drivers::imi_out::Os::new();
    write_signature(&mut os, &d, a[2].parse::<u64>().unwrap() as u16);
    w.sb(&os.buf);
}
fn c_isn(w: &mut W, a: &Args) {
    let mut os = device_drivers::imi_out::Os::new();
    write_serial_number(&mut os, a[1].parse::<u64>().unwrap() as u16);
    w.sb(&os.buf);
}
fn c_inames(w: &mut W, a: &Args) {
    let i = a[1].parse::<u32>().unwrap();
    w.sb(get_device_name(i).as_bytes());
    w.sb(get_gps_name(i).as_bytes());
    w.sb(get_sensor_name(i).as_bytes());
}

fn c_iang(w: &mut W, a: &Args) {
    w.u(angle_converter_value(Angle::degrees(a[1].parse::<f64>().unwrap())) as u64 & 0x1ffffff);
}
fn c_idt(w: &mut W, a: &Args) {
    let t = convert_to_date_time(a[1].parse::<u64>().unwrap() as u32);
    w.u(t.date.year as u64);
    w.u(t.date.month as u64);
    w.u(t.date.day as u64);
    w.u(t.time.hour as u64);
    w.u(t.time.minute as u64);
    w.u(t.time.second as u64);
}
fn c_ictc(w: &mut W, a: &Args) {
    let d = unhex(a[1]);
    let n = a[2].parse::<usize>().unwrap();
    let mut dst = vec![0x5au8; n];
    convert_to_char(&d, &mut dst, n);
    w.sb(&dst);
}
fn twp(pre: &str) -> TWaypoint {
    let d = padded(unhex(pre), SIZEOF_WAYPOINT);
    let mut t = TWaypoint::zeroed();
    t.raw.copy_from_slice(&d);
    t
}
fn c_iwp(w: &mut W, a: &Args) {
    let mut t = twp(a[1]);
    let wp = Waypoint {
        location: GeoPoint { longitude: Angle::degrees(a[2].parse::<f64>().unwrap()), latitude: Angle::degrees(a[3].parse::<f64>().unwrap()) },
        name: unhex(a[4]),
        shortname: vec![],
                elevation: None,
    };
    convert_waypoint(&wp, &mut t);
    w.sb(&t.raw);
}
fn c_ioz(w: &mut W, a: &Args) {
    let mut t = twp(a[1]);
    let wp = Waypoint { location: GeoPoint { longitude: Angle::zero(), latitude: Angle::zero() }, name: vec![], shortname: vec![], elevation: None };
    let mut tp = TurnPoint::new(wp);
    tp.shape = match a[2].parse::<i32>().unwrap() {
        0 => Shape::Cylinder,
        1 => Shape::Sector,
        2 => Shape::Line,
        _ => Shape::DaecKeyhole,
    };
    tp.radius = a[3].parse::<u64>().unwrap() as u32;
    convert_oz(&tp, a[4].parse::<i32>().unwrap() != 0, a[5].parse::<i32>().unwrap() != 0, &mut t);
    w.sb(&t.raw);
}

// ---------- Volkslogger vlapi2 / DBB ----------
fn cl(b: &[u8]) -> usize {
    b.iter().position(|&c| c == 0).unwrap_or(b.len())
}
fn dd(w: &mut W, x: f64) {
    w.u(x.to_bits());
}
fn dump_w(w: &mut W, x: &Wpt) {
    let n = cl(&x.name);
    w.sb(&x.name[..n]);
    dd(w, x.location.longitude.degrees_value());
    dd(w, x.location.latitude.degrees_value());
    w.u(x.typ as u64);
}
fn dump_dw(w: &mut W, x: &DclWpt) {
    dump_w(w, &x.wpt);
    w.u(x.lw as u64);
    w.u(x.rz as u64);
    w.u(x.rs as u64);
    w.u(x.ws as u64);
    w.u(x.oztyp as u64);
}
fn geo2(lon: &str, lat: &str) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon.parse::<f64>().unwrap_or(0.0)), Angle::degrees(lat.parse::<f64>().unwrap_or(0.0)))
}
fn set_name(dst: &mut [u8], hex: &str, n: usize) {
    let nm = unhex(hex);
    let k = nm.len().min(n);
    dst[..k].copy_from_slice(&nm[..k]);
}
fn c_vwpt(w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), 13);
    let mut x = Wpt::zeroed();
    x.get(&d);
    dump_w(w, &x);
    let mut o = [0x5au8; 13];
    x.put(&mut o);
    w.sb(&o);
}
fn c_vwptp(w: &mut W, a: &Args) {
    let mut x = Wpt::zeroed();
    set_name(&mut x.name, a[1], 6);
    x.location = geo2(a[2], a[3]);
    x.typ = a[4].parse::<u64>().unwrap() as u8;
    let mut o = [0x5au8; 13];
    x.put(&mut o);
    w.sb(&o);
}
fn c_vdwpt(w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), 16);
    let mut x = DclWpt::zeroed();
    x.get(&d);
    dump_dw(w, &x);
    let mut o = [0x5au8; 16];
    x.put(&mut o);
    w.sb(&o);
}
fn c_vdwptp(w: &mut W, a: &Args) {
    let mut x = DclWpt::zeroed();
    set_name(&mut x.wpt.name, a[1], 6);
    x.wpt.location = geo2(a[2], a[3]);
    x.wpt.typ = a[4].parse::<u64>().unwrap() as u8;
    x.oztyp = a[5].parse::<i64>().unwrap() as u8;
    x.lw = a[6].parse::<u64>().unwrap() as u32;
    x.rz = a[7].parse::<u64>().unwrap() as u32;
    x.rs = a[8].parse::<u64>().unwrap() as u32;
    x.ws = a[9].parse::<u64>().unwrap() as u32;
    let mut o = [0x5au8; 16];
    x.put(&mut o);
    w.sb(&o);
}
fn c_vroute(w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), 144);
    let mut r = Route::zeroed();
    r.get(&d);
    let n = cl(&r.name);
    w.sb(&r.name[..n]);
    for i in 0..10 {
        dump_w(w, &r.wpt[i]);
    }
    let mut o = [0x5au8; 144];
    r.put(&mut o);
    w.sb(&o);
}
fn c_vpilot(w: &mut W, a: &Args) {
    let d = padded(unhex(a[1]), 16);
    let mut p = Pilot::zeroed();
    p.get(&d);
    let n = cl(&p.name);
    w.sb(&p.name[..n]);
    let mut o = [0x5au8; 16];
    p.put(&mut o);
    w.sb(&o);
}
fn dump_dbb(w: &mut W, b: &Dbb) {
    w.u(b.dbcursor as u64);
    w.u(b.fdfcursor as u64);
    for i in 0..8 {
        let h = &b.header[i];
        w.u(h.dsanzahl as u64);
        w.u(h.dslaenge as u64);
        w.u(h.keylaenge as u64);
        w.u(h.dsfirst as u64);
        w.u(h.dslast as u64);
    }
    let mut hsh: u64 = 1469598103934665603;
    for i in 0..DBB_ALL {
        hsh ^= b.buffer[i] as u64;
        hsh = hsh.wrapping_mul(1099511628211);
    }
    w.u(hsh);
    w.sb(&b.buffer[..48]);
    w.sb(&b.buffer[FRM_BEG..FRM_BEG + 96]);
}
fn dump_decl(w: &mut W, d: &Declaration) {
    w.sb(&d.flightinfo.pilot);
    w.sb(&d.flightinfo.gliderid);
    w.sb(&d.flightinfo.glidertype);
    w.sb(&d.flightinfo.competitionclass);
    w.sb(&d.flightinfo.competitionid);
    dump_w(w, &d.flightinfo.homepoint);
    dump_dw(w, &d.task.startpoint);
    dump_dw(w, &d.task.finishpoint);
    w.u(d.task.nturnpoints as u64);
    for i in 0..12 {
        dump_dw(w, &d.task.turnpoints[i]);
    }
}
fn c_vdbb(w: &mut W, a: &Args) {
    let mut b0 = Dbb::new();
    let mut b1 = Dbb::new();
    let mut second = false;
    let mut db = Database::default();
    let mut decl = Declaration::zeroed();
    for op in a[1].split(';') {
        let f: Vec<&str> = op.split(':').collect();
        if f[0] == "x" {
            b1.buffer = b0.buffer.clone();
            continue;
        }
        if f[0] == "z" {
            if second {
                b1 = Dbb::new();
            } else {
                b0 = Dbb::new();
            }
            continue;
        }
        let cur: &mut Dbb = if second { &mut b1 } else { &mut b0 };
        match f[0] {
            "o" => cur.open_dbb(),
            "a" => {
                let d = padded(unhex(f[2]), 256);
                cur.add_ds(f[1].parse().unwrap(), &d);
            }
            "f" => {
                let n: usize = f[2].parse().unwrap();
                let d = padded(unhex(f[3]), n);
                cur.add_fdf(f[1].parse::<u32>().unwrap() as u8, n, &d);
            }
            "u" => {
                let d = unhex(f[2]);
                let k = cl(&d);
                cur.add_fdf_string_upper(f[1].parse::<u32>().unwrap() as u8, &d[..k]);
            }
            "c" => cur.close_db(f[1].parse().unwrap()),
            "p" => {
                let d = unhex(f[2]);
                let o: usize = f[1].parse().unwrap();
                cur.buffer[o..o + d.len()].copy_from_slice(&d);
            }
            "s" => w.i(cur.fdf_findfield(f[1].parse::<u32>().unwrap() as u8) as i64),
            "n" => second = true,
            "cf" => {
                db.copy_from(cur);
                w.u(db.wpts.len() as u64);
                for x in &db.wpts {
                    dump_w(w, x);
                }
                w.u(db.routes.len() as u64);
                for r in &db.routes {
                    let n = cl(&r.name).min(15);
                    w.sb(&r.name[..n]);
                    for j in 0..10 {
                        dump_w(w, &r.wpt[j]);
                    }
                }
                w.u(db.pilots.len() as u64);
                for p in &db.pilots {
                    let n = cl(&p.name).min(17);
                    w.sb(&p.name[..n]);
                }
            }
            "ct" => db.copy_to(cur),
            "dg" => {
                decl.get(cur);
                dump_decl(w, &decl);
            }
            "dp" => decl.put(cur),
            "ds" => {
                set_name(&mut decl.flightinfo.pilot, f[1], 64);
                set_name(&mut decl.flightinfo.gliderid, f[2], 7);
                set_name(&mut decl.flightinfo.glidertype, f[3], 12);
                set_name(&mut decl.flightinfo.competitionclass, f[4], 12);
                set_name(&mut decl.flightinfo.competitionid, f[5], 3);
                decl.flightinfo.homepoint.get(&padded(unhex(f[6]), 16));
                decl.task.startpoint.get(&padded(unhex(f[7]), 16));
                decl.task.finishpoint.get(&padded(unhex(f[8]), 16));
                decl.task.nturnpoints = f[9].parse::<u64>().unwrap() as u32;
                for (i, t) in f[10].split(',').enumerate() {
                    if i < 12 {
                        decl.task.turnpoints[i].get(&padded(unhex(t), 16));
                    }
                }
            }
            _ => {}
        }
    }
    let cur: &Dbb = if second { &b1 } else { &b0 };
    dump_dbb(w, cur);
    if second {
        dump_dbb(w, &b0);
    }
}

// ================= Port-Prüfstütze (ScriptPort), Gegenstück zu drv_vlimi.cpp =================
struct St {
    rx: VecDeque<u8>,
    ev: Vec<(u8, Vec<u8>)>,
    ei: usize,
    chunk: usize,
    werr: i64,
    wcount: i64,
    wpart: usize,
    baud: u32,
    can: i64,
    ccount: i64,
    cancelled: bool,
    log: String,
}
type Sh = Rc<RefCell<St>>;

fn hexs(b: &[u8]) -> String {
    b.iter().map(|c| format!("{:02x}", c)).collect()
}

fn lg(s: &Sh, t: &str) {
    let mut st = s.borrow_mut();
    st.log.push_str(t);
    st.log.push(' ');
}

fn sc_init(a: &Args) -> Sh {
    let mut st = St {
        rx: VecDeque::new(),
        ev: Vec::new(),
        ei: 0,
        chunk: usize::MAX,
        werr: 0,
        wcount: 0,
        wpart: 0,
        baud: 0,
        can: 0,
        ccount: 0,
        cancelled: false,
        log: String::new(),
    };
    if a[1] != "-" {
        for e in a[1].split(',') {
            let k = e.as_bytes()[0];
            let d = if k == b'R' || k == b'V' || k == b'P' { unhex(if e.len() > 1 { &e[1..] } else { "-" }) } else { Vec::new() };
            if k == b'P' {
                st.rx.extend(d);
            } else {
                st.ev.push((k, d));
            }
        }
    }
    BAD.store(false, std::sync::atomic::Ordering::Relaxed);
    if a[2] != "-" {
        for o in a[2].split(',') {
            let mut kv = o.split('=');
            let k = kv.next().unwrap();
            let v: i64 = kv.next().unwrap().parse().unwrap();
            match k {
                "chunk" => st.chunk = v as usize,
                "werr" => st.werr = v,
                "wpart" => st.wpart = v as usize,
                "baud" => st.baud = v as u32,
                "can" => st.can = v,
                "bad" => BAD.store(true, std::sync::atomic::Ordering::Relaxed),
                _ => {}
            }
        }
    }
    Rc::new(RefCell::new(st))
}

struct SPort(Sh);
struct SEnv(Sh);

impl Port for SPort {
    fn write(&mut self, src: &[u8]) -> PResult<usize> {
        let n;
        {
            let mut st = self.0.borrow_mut();
            st.wcount += 1;
            if st.werr != 0 && st.wcount == st.werr {
                return Err(PortError::Runtime("WERR".to_string()));
            }
            n = if st.wpart != 0 { st.wpart.min(src.len()) } else { src.len() };
        }
        lg(&self.0, &format!("X{}", hexs(&src[..n])));
        Ok(n)
    }
    fn drain(&mut self) -> bool {
        lg(&self.0, "D");
        true
    }
    fn flush(&mut self) {
        lg(&self.0, "F");
        self.0.borrow_mut().rx.clear();
    }
    fn set_baudrate(&mut self, baud: u32) {
        lg(&self.0, &format!("B{}", baud));
        self.0.borrow_mut().baud = baud;
    }
    fn get_baudrate(&self) -> u32 {
        self.0.borrow().baud
    }
    fn stop_rx_thread(&mut self) -> bool {
        lg(&self.0, "PR");
        true
    }
    fn start_rx_thread(&mut self) -> bool {
        lg(&self.0, "PP");
        true
    }
    fn get_state_ready(&self) -> bool {
        true
    }
    fn read(&mut self, dest: &mut [u8]) -> PResult<usize> {
        let n = {
            let st = self.0.borrow();
            st.rx.len().min(dest.len()).min(st.chunk)
        };
        lg(&self.0, &format!("r{}", n));
        let mut st = self.0.borrow_mut();
        for d in dest.iter_mut().take(n) {
            *d = st.rx.pop_front().unwrap();
        }
        Ok(n)
    }
    fn wait_read_raw(&mut self, t: i64) -> PResult<()> {
        lg(&self.0, &format!("W{}", t));
        let mut st = self.0.borrow_mut();
        if !st.rx.is_empty() {
            return Ok(());
        }
        if st.ei >= st.ev.len() {
            return Err(PortError::Runtime("SCRIPT_END".to_string()));
        }
        let (k, d) = st.ev[st.ei].clone();
        st.ei += 1;
        if k == b'V' {
            device_drivers::port::advance_clock(1_000_000_000_000);
            st.rx.extend(d);
            return Ok(());
        }
        if k == b'R' {
            st.rx.extend(d);
            return Ok(());
        }
        if k == b'A' {
            st.cancelled = true;
        }
        Err(PortError::Timeout("t".to_string()))
    }
}

impl Env for SEnv {
    fn is_cancelled(&self) -> bool {
        let c = {
            let mut st = self.0.borrow_mut();
            st.ccount += 1;
            if st.can != 0 && st.ccount >= st.can {
                st.cancelled = true;
            }
            st.cancelled
        };
        lg(&self.0, if c { "Y" } else { "n" });
        c
    }
    fn sleep(&mut self, d: i64) {
        lg(&self.0, &format!("S{}", d));
    }
    fn set_error_message(&mut self, _text: &[u8]) {}
    fn set_progress_range(&mut self, n: u32) {
        lg(&self.0, &format!("Pr{}", n));
    }
    fn set_progress_position(&mut self, n: u32) {
        lg(&self.0, &format!("Pp{}", n));
    }
}

fn fnv(p: &[u8]) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for &b in p {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

struct Gb {
    v: Vec<u8>,
    used: bool,
}
impl Gb {
    fn init(&mut self, n: &str) {
        self.v = vec![0xee; n.parse().unwrap()];
        self.used = true;
    }
}

thread_local! { static PRE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
fn runp<F>(w: &mut W, a: &Args, f: F)
where
    F: FnOnce(&mut SPort, &mut SEnv, &mut W, &mut Gb) -> PResult<()>,
{
    let sh = sc_init(a);
    let mut p = SPort(sh.clone());
    let mut e = SEnv(sh.clone());
    let mut gb = Gb { v: Vec::new(), used: false };
    let mut w2 = W(String::new());
    let r = f(&mut p, &mut e, &mut w2, &mut gb);
    let ex = match r {
        Ok(()) => "-".to_string(),
        Err(PortError::Timeout(_)) => "T".to_string(),
        Err(PortError::Cancelled) => "C".to_string(),
        Err(PortError::Runtime(m)) => format!("R{}", m),
    };
    if ex == "-" {
        w.0.push_str(&w2.0);
    }
    PRE.with(|x| { w.0.push_str(&x.borrow()); x.borrow_mut().clear(); });
    w.0.push('e');
    w.sb(ex.as_bytes());
    let st = sh.borrow();
    w.sb(st.log.as_bytes());
    w.u(st.rx.len() as u64);
    w.u(st.ei as u64);
    w.u(st.baud as u64);
    if gb.used {
        w.u(gb.v.len() as u64);
        w.u(fnv(&gb.v));
        w.sb(&gb.v[..gb.v.len().min(40)]);
    }
}

fn ns(s: &str) -> i64 {
    s.parse().unwrap()
}

fn c_pfw(w: &mut W, a: &Args) {
    let d = unhex(a[3]);
    runp(w, a, |p, e, _, _| p.full_write(&d, e, ns(a[4])));
}
fn c_pwb(w: &mut W, a: &Args) {
    let d = unhex(a[3]);
    runp(w, a, |p, _, _, _| {
        p.write_byte(d[0])?;
        p.write_byte(d[0])?;
        p.write(&d)?;
        Ok(())
    });
}
fn c_prb(w: &mut W, a: &Args) {
    runp(w, a, |p, _, w, _| {
        let b = p.read_byte()?;
        w.u(b as u64);
        Ok(())
    });
}
fn c_pff(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| p.full_flush(e, ns(a[3]), ns(a[4])));
}
fn c_pfr(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, gb| {
        gb.init(a[3]);
        if a.len() > 6 {
            p.full_read(&mut gb.v, e, ns(a[4]), ns(a[5]), ns(a[6]))
        } else {
            p.full_read_single(&mut gb.v, e, ns(a[4]))
        }
    });
}
fn c_pwr(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| p.wait_read(e, ns(a[3])));
}
fn c_pwar(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[3]);
        let n = if a.len() > 5 {
            p.wait_and_read_clock(&mut gb.v, e, TimeoutClock::new(ns(a[4])))?
        } else {
            p.wait_and_read(&mut gb.v, e, ns(a[4]))?
        };
        w.u(n as u64);
        Ok(())
    });
}
fn c_pexp(w: &mut W, a: &Args) {
    let d = unhex(a[3]);
    runp(w, a, |p, e, _, _| p.expect_string(&d, e, if a.len() > 4 { ns(a[4]) } else { 2 * SEC }));
}
fn c_pwfb(w: &mut W, a: &Args) {
    let d = unhex(a[3]);
    runp(w, a, |p, e, _, _| {
        p.wait_for_byte(d[0], e, ns(a[4]))?;
        p.wait_for_byte(d[0], e, ns(a[4]))
    });
}

// ---- Volkslogger-Protokoll ----
fn c_vreset(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| proto::reset_n(p, e, a[3].parse().unwrap()));
}
fn c_vhand(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| proto::handshake(p, e, ns(a[3])));
}
fn c_vconn(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| proto::connect(p, e, ns(a[3])));
}
fn c_vcf(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| proto::connect_and_flush(p, e, ns(a[3])));
}
fn c_vcmd(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let r = proto::send_command(p, e, a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap())?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vrst(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let r = proto::reset(p, e)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vsw(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let r = proto::send_command_switch_baud_rate(p, e, a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap())?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vsw2(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let r = proto::send_command_switch_baud_rate(p, e, a[3].parse().unwrap(), 0, a[4].parse().unwrap())?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vack(w: &mut W, a: &Args) {
    runp(w, a, |p, e, _, _| proto::wait_for_ack(p, e));
}
fn c_vrb(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[3]);
        let n = gb.v.len();
        let r = proto::read_bulk(p, e, &mut gb.v, n, if a.len() > 4 { ns(a[4]) } else { 0 })?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vwb(w: &mut W, a: &Args) {
    let d = unhex(a[3]);
    runp(w, a, |p, e, _, _| proto::write_bulk(p, e, &d));
}
fn c_vcrb(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[4]);
        let n = gb.v.len();
        let r = proto::send_command_read_bulk(p, e, a[3].parse().unwrap(), &mut gb.v, n, if a.len() > 5 { ns(a[5]) } else { 0 })?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vcrbb(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[6]);
        let n = gb.v.len();
        let r = proto::send_command_read_bulk_baud(
            p, a[3].parse().unwrap(), e, a[4].parse().unwrap(), a[5].parse().unwrap(), &mut gb.v, n,
            if a.len() > 7 { ns(a[7]) } else { 0 },
        )?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vcrbb2(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[5]);
        let n = gb.v.len();
        let r = proto::send_command_read_bulk_baud(p, a[3].parse().unwrap(), e, a[4].parse().unwrap(), 0, &mut gb.v, n, 0)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vcwb(w: &mut W, a: &Args) {
    let d = unhex(a[4]);
    runp(w, a, |p, e, w, _| {
        let r = proto::send_command_write_bulk(p, e, a[3].parse().unwrap(), &d)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vinfo(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[3]);
        let n = gb.v.len();
        let r = proto::read_info(p, e, &mut gb.v, n)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vrdb(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[4]);
        let n = gb.v.len();
        let r = proto::read_database(p, a[3].parse().unwrap(), e, &mut gb.v, n)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vwdb(w: &mut W, a: &Args) {
    let d = unhex(a[3]);
    runp(w, a, |p, e, w, _| {
        let r = proto::write_database(p, e, &d)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vflist(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[3]);
        let n = gb.v.len();
        let r = proto::read_flight_list(p, e, &mut gb.v, n)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_vrf(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[6]);
        let n = gb.v.len();
        let r = proto::read_flight(p, a[3].parse().unwrap(), e, a[4].parse().unwrap(), a[5] == "1", &mut gb.v, n)?;
        w.u(r as u64);
        Ok(())
    });
}
fn c_vall(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, gb| {
        gb.init(a[4]);
        let n = gb.v.len();
        let r = proto::read_all_flights(p, a[3].parse().unwrap(), e, &mut gb.v, n)?;
        w.i(r as i64);
        Ok(())
    });
}

// ---------- IMI: Kommunikation, Protokoll, Gerät über die Prüfstütze ----------
static BAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn tmpname() -> std::path::PathBuf {
    if let Ok(t) = std::env::var("VLIMI_DLPATH") && !t.is_empty() { return std::path::PathBuf::from(t); }
    if BAD.load(std::sync::atomic::Ordering::Relaxed) { return std::path::PathBuf::from("/nonexistent_w8b/x.igc"); }
    let d = match std::env::var("TMPDIR") {
        Ok(t) if !t.is_empty() => t,
        _ => if std::path::Path::new("/data/local/tmp").is_dir() { "/data/local/tmp".to_string() } else { "/tmp".to_string() },
    };
    std::path::PathBuf::from(format!("{}/vlimi_dl_{}.igc", d, std::process::id()))
}
fn dump_list(w: &mut W, l: &RecordedFlightList) {
    w.u(l.v.len() as u64);
    for f in &l.v {
        w.u(f.date.year as u64); w.u(f.date.month as u64); w.u(f.date.day as u64);
        w.u(f.start_time.hour as u64); w.u(f.start_time.minute as u64); w.u(f.start_time.second as u64);
        w.u(f.end_time.hour as u64); w.u(f.end_time.minute as u64); w.u(f.end_time.second as u64);
        w.u(f.imi as u64);
    }
}
fn dump_list_v(w: &mut W, l: &RecordedFlightList) {
    w.u(l.v.len() as u64);
    for f in &l.v {
        w.u(f.date.year as u64); w.u(f.date.month as u64); w.u(f.date.day as u64);
        w.u(f.start_time.hour as u64); w.u(f.start_time.minute as u64); w.u(f.start_time.second as u64);
        w.u(f.end_time.hour as u64); w.u(f.end_time.minute as u64); w.u(f.end_time.second as u64);
        w.u(f.volkslogger as u64);
    }
}
fn mkdecl(a: &Args, i0: usize) -> DDecl {
    let mut d = DDecl::new();
    d.pilot_name = static_string(&unhex(a[i0]), 64);
    d.aircraft_type = static_string(&unhex(a[i0 + 1]), 32);
    d.aircraft_registration = static_string(&unhex(a[i0 + 2]), 32);
    d.competition_id = static_string(&unhex(a[i0 + 3]), 8);
    if a[i0 + 4] != "-" {
        for tp in a[i0 + 4].split(';') {
            let f: Vec<&str> = tp.split(',').collect();
            let wp = Waypoint {
                location: GeoPoint { longitude: Angle::degrees(f[1].parse::<f64>().unwrap()), latitude: Angle::degrees(f[2].parse::<f64>().unwrap()) },
                name: unhex(f[0]),
                shortname: vec![],
                elevation: None,
            };
            let mut t = TurnPoint::new(wp);
            t.shape = match f[3].parse::<i32>().unwrap() { 0 => Shape::Cylinder, 1 => Shape::Sector, 2 => Shape::Line, _ => Shape::DaecKeyhole };
            t.radius = f[4].parse::<u64>().unwrap() as u32;
            d.turnpoints.push(t);
        }
    }
    d
}
fn dl_out(w: &mut W) {
    let fnm = tmpname();
    let c = std::fs::read(&fnm).unwrap_or_default();
    let mut t = W(String::new());
    t.sb(&c);
    PRE.with(|x| x.borrow_mut().push_str(&t.0));
    let _ = &w;
    let _ = std::fs::remove_file(&fnm);
}
fn mkfi(a: &Args, i: usize) -> RecordedFlightInfo {
    RecordedFlightInfo {
        date: basis_core::time::BrokenDate { year: 0, month: 0, day: 0, day_of_week: 0 },
        start_time: basis_core::time::BrokenTime { hour: 0, minute: 0, second: 0 },
        end_time: basis_core::time::BrokenTime { hour: 0, minute: 0, second: 0 },
        imi: a[i].parse::<u64>().unwrap() as u32,
        volkslogger: 0,
        flarm: 0,
        cai302: 0,
        nano_filename: [0; 16],
        lx_eos_flight_id: 0,
        lx_eos_file_size: 0,
    }
}
fn p8(s: &str) -> u8 { s.parse::<u64>().unwrap() as u8 }
fn p16(s: &str) -> u16 { s.parse::<u64>().unwrap() as u16 }
fn c_isend(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    let d = unhex(a[5]);
    runp(w, a, |p, e, _, _| {
        ctx.serial_number = p16(a[3]);
        icom::send(ctx, p, e, p8(a[4]), &d, p8(a[6]), p16(a[7]), p16(a[8]))
    });
}
fn c_ircv(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let m = icom::receive(p, e, ns(a[3]), a[4].parse().unwrap())?;
        w.msg(&m);
        Ok(())
    });
}
fn c_isr(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    let d = unhex(a[5]);
    runp(w, a, |p, e, w, _| {
        ctx.serial_number = p16(a[3]);
        let m = icom::send_ret(ctx, p, e, p8(a[4]), &d, p8(a[6]), p16(a[7]), p8(a[8]), p16(a[9]), p16(a[10]), ns(a[11]), a[12].parse().unwrap())?;
        w.msg(&m);
        Ok(())
    });
}
fn c_iflash(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    runp(w, a, |p, e, w, gb| {
        ctx.serial_number = p16(a[3]);
        gb.init(a[5]);
        let r = icom::flash_read(ctx, p, &mut gb.v, a[4].parse().unwrap(), a[5].parse().unwrap(), e)?;
        w.i(r as i64);
        Ok(())
    });
}
fn c_iconn(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    runp(w, a, |p, e, w, _| {
        ctx.serial_number = p16(a[3]);
        let r = ip::connect(ctx, p, e)?;
        w.i(r as i64);
        w.u(ctx.serial_number as u64);
        Ok(())
    });
}
fn c_idis(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    runp(w, a, |p, e, _, _| {
        ctx.serial_number = p16(a[3]);
        ip::disconnect(ctx, p, e)
    });
}
fn c_idecl(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    runp(w, a, |p, e, _, _| {
        ctx.serial_number = p16(a[3]);
        ip::declaration_write(ctx, p, &mkdecl(a, 4), e)
    });
}
fn c_ilist(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    runp(w, a, |p, e, w, _| {
        ctx.serial_number = p16(a[3]);
        let mut l = RecordedFlightList::default();
        let r = ip::read_flight_list(ctx, p, &mut l, e)?;
        w.i(r as i64);
        dump_list(w, &l);
        Ok(())
    });
}
fn c_idl(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    runp(w, a, |p, e, w, _| {
        ctx.serial_number = p16(a[3]);
        let f = mkfi(a, 4);
        let fnm = tmpname();
        let _ = std::fs::remove_file(&fnm);
        let r = ip::flight_download(ctx, p, &f, &fnm, e);
        match r {
            Ok(v) => { w.i(v as i64); dl_out(w); }
            Err(e) => { dl_out(w); return Err(e); }
        }
        Ok(())
    });
}
fn c_ibos(w: &mut W, a: &Args) {
    use device_drivers::imi_out::{FileOut, Os};
    let fnm = tmpname();
    let _ = std::fs::remove_file(&fnm);
    let mut ex = "-".to_string();
    {
        let r: Result<(), String> = (|| {
            let fos = FileOut::create(&fnm)?;
            let mut bos = Os::with_file(fos);
            let mut k: u32 = 0;
            for t in a[1].split(',') {
                if t == "F" { bos.flush(); bos.check()?; continue; }
                let n: usize = t.parse().unwrap();
                let v: Vec<u8> = (0..n).map(|j| (k.wrapping_mul(7).wrapping_add(j as u32)) as u8).collect();
                k += 1;
                bos.extend_from_slice(&v);
                bos.check()?;
            }
            if a[2] == "c" { bos.commit()?; }
            Ok(())
        })();
        if let Err(m) = r { ex = format!("R{}", m); }
    }
    w.sb(ex.as_bytes());
    let c = std::fs::read(&fnm).unwrap_or_default();
    w.u(c.len() as u64);
    w.u(fnv(&c));
    let mut t = fnm.as_os_str().to_os_string();
    t.push(".tmp");
    w.u(std::path::Path::new(&t).exists() as u64);
    let _ = std::fs::remove_file(&fnm);
}
fn c_idevlist(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    let mut dev = ImiDevice::new();
    std::mem::swap(&mut dev.ctx.igc, &mut ctx.igc);
    runp(w, a, |p, e, w, _| {
        let mut l = RecordedFlightList::default();
        let r = dev.read_flight_list(p, &mut l, e)?;
        w.i(r as i64);
        dump_list(w, &l);
        Ok(())
    });
    std::mem::swap(&mut dev.ctx.igc, &mut ctx.igc);
}
fn c_idevdl(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    let mut dev = ImiDevice::new();
    std::mem::swap(&mut dev.ctx.igc, &mut ctx.igc);
    runp(w, a, |p, e, w, _| {
        let f = mkfi(a, 3);
        let fnm = tmpname();
        let _ = std::fs::remove_file(&fnm);
        let r = dev.download_flight(p, &f, &fnm, e);
        match r {
            Ok(v) => { w.i(v as i64); dl_out(w); }
            Err(e) => { dl_out(w); return Err(e); }
        }
        Ok(())
    });
    std::mem::swap(&mut dev.ctx.igc, &mut ctx.igc);
}
fn c_idevdecl(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    let mut dev = ImiDevice::new();
    std::mem::swap(&mut dev.ctx.igc, &mut ctx.igc);
    runp(w, a, |p, e, w, _| {
        let r = dev.declare(p, &mkdecl(a, 3), e)?;
        w.i(r as i64);
        Ok(())
    });
    std::mem::swap(&mut dev.ctx.igc, &mut ctx.igc);
}
fn c_idevenable(w: &mut W, a: &Args, ctx: &mut ImiCtx) {
    let mut dev = ImiDevice::new();
    dev.ctx.serial_number = p16(a[3]);
    let _ = ctx;
    runp(w, a, |p, e, w, _| {
        let r = dev.enable_nmea(p, e)?;
        w.i(r as i64);
        Ok(())
    });
}

// ---------- VolksloggerDevice über die Prüfstütze ----------
fn mkfv(a: &Args, i: usize) -> RecordedFlightInfo {
    let mut f = mkfi(a, i);
    f.imi = 0;
    f.volkslogger = p8(a[i]);
    f
}
fn vdl_run(w: &mut W, p: &mut SPort, e: &mut SEnv, bulk: u32, f: &RecordedFlightInfo, file_ok: bool) -> PResult<()> {
    let fnm = tmpname();
    let _ = std::fs::remove_file(&fnm);
    let mut dev = VolksloggerDevice::new(bulk);
    let mut out: Vec<u8> = Vec::new();
    let r = dev.download_flight(p, f, file_ok, &mut out, e);
    if file_ok {
        let _ = std::fs::write(&fnm, &out);
    }
    match r {
        Ok(v) => { w.i(v as i64); if file_ok { dl_out(w); } Ok(()) }
        Err(er) => { if file_ok { dl_out(w); } Err(er) }
    }
}
fn c_vdevlist(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let mut dev = VolksloggerDevice::new(9600);
        let mut l = RecordedFlightList::default();
        let r = dev.read_flight_list(p, &mut l, e)?;
        w.i(r as i64);
        dump_list_v(w, &l);
        Ok(())
    });
}
fn c_vdevdl(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let f = mkfv(a, 4);
        vdl_run(w, p, e, a[3].parse::<u64>().unwrap() as u32, &f, a[5] == "1")
    });
}
fn c_vregdl(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let b = bulkrate_for(a[3].parse::<u64>().unwrap() as u32, a[4].parse::<u64>().unwrap() as u32);
        let f = mkfv(a, 5);
        vdl_run(w, p, e, b, &f, true)
    });
}
fn c_nmea(w: &mut W, a: &Args) {
    use device_drivers::Device;
    use nmea::info::NmeaInfo;
    let line = unhex(a[2]);
    let mut info = NmeaInfo::zeroed();
    info.reset();
    info.clock = basis_core::TimeStamp::new(1.25);
    let r = if a[1] == "v" {
        let mut dev = VolksloggerDevice::new(9600);
        dev.parse_nmea(&line, &mut info)
    } else {
        let mut dev = ImiDevice::new();
        dev.parse_nmea(&line, &mut info)
    };
    w.i(r as i64);
    w.i(info.pressure_altitude_available.is_valid() as i64);
    w.u(info.pressure_altitude.to_bits());
    w.i(info.pressure_altitude_weak as i64);
}
fn c_vdevdecl(w: &mut W, a: &Args) {
    runp(w, a, |p, e, w, _| {
        let mut dev = VolksloggerDevice::new(a[3].parse::<u64>().unwrap() as u32);
        let dc = mkdecl(a, 5);
        let r = if a[4] == "-" {
            dev.declare(p, &dc, None, e)?
        } else {
            let f: Vec<&str> = a[4].split(',').collect();
            let wp = Waypoint {
                location: GeoPoint { longitude: Angle::degrees(f[1].parse::<f64>().unwrap()), latitude: Angle::degrees(f[2].parse::<f64>().unwrap()) },
                name: unhex(f[0]),
                shortname: vec![],
                elevation: None,
            };
            dev.declare(p, &dc, Some(&wp), e)?
        };
        w.i(r as i64);
        Ok(())
    });
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut o = std::io::BufWriter::new(stdout.lock());
    let mut ctx = ImiCtx::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let a: Args = line.split_whitespace().collect();
        let mut w = W(String::new());
        if a.is_empty() {
            let _ = writeln!(o);
            continue;
        }
        match a[0] {
            "crc" => c_crc(&mut w, &a),
            "crctab" => c_crctab(&mut w, &a),
            "icrc" => c_icrc(&mut w, &a),
            "imsg" => c_imsg(&mut w, &a),
            "grec" => c_grec(&mut w, &a),
            "vlconv" => c_vlconv(&mut w, &a),
            "vldir" => c_vldir(&mut w, &a),
            "igcf" => c_igcf(&mut w, &a),
            "w2s" => c_w2s(&mut w, &a),
            "p2a" => c_p2a(&mut w, &a),
            "ihdr" => c_ihdr(&mut ctx.igc, &mut w, &a),
            "ifix" => c_ifix(&mut ctx.igc, &mut w, &a),
            "isig" => c_isig(&mut w, &a),
            "isn" => c_isn(&mut w, &a),
            "inames" => c_inames(&mut w, &a),
            "iang" => c_iang(&mut w, &a),
            "idt" => c_idt(&mut w, &a),
            "ictc" => c_ictc(&mut w, &a),
            "iwp" => c_iwp(&mut w, &a),
            "ioz" => c_ioz(&mut w, &a),
            "vwpt" => c_vwpt(&mut w, &a),
            "vwptp" => c_vwptp(&mut w, &a),
            "vdwpt" => c_vdwpt(&mut w, &a),
            "vdwptp" => c_vdwptp(&mut w, &a),
            "vroute" => c_vroute(&mut w, &a),
            "vpilot" => c_vpilot(&mut w, &a),
            "vdbb" => c_vdbb(&mut w, &a),
            "pfw" => c_pfw(&mut w, &a),
            "pwb" => c_pwb(&mut w, &a),
            "prb" => c_prb(&mut w, &a),
            "pff" => c_pff(&mut w, &a),
            "pfr" => c_pfr(&mut w, &a),
            "pwr" => c_pwr(&mut w, &a),
            "pwar" => c_pwar(&mut w, &a),
            "pexp" => c_pexp(&mut w, &a),
            "pwfb" => c_pwfb(&mut w, &a),
            "vreset" => c_vreset(&mut w, &a),
            "vhand" => c_vhand(&mut w, &a),
            "vconn" => c_vconn(&mut w, &a),
            "vcf" => c_vcf(&mut w, &a),
            "vcmd" => c_vcmd(&mut w, &a),
            "vrst" => c_vrst(&mut w, &a),
            "vsw" => c_vsw(&mut w, &a),
            "vsw2" => c_vsw2(&mut w, &a),
            "vack" => c_vack(&mut w, &a),
            "vrb" => c_vrb(&mut w, &a),
            "vwb" => c_vwb(&mut w, &a),
            "vcrb" => c_vcrb(&mut w, &a),
            "vcrbb" => c_vcrbb(&mut w, &a),
            "vcrbb2" => c_vcrbb2(&mut w, &a),
            "vcwb" => c_vcwb(&mut w, &a),
            "vinfo" => c_vinfo(&mut w, &a),
            "vrdb" => c_vrdb(&mut w, &a),
            "vwdb" => c_vwdb(&mut w, &a),
            "vflist" => c_vflist(&mut w, &a),
            "vrf" => c_vrf(&mut w, &a),
            "vall" => c_vall(&mut w, &a),
            "pfws" => c_pfw(&mut w, &a),
            "isend" => c_isend(&mut w, &a, &mut ctx),
            "ircv" => c_ircv(&mut w, &a),
            "isr" => c_isr(&mut w, &a, &mut ctx),
            "iflash" => c_iflash(&mut w, &a, &mut ctx),
            "iconn" => c_iconn(&mut w, &a, &mut ctx),
            "idis" => c_idis(&mut w, &a, &mut ctx),
            "idecl" => c_idecl(&mut w, &a, &mut ctx),
            "ilist" => c_ilist(&mut w, &a, &mut ctx),
            "idl" => c_idl(&mut w, &a, &mut ctx),
            "ibos" => c_ibos(&mut w, &a),
            "idevlist" => c_idevlist(&mut w, &a, &mut ctx),
            "idevdl" => c_idevdl(&mut w, &a, &mut ctx),
            "idevdecl" => c_idevdecl(&mut w, &a, &mut ctx),
            "vdevlist" => c_vdevlist(&mut w, &a),
            "vdevdl" => c_vdevdl(&mut w, &a),
            "vregdl" => c_vregdl(&mut w, &a),
            "vdevdecl" => c_vdevdecl(&mut w, &a),
            "nmea" => c_nmea(&mut w, &a),
            "idevenable" => c_idevenable(&mut w, &a, &mut ctx),
            "cpad" => c_cpad(&mut w, &a),
            "cpadup" => c_cpadup(&mut w, &a),
            "cterm" => c_cterm(&mut w, &a),
            _ => {
                let _ = writeln!(o, "?");
                continue;
            }
        }
        let _ = writeln!(o, "{}", w.0);
    }
    // extra_vlimi.sh setzt ein Dateigroessenlimit (ulimit -S -f); die Abdeckungsdatei (profraw) darf davon nicht abgeschnitten werden
    let _ = o.flush();
    raise_fsize_limit();
}

fn raise_fsize_limit() {
    #[repr(C)]
    struct RLimit {
        cur: u64,
        max: u64,
    }
    unsafe extern "C" {
        fn getrlimit(resource: i32, rlp: *mut RLimit) -> i32;
        fn setrlimit(resource: i32, rlp: *const RLimit) -> i32;
    }
    const RLIMIT_FSIZE: i32 = 1;
    unsafe {
        let mut r = RLimit { cur: 0, max: 0 };
        if getrlimit(RLIMIT_FSIZE, &mut r) == 0 {
            r.cur = r.max;
            let _ = setrlimit(RLIMIT_FSIZE, &r);
        }
    }
}
