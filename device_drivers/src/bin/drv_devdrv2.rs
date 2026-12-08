// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8c, Rust-Seite; Zeilenformat und Skriptsprache siehe vergleich/drv_devdrv2.cpp.
use basis_core::time::{BrokenDate, BrokenTime};
use device_drivers::decl::{static_string, Declaration, RecordedFlightInfo, RecordedFlightList, Waypoint};
use device_drivers::flarm::{copy_clean_flarm_string, FlarmDevice, Mode};
use device_drivers::flarm_binary::*;
use device_drivers::port::*;
use device_drivers::Device;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;
use std::cell::Cell;
use std::io::BufRead;
use std::sync::atomic::{AtomicU64, Ordering};

const STOP_MSG: &str = "\u{1}HARNESS_STOP";
static SLEEP_MS: AtomicU64 = AtomicU64::new(0);
fn counting_sleep(ms: u32) {
    SLEEP_MS.fetch_add(ms as u64, Ordering::Relaxed);
}

fn hexs(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|c| format!("{:02x}", c)).collect()
}
fn unhex(t: &str) -> Vec<u8> {
    if t == "-" {
        return vec![];
    }
    let b = t.as_bytes();
    let mut r = vec![];
    let mut i = 0;
    while i + 1 < b.len() {
        r.push(u8::from_str_radix(&t[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}
fn hnum(t: &str) -> u64 {
    if t == "-" { 0 } else { u64::from_str_radix(t, 16).unwrap_or(0) }
}
fn cz(mut v: Vec<u8>) -> Vec<u8> {
    if let Some(p) = v.iter().position(|&c| c == 0) {
        v.truncate(p);
    }
    v
}
fn dnum(t: &str) -> u64 {
    t.parse::<u64>().unwrap_or(0)
}
fn crc_ref(d: &[u8]) -> u16 {
    let mut c: u16 = 0;
    for &b in d {
        c ^= (b as u16) << 8;
        for _ in 0..8 {
            c = if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 };
        }
    }
    c
}
fn esc(s: &[u8]) -> Vec<u8> {
    let mut r = vec![];
    for &c in s {
        match c {
            0x73 => r.extend_from_slice(&[0x78, 0x31]),
            0x78 => r.extend_from_slice(&[0x78, 0x55]),
            _ => r.push(c),
        }
    }
    r
}
fn le16(v: u32) -> [u8; 2] {
    [(v & 255) as u8, ((v >> 8) & 255) as u8]
}

#[derive(Clone, Default)]
struct Seg {
    kind: u8,
    bytes: Vec<u8>,
    typ: u32,
    seqoff: u32,
    crcxor: u32,
    lenxor: u32,
    ver: u32,
    hseq: u32,
    extra: Vec<u8>,
}

fn parse_script(rx: &str) -> Vec<Seg> {
    let mut out: Vec<Seg> = vec![];
    if rx == "-" {
        return out;
    }
    let mut rep_at = usize::MAX;
    let mut rep_n = 1u32;
    for p in rx.split('/') {
        let kind = if p.is_empty() { b'b' } else { p.as_bytes()[0] };
        let mut s = Seg { kind, typ: 0xA0, ..Default::default() };
        if kind == b'R' {
            rep_at = out.len();
            rep_n = p[1..].parse().unwrap_or(0);
            continue;
        }
        if kind == b'A' {
            s.seqoff = p[1..].parse().unwrap_or(0);
        } else if kind == b'b' || kind == b'e' {
            s.bytes = unhex(if p.is_empty() { "-" } else { &p[1..] });
        } else if kind == b'f' || kind == b'g' {
            let mut f: Vec<&str> = p[1..].split(',').collect();
            while f.len() < 7 {
                f.push("-");
            }
            s.typ = if f[0] == "-" { 0xA0 } else { hnum(f[0]) as u32 };
            s.seqoff = hnum(f[1]) as u32;
            s.extra = unhex(f[2]);
            s.crcxor = hnum(f[3]) as u32;
            s.lenxor = hnum(f[4]) as u32;
            s.ver = hnum(f[5]) as u32;
            s.hseq = hnum(f[6]) as u32;
        }
        out.push(s);
    }
    if rep_at < out.len() {
        let tail: Vec<Seg> = out[rep_at..].to_vec();
        out.truncate(rep_at);
        for _ in 0..rep_n {
            out.extend(tail.iter().cloned());
        }
    }
    out
}

struct SPort {
    segs: Vec<Seg>,
    si: usize,
    buf: Vec<u8>,
    bp: usize,
    cs: Vec<usize>,
    ci: usize,
    ws: usize,
    wadv: i64,
    wfail: u32,
    rfail: u32,
    wcnt: u32,
    rcnt: u32,
    zero_mark: bool,
    tx: Vec<u8>,
    waits: u32,
    init_seq: u32,
    stops: i32,
    starts: i32,
    flushes: i32,
    drains: i32,
    baud: u32,
}

impl SPort {
    fn lastseq(&self) -> u32 {
        let p = match self.tx.iter().rposition(|&c| c == 0x73) {
            Some(p) => p,
            None => return self.init_seq,
        };
        let mut b: Vec<u8> = vec![];
        let mut i = p + 1;
        while i < self.tx.len() && b.len() < 8 {
            if self.tx[i] == 0x78 && i + 1 < self.tx.len() {
                let n = self.tx[i + 1];
                b.push(if n == 0x31 { 0x73 } else if n == 0x55 { 0x78 } else { n });
                i += 1;
            } else {
                b.push(self.tx[i]);
            }
            i += 1;
        }
        if b.len() < 5 {
            return self.init_seq;
        }
        b[3] as u32 | ((b[4] as u32) << 8)
    }
    fn build(&self, s: &Seg) -> Vec<u8> {
        let mut payload: Vec<u8> = vec![];
        if s.kind == b'f' {
            payload.extend_from_slice(&le16(self.lastseq().wrapping_add(s.seqoff)));
        }
        payload.extend_from_slice(&s.extra);
        let mut h: Vec<u8> = vec![];
        h.extend_from_slice(&le16(((8 + payload.len()) as u32) ^ s.lenxor));
        h.push(s.ver as u8);
        h.extend_from_slice(&le16(s.hseq));
        h.push(s.typ as u8);
        let mut hp = h.clone();
        hp.extend_from_slice(&payload);
        let crc = (crc_ref(&hp) as u32) ^ s.crcxor;
        h.extend_from_slice(&le16(crc));
        h.extend_from_slice(&payload);
        let mut r = vec![0x73u8];
        r.extend_from_slice(&esc(&h));
        r
    }
}

impl Port for SPort {
    fn write(&mut self, src: &[u8]) -> PResult<usize> {
        self.waits += 1;
        if self.waits > 3000 {
            return Err(runtime(STOP_MSG));
        }
        if self.wfail != 0 {
            self.wcnt += 1;
            if self.wcnt == self.wfail {
                return Err(runtime("w8c write failed"));
            }
        }
        let mut n = src.len();
        if self.ws != 0 && n > self.ws {
            n = self.ws;
        }
        advance_clock(self.wadv * MS);
        self.tx.extend_from_slice(&src[..n]);
        Ok(n)
    }
    fn get_state_ready(&self) -> bool {
        true
    }
    fn drain(&mut self) -> bool {
        self.drains += 1;
        true
    }
    fn flush(&mut self) {
        self.flushes += 1;
    }
    fn set_baudrate(&mut self, b: u32) {
        self.baud = b;
    }
    fn get_baudrate(&self) -> u32 {
        self.baud
    }
    fn stop_rx_thread(&mut self) -> bool {
        self.stops += 1;
        true
    }
    fn start_rx_thread(&mut self) -> bool {
        self.starts += 1;
        true
    }
    fn read(&mut self, dest: &mut [u8]) -> PResult<usize> {
        if self.rfail != 0 {
            self.rcnt += 1;
            if self.rcnt == self.rfail {
                return Err(runtime("w8c read failed"));
            }
        }
        if self.zero_mark {
            self.zero_mark = false;
            return Ok(0);
        }
        let mut n = dest.len().min(self.buf.len() - self.bp);
        if !self.cs.is_empty() {
            let c = self.cs[self.ci % self.cs.len()];
            self.ci += 1;
            if c > 0 && n > c {
                n = c;
            }
        }
        dest[..n].copy_from_slice(&self.buf[self.bp..self.bp + n]);
        self.bp += n;
        Ok(n)
    }
    fn wait_read_raw(&mut self, _timeout: i64) -> PResult<()> {
        self.waits += 1;
        if self.waits > 3000 {
            return Err(runtime(STOP_MSG));
        }
        while self.bp == self.buf.len() {
            if self.si == self.segs.len() {
                return Err(timeout("Port read timeout"));
            }
            let s = self.segs[self.si].clone();
            self.si += 1;
            if s.kind == b'T' {
                return Err(timeout("Port read timeout"));
            }
            if s.kind == b'A' {
                advance_clock(s.seqoff as i64 * MS);
                continue;
            }
            if s.kind == b'Z' {
                self.zero_mark = true;
                return Ok(());
            }
            self.bp = 0;
            self.buf = match s.kind {
                b'b' => s.bytes.clone(),
                b'e' => esc(&s.bytes),
                _ => self.build(&s),
            };
        }
        Ok(())
    }
}

struct SEnv {
    calls: Cell<i32>,
    cancel_after: i32,
    sleep_ns: i64,
    log: String,
}
impl Env for SEnv {
    fn is_cancelled(&self) -> bool {
        self.calls.set(self.calls.get() + 1);
        self.cancel_after != 0 && self.calls.get() >= self.cancel_after
    }
    fn sleep(&mut self, d: i64) {
        self.sleep_ns += d;
    }
    fn set_progress_range(&mut self, n: u32) {
        self.log.push_str(&format!("PR{};", n));
    }
    fn set_progress_position(&mut self, n: u32) {
        self.log.push_str(&format!("PP{};", n));
    }
    fn set_error_message(&mut self, t: &[u8]) {
        let end = t.iter().position(|&c| c == 0).unwrap_or(t.len());
        self.log.push_str(&format!("ER{};", hexs(&t[..end])));
    }
}

fn dir() -> String {
    let mut d = match std::env::var("TMPDIR") {
        Ok(t) if !t.is_empty() => t,
        _ => {
            if cfg!(target_os = "android") { "/data/local/tmp".into() } else { "/tmp".into() }
        }
    };
    while d.len() > 1 && d.ends_with('/') {
        d.pop();
    }
    d
}
fn stray(d: &str) -> u32 {
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(d) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with("w8c_dl") {
                n += 1;
            }
        }
    }
    n
}

fn rb(v: bool) -> String {
    (if v { "1" } else { "0" }).to_string()
}

fn run<T>(r: PResult<T>, exc: &mut String) -> Option<T> {
    match r {
        Ok(v) => Some(v),
        Err(e) => {
            *exc = match e {
                PortError::Timeout(m) => format!("TIMEOUT:{}", hexs(m.as_bytes())),
                PortError::Cancelled => "CANCEL".into(),
                PortError::Runtime(m) => {
                    if m == STOP_MSG {
                        "STOP".into()
                    } else if m == "system_error" {
                        "SYS".into()
                    } else {
                        format!("RT:{}", hexs(m.as_bytes()))
                    }
                }
            };
            None
        }
    }
}

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 8 {
            println!("BAD");
            continue;
        }
        let op = t[0];
        let ai = 8usize;
        let mut port = SPort {
            segs: parse_script(t[6]),
            si: 0,
            buf: vec![],
            bp: 0,
            cs: vec![],
            ci: 0,
            ws: if t[4] == "-" { 0 } else { dnum(t[4].split(':').next().unwrap_or("0")) as usize },
            wadv: t[4].split(':').nth(1).map(|x| dnum(x) as i64).unwrap_or(0),
            wfail: t[4].split(':').nth(2).map(|x| dnum(x) as u32).unwrap_or(0),
            rfail: t[4].split(':').nth(3).map(|x| dnum(x) as u32).unwrap_or(0),
            wcnt: 0,
            rcnt: 0,
            zero_mark: false,
            tx: vec![],
            waits: 0,
            init_seq: hnum(t[2]) as u32 & 0xFFFF,
            stops: 0,
            starts: 0,
            flushes: 0,
            drains: 0,
            baud: 0,
        };
        if t[3] != "-" {
            for c in t[3].split(',') {
                port.cs.push(dnum(c) as usize);
            }
        }
        let mut env = SEnv { calls: Cell::new(0), cancel_after: t[5].parse().unwrap_or(0), sleep_ns: 0, log: String::new() };
        let mode_v = hnum(t[1]);
        let seq0 = (hnum(t[2]) & 0xFFFF) as u16;
        let prelines: Vec<Vec<u8>> = if t[7] == "-" { vec![] } else { t[7].split(',').map(unhex).collect() };
        let mut info = NmeaInfo::zeroed();
        let arg = |k: usize| -> String { if ai + k < t.len() { t[ai + k].to_string() } else { "-".to_string() } };
        SLEEP_MS.store(0, Ordering::Relaxed);
        reset_clock();
        let mut res = String::new();
        let mut exc = String::from("-");
        let d = dir();
        let fpath = format!("{}/w8c_dl.igc", d);
        let mut fcontent = String::from("-");
        let mut sd = String::new();
        let (mode_out, seq_out);
        {
            let mut dev = FlarmDevice::new(&mut port);
            dev.sleep_fn = counting_sleep;
            dev.mode = match mode_v {
                0 => Mode::Unknown,
                1 => Mode::Nmea,
                2 => Mode::Text,
                _ => Mode::Binary,
            };
            dev.sequence_number = seq0;
            for l in &prelines {
                dev.parse_nmea(l, &mut info);
            }
            'op: {
                macro_rules! tryr {
                    ($e:expr) => {
                        match run($e, &mut exc) {
                            Some(v) => v,
                            None => break 'op,
                        }
                    };
                }
                match op {
                    "crc" => {
                        let mut h = unhex(&arg(0));
                        h.resize(8, 0);
                        let p = unhex(&arg(1));
                        let mut a = [0u8; 8];
                        a.copy_from_slice(&h[..8]);
                        res = format!("{:04x}", calculate_crc(&FrameHeader::from_bytes(&a), &p));
                    }
                    "prep" => {
                        let p = unhex(&arg(2));
                        let fh = prepare_frame_header_seq(hnum(&arg(0)) as u32, hnum(&arg(1)) as u8, &p);
                        res = hexs(&fh.to_bytes());
                    }
                    "send" => {
                        let p = unhex(&arg(0));
                        tryr!(send_escaped(dev.port, &p, &mut env, SEC));
                    }
                    "recv" => {
                        let n = dnum(&arg(0)) as usize;
                        let mut dst = vec![0xEEu8; n];
                        let r = tryr!(receive_escaped(dev.port, &mut dst, &mut env, 5 * SEC));
                        res = format!("{} {}", if r { 1 } else { 0 }, hexs(&dst));
                    }
                    "ping" => res = rb(tryr!(dev.binary_ping(&mut env, 500 * MS))),
                    "reset" => {
                        tryr!(dev.binary_reset(&mut env, 500 * MS));
                        res = "-".into();
                    }
                    "enable" => {
                        tryr!(dev.enable_nmea(&mut env));
                        res = "1".into();
                    }
                    "binary" => res = rb(tryr!(dev.binary_mode(&mut env))),
                    "textmode" => {
                        tryr!(dev.text_mode(&mut env));
                        res = "1".into();
                    }
                    "link" => {
                        dev.link_timeout();
                        res = "-".into();
                    }
                    "pilotevent" => res = rb(tryr!(dev.put_pilot_event(&mut env))),
                    "restart" => {
                        tryr!(dev.restart(&mut env));
                        res = "-".into();
                    }
                    "get" => {
                        let wi = hnum(&arg(0));
                        let n = dnum(&arg(1)) as usize;
                        let mut b = vec![0xEEu8; n];
                        let r = tryr!(match wi {
                            0 => dev.get_pilot(&mut b, &mut env),
                            1 => dev.get_co_pilot(&mut b, &mut env),
                            2 => dev.get_plane_type(&mut b, &mut env),
                            3 => dev.get_plane_registration(&mut b, &mut env),
                            4 => dev.get_competition_id(&mut b, &mut env),
                            _ => dev.get_competition_class(&mut b, &mut env),
                        });
                        res = format!("{} {}", if r { 1 } else { 0 }, hexs(&b));
                    }
                    "set" => {
                        let wi = hnum(&arg(0));
                        let v = unhex(&arg(1));
                        let r = tryr!(match wi {
                            0 => dev.set_pilot(&v, &mut env),
                            1 => dev.set_co_pilot(&v, &mut env),
                            2 => dev.set_plane_type(&v, &mut env),
                            3 => dev.set_plane_registration(&v, &mut env),
                            4 => dev.set_competition_id(&v, &mut env),
                            _ => dev.set_competition_class(&v, &mut env),
                        });
                        res = rb(r);
                    }
                    "cfgget" => {
                        let nm = unhex(&arg(0));
                        let n = dnum(&arg(1)) as usize;
                        let mut b = vec![0xEEu8; n];
                        let r = tryr!(dev.get_config(&nm, &mut b, &mut env));
                        res = format!("{} {}", if r { 1 } else { 0 }, hexs(&b));
                    }
                    "cfgset" => {
                        let r = tryr!(dev.set_config(&unhex(&arg(0)), &unhex(&arg(1)), &mut env));
                        res = rb(r);
                    }
                    "stealth_get" => {
                        let mut e = false;
                        let r = tryr!(dev.get_stealth_mode(&mut e, &mut env));
                        res = format!("{} {}", if r { 1 } else { 0 }, if e { 1 } else { 0 });
                    }
                    "stealth_set" => res = rb(tryr!(dev.set_stealth_mode(arg(0) == "1", &mut env))),
                    "range_get" => {
                        let mut v = 0xEEEE_EEEEu32;
                        let r = tryr!(dev.get_range(&mut v, &mut env));
                        res = format!("{} {}", if r { 1 } else { 0 }, v);
                    }
                    "range_set" => res = rb(tryr!(dev.set_range(dnum(&arg(0)) as u32, &mut env))),
                    "baud_get" => {
                        let mut v = 0xEEEE_EEEEu32;
                        let r = tryr!(dev.get_baud_rate(&mut v, &mut env));
                        res = format!("{} {}", if r { 1 } else { 0 }, v);
                    }
                    "baud_set" => res = rb(tryr!(dev.set_baud_rate(dnum(&arg(0)) as u32, &mut env))),
                    "decl" => {
                        let mut decl = Declaration::new();
                        decl.pilot_name = static_string(&cz(unhex(&arg(0))), 64);
                        decl.copilot_name = static_string(&cz(unhex(&arg(1))), 64);
                        decl.aircraft_type = static_string(&cz(unhex(&arg(2))), 32);
                        decl.aircraft_registration = static_string(&cz(unhex(&arg(3))), 32);
                        decl.competition_id = static_string(&cz(unhex(&arg(4))), 8);
                        let mut k = 5;
                        while ai + k < t.len() {
                            let mut f: Vec<&str> = t[ai + k].split(':').collect();
                            while f.len() < 4 {
                                f.push("-");
                            }
                            let la = u64::from_str_radix(f[0], 16).unwrap_or(0);
                            let lo = u64::from_str_radix(f[1], 16).unwrap_or(0);
                            let loc = GeoPoint { longitude: Angle::degrees(f64::from_bits(lo)), latitude: Angle::degrees(f64::from_bits(la)) };
                            decl.append(Waypoint { location: loc, name: cz(unhex(f[2])), shortname: cz(unhex(f[3])), elevation: None });
                            k += 1;
                        }
                        res = rb(tryr!(dev.declare(&decl, &mut env)));
                    }
                    "nullport" => {
                        let mut np = NullPort;
                        let mut o = String::new();
                        o += &format!("{} ", np.write(&[1, 2, 3]).unwrap_or(99));
                        o += &format!("{} ", np.drain() as u8);
                        np.flush();
                        o += &format!("{} {} ", np.get_state_ready() as u8, np.get_baudrate());
                        np.set_baudrate(9600);
                        o += &format!("{} {} ", np.stop_rx_thread() as u8, np.start_rx_thread() as u8);
                        let mut b = [0xEEu8; 4];
                        o += &format!("{} {:02x} ", np.read(&mut b).unwrap_or(99), b[0]);
                        o += &match np.full_flush(&mut env, 500 * MS, 1000 * MS) {
                            Ok(()) => "ok".to_string(),
                            Err(PortError::Runtime(m)) => format!("rt:{}", m),
                            Err(_) => "andere".to_string(),
                        };
                        res = o;
                    }
                    "getstate" => {
                        res = rb(dev.port.get_state_ready());
                    }
                    "fflush" => {
                        let to = arg(0).parse::<i64>().unwrap_or(0) * MS;
                        let tt = arg(1).parse::<i64>().unwrap_or(0) * MS;
                        tryr!(dev.port.full_flush(&mut env, to, tt));
                        res = "-".into();
                    }
                    "getname" => {
                        let mut decl = Declaration::new();
                        let mut k = 1;
                        while ai + k < t.len() {
                            let mut f: Vec<&str> = t[ai + k].split(':').collect();
                            while f.len() < 4 {
                                f.push("-");
                            }
                            decl.append(Waypoint { location: GeoPoint { longitude: Angle::degrees(0.0), latitude: Angle::degrees(0.0) }, name: cz(unhex(f[2])), shortname: cz(unhex(f[3])), elevation: None });
                            k += 1;
                        }
                        let i = arg(0).parse::<usize>().unwrap_or(0);
                        res = hexs(decl.get_name(i));
                    }
                    "rsleep" => {
                        device_drivers::flarm::real_sleep(0);
                        res = "-".into();
                    }
                    "sset" => {
                        tryr!(dev.send_setting(&unhex(&arg(0)), &unhex(&arg(1)), &mut env));
                        res = "-".into();
                    }
                    "sreq" => {
                        tryr!(dev.request_setting(&unhex(&arg(0)), &mut env));
                        res = "-".into();
                    }
                    "sall" => {
                        let names: Vec<Vec<u8>> = (0..t.len().saturating_sub(ai)).map(|k| unhex(t[ai + k])).collect();
                        let refs: Vec<&[u8]> = names.iter().map(|v| v.as_slice()).collect();
                        res = rb(dev.request_all_settings(&refs, &mut env));
                    }
                    "swait" => res = rb(dev.wait_for_setting(&unhex(&arg(0)), dnum(&arg(1)) as u32)),
                    "sexists" => res = rb(dev.setting_exists(&unhex(&arg(0)))),
                    "sget" => {
                        res = match dev.get_setting(&unhex(&arg(0))) {
                            Some(v) => format!("1 {}", hexs(&v)),
                            None => "0".into(),
                        }
                    }
                    "suns" => res = format!("{}", dev.get_unsigned_value(&unhex(&arg(0)), dnum(&arg(1)) as u32)),
                    "parse" => res = rb(dev.parse_nmea(&unhex(&arg(0)), &mut info)),
                    "clean" => {
                        let s = unhex(&arg(0));
                        let mx = dnum(&arg(1)) as usize;
                        let mut tmp: Vec<u8> = vec![];
                        copy_clean_flarm_string(&mut tmp, &s, mx);
                        let mut b = vec![0xEEu8; 90];
                        b[..tmp.len()].copy_from_slice(&tmp);
                        b[tmp.len()] = 0;
                        res = format!("{} {}", tmp.len(), hexs(&b));
                    }
                    "info" => {
                        let mut fi = RecordedFlightInfo::new();
                        fi.date = BrokenDate { year: 0xEEEE, month: 0xEE, day: 0xEE, day_of_week: -18 };
                        fi.start_time = BrokenTime { hour: 0xEE, minute: 0xEE, second: 0xEE };
                        fi.end_time = BrokenTime { hour: 0xEE, minute: 0xEE, second: 0xEE };
                        let r = tryr!(dev.read_flight_info(&mut fi, &mut env));
                        res = format!(
                            "{} {} {} {} {} {} {} {} {} {}",
                            r as i32, fi.date.year, fi.date.month, fi.date.day, fi.start_time.hour, fi.start_time.minute, fi.start_time.second, fi.end_time.hour, fi.end_time.minute, fi.end_time.second
                        );
                    }
                    "select" => res = format!("{:02x}", tryr!(dev.select_flight(hnum(&arg(0)) as u8, &mut env))),
                    "list" => {
                        let mut fl = RecordedFlightList::default();
                        let r = tryr!(dev.read_flight_list(&mut fl, &mut env));
                        res = format!("{} {}", r as i32, fl.v.len());
                        for fi in &fl.v {
                            res.push_str(&format!(
                                " [{} {} {} {} {} {} {} {} {} {}]",
                                fi.flarm, fi.date.year, fi.date.month, fi.date.day, fi.start_time.hour, fi.start_time.minute, fi.start_time.second, fi.end_time.hour, fi.end_time.minute, fi.end_time.second
                            ));
                        }
                    }
                    "download" => {
                        let mut fi = RecordedFlightInfo::new();
                        fi.flarm = hnum(&arg(0)) as u8;
                        let pk = arg(1);
                        let used = if pk == "bad" { format!("{}/w8c_nodir/w8c_dl.igc", d) } else { fpath.clone() };
                        let _ = std::fs::remove_file(&fpath);
                        if pk == "pre" {
                            let _ = std::fs::write(&fpath, b"OLD");
                        }
                        if pk == "dir" {
                            let _ = std::fs::create_dir(&fpath);
                        }
                        let r = dev.download_flight(&fi, std::path::Path::new(&used), &mut env);
                        if pk == "dir" {
                            let _ = std::fs::remove_dir(&fpath);
                        }
                        let fin = |fc: &mut String, unlink_first: bool| {
                            *fc = match std::fs::read(&fpath) {
                                Ok(c) => hexs(&c),
                                Err(_) => "absent".into(),
                            };
                            if unlink_first {
                                let _ = std::fs::remove_file(&fpath);
                            }
                            fc.push_str(&format!("/{}", stray(&d)));
                            let _ = std::fs::remove_file(&fpath);
                        };
                        match r {
                            Ok(v) => {
                                res = rb(v);
                                fin(&mut fcontent, false);
                            }
                            Err(e) => {
                                fin(&mut fcontent, true);
                                res = "x".into();
                                tryr!(Err::<(), _>(e));
                            }
                        }
                    }
                    _ => res = "?".into(),
                }
            }
            let mut v: Vec<(&Vec<u8>, &Vec<u8>)> = dev.settings.iter().collect();
            v.sort();
            for (k, val) in v {
                sd.push_str(&format!("{}={},", hexs(k), hexs(val)));
            }
            if sd.is_empty() {
                sd = "-".into();
            }
            mode_out = match dev.mode {
                Mode::Unknown => 0,
                Mode::Nmea => 1,
                Mode::Text => 2,
                Mode::Binary => 3,
            };
            seq_out = dev.sequence_number;
        }
        let tail = format!(
            "MODE:{} SEQ:{:04x} SLP:{} SLN:{} RXL:{}/{} CAN:{} PS:{},{},{},{},{} W:{}",
            mode_out,
            seq_out,
            SLEEP_MS.load(Ordering::Relaxed),
            env.sleep_ns,
            port.buf.len() - port.bp,
            port.segs.len() - port.si,
            env.calls.get(),
            port.stops,
            port.starts,
            port.flushes,
            port.drains,
            port.baud,
            port.waits
        );
        println!(
            "{} | EX:{} TX:{} EV:{} F:{} S:{} {}",
            res,
            exc,
            hexs(&port.tx),
            if env.log.is_empty() { "-" } else { &env.log },
            fcontent,
            sd,
            tail
        );
    }
}
