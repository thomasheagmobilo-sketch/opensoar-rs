// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d (CAI302), Rust-Seite; Zeilenformat siehe vergleich/drv_devdrv9.cpp.
use basis_core::TimeStamp;
use device_drivers::cai302::{self, Cai302Device, Config, NavWaypoint};
use device_drivers::decl::{static_string, Declaration, RecordedFlightInfo, RecordedFlightList, Waypoint};
use device_drivers::port::*;
use device_drivers::Device;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;
use std::cell::Cell;
use std::io::BufRead;
use std::sync::atomic::{AtomicU64, Ordering};

static SLEEP_MS: AtomicU64 = AtomicU64::new(0);
fn counting_sleep(ms: u32) {
    SLEEP_MS.fetch_add(ms as u64, Ordering::Relaxed);
}

const STOP_MSG: &str = "\u{1}HARNESS_STOP";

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
    let mut r = vec![];
    let mut i = 0;
    while i + 1 < t.len() {
        r.push(u8::from_str_radix(&t[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}

fn cz(mut v: Vec<u8>) -> Vec<u8> {
    if let Some(p) = v.iter().position(|&c| c == 0) {
        v.truncate(p);
    }
    v
}

#[derive(Clone)]
struct Seg {
    kind: u8,
    bytes: Vec<u8>,
    adv: i64,
}
fn parse_script(rx: &str) -> Vec<Seg> {
    let mut out = vec![];
    if rx == "-" {
        return out;
    }
    for p in rx.split('/') {
        let kind = p.bytes().next().unwrap_or(b'b');
        let mut s = Seg { kind, bytes: vec![], adv: 0 };
        if kind == b'b' {
            s.bytes = unhex(&p[1.min(p.len())..]);
        } else if kind == b'A' {
            s.adv = p[1..].parse().unwrap_or(0);
        }
        out.push(s);
    }
    out
}

struct SPort {
    segs: Vec<Seg>,
    si: usize,
    buf: Vec<u8>,
    bp: usize,
    ws: usize,
    wadv: i64,
    waits: u32,
    wfail: u32,
    wcnt: u32,
    baud: u32,
    stops: i32,
    flushes: i32,
    drains: i32,
    nodrain: bool,
    tx: Vec<u8>,
    bd: String,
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
                return Err(runtime("w8d write failed"));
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
    fn drain(&mut self) -> bool {
        self.drains += 1;
        !self.nodrain
    }
    fn flush(&mut self) {
        self.flushes += 1;
    }
    fn get_state_ready(&self) -> bool {
        true
    }
    fn set_baudrate(&mut self, b: u32) {
        self.bd.push_str(&format!("B{};", b));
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
        true
    }
    fn read(&mut self, dest: &mut [u8]) -> PResult<usize> {
        if self.bp == self.buf.len() && self.si < self.segs.len() && self.segs[self.si].kind == b'R' {
            self.si += 1;
            return Err(runtime("w8d read failed"));
        }
        let n = dest.len().min(self.buf.len() - self.bp);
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
                advance_clock(s.adv * MS);
                continue;
            }
            self.buf = s.bytes;
            self.bp = 0;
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

#[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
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
                    } else {
                        format!("RT:{}", hexs(m.as_bytes()))
                    }
                }
            };
            None
        }
    }
}

fn dbits(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

fn dumpinfo(i: &NmeaInfo) -> String {
    let s = &i.settings;
    let mut r = String::new();
    let v = |r: &mut String, x: &nmea::validity::Validity| r.push_str(&format!("{},", x.to_integer()));
    r.push_str(&format!("{},{},", dbits(i.external_wind.bearing.native_value()), dbits(i.external_wind.norm)));
    v(&mut r, &i.external_wind_available);
    r.push_str(&format!("{},", dbits(i.pressure_altitude)));
    v(&mut r, &i.pressure_altitude_available);
    r.push_str(&format!("{},", dbits(i.baro_altitude)));
    v(&mut r, &i.baro_altitude_available);
    r.push_str(&format!("{},{},", dbits(i.true_airspeed), dbits(i.indicated_airspeed)));
    v(&mut r, &i.airspeed_available);
    r.push_str(&format!("{},", dbits(i.total_energy_vario)));
    v(&mut r, &i.total_energy_vario_available);
    r.push_str(&format!("{},", i.engine_noise_level));
    v(&mut r, &i.engine_noise_level_available);
    r.push_str(&format!("{},", dbits(s.qnh.get_pascal())));
    v(&mut r, &s.qnh_available);
    r.push_str(&format!("{},", dbits(s.mac_cready)));
    v(&mut r, &s.mac_cready_available);
    r.push_str(&format!("{},", dbits(s.ballast_fraction)));
    v(&mut r, &s.ballast_fraction_available);
    r.push_str(&format!("{},", dbits(s.bugs)));
    v(&mut r, &s.bugs_available);
    v(&mut r, &i.alive);
    r
}

fn b(v: bool) -> &'static str {
    if v { "1" } else { "0" }
}

fn dirpath() -> String {
    let mut d = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    while d.len() > 1 && d.ends_with('/') {
        d.pop();
    }
    d
}
fn stray(d: &str) -> usize {
    match std::fs::read_dir(d) {
        Ok(rd) => rd.filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("w8c_dl")).count(),
        Err(_) => 0,
    }
}
fn rdfile(p: &str) -> Option<Vec<u8>> {
    std::fs::read(p).ok()
}

fn hex50(h: &str) -> [u8; 50] {
    let v = unhex(h);
    let mut p = [0u8; 50];
    let n = v.len().min(50);
    p[..n].copy_from_slice(&v[..n]);
    p
}

fn num(s: &str) -> u32 {
    s.parse::<u32>().unwrap_or(0)
}
fn dbl(s: &str) -> f64 {
    s.parse::<f64>().unwrap_or(0.0)
}

fn desc(e: PortError) -> String {
    match e {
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
    }
}

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 6 {
            println!("BAD");
            continue;
        }
        let wp: Vec<&str> = t[0].split(':').collect();
        let wnum = |k: usize| -> u64 { wp.get(k).and_then(|x| x.parse().ok()).unwrap_or(0) };
        let mut cf: Vec<&str> = t[3].split(':').collect();
        while cf.len() < 4 {
            cf.push("0");
        }
        let baud0: u32 = t[2].parse().unwrap_or(0);
        let mut port = SPort {
            segs: parse_script(t[4]),
            si: 0,
            buf: vec![],
            bp: 0,
            ws: wnum(0) as usize,
            wadv: wnum(1) as i64,
            waits: 0,
            wfail: wnum(2) as u32,
            wcnt: 0,
            baud: baud0,
            stops: 0,
            flushes: 0,
            drains: 0,
            nodrain: cf[3] != "0",
            tx: vec![],
            bd: String::new(),
        };
        reset_clock();
        SLEEP_MS.store(0, Ordering::Relaxed);
        let mut env = SEnv { calls: Cell::new(0), cancel_after: t[1].parse().unwrap_or(0), sleep_ns: 0, log: String::new() };
        let config = Config { uses_speed: cf[0] != "0", bulk_baud_rate: num(cf[1]), baud_rate: baud0 };
        let mode0 = num(cf[2]);
        let d = dirpath();
        let fpath = format!("{}/w8c_dl.igc", d);
        let mut info = NmeaInfo::zeroed();
        let mut res = String::new();
        let final_mode;
        {
            let mut dev = Cai302Device::new(config, &mut port, counting_sleep);
            dev.mode = match mode0 {
                1 => cai302::Mode::Nmea,
                2 => cai302::Mode::Command,
                3 => cai302::Mode::Upload,
                4 => cai302::Mode::Download,
                _ => cai302::Mode::Unknown,
            };
            for opl in t[5].split(';') {
                let a: Vec<&str> = opl.split(',').collect();
                let op = a[0];
                let arg = |k: usize| -> &str { if k + 1 < a.len() { a[k + 1] } else { "-" } };
                let mut fextra = String::new();
                let out: PResult<String> = (|| -> PResult<String> {
                    Ok(match op {
                        "reg" => format!("{}|{}|{:x}|{}", cai302::NAME, cai302::DISPLAY_NAME, cai302::FLAGS, 1),
                        "clk" => {
                            info.clock = TimeStamp::new(dbl(arg(0)));
                            "ok".into()
                        }
                        "parse" => {
                            let l = unhex(arg(0));
                            let ok = dev.parse_nmea(&l, &mut info);
                            format!("{}:{}", b(ok), dumpinfo(&info))
                        }
                        "link" => {
                            dev.link_timeout();
                            "ok".into()
                        }
                        "nmea" => b(dev.enable_nmea(&mut env)?).into(),
                        "mc" => b(dev.put_mac_cready(dbl(arg(0)), &mut env)?).into(),
                        "bugs" => b(dev.put_bugs(dbl(arg(0)), &mut env)?).into(),
                        "ballast" => b(dev.put_ballast(dbl(arg(0)), 1.0, &mut env)?).into(),
                        "decl" => {
                            let mut decl = Declaration::new();
                            decl.pilot_name = static_string(&cz(unhex(arg(0))), 64);
                            decl.aircraft_type = static_string(&cz(unhex(arg(1))), 32);
                            decl.aircraft_registration = static_string(&cz(unhex(arg(2))), 32);
                            let mut elev: Vec<f64> = vec![];
                            for k in 3..a.len() - 1 {
                                let mut f: Vec<&str> = arg(k).split(':').collect();
                                while f.len() < 4 {
                                    f.push("-");
                                }
                                let loc = GeoPoint { longitude: Angle::degrees(dbl(f[1])), latitude: Angle::degrees(dbl(f[0])) };
                                elev.push(if f[2] != "-" { dbl(f[2]) } else { 0.0 });
                                decl.append(Waypoint { location: loc, name: cz(unhex(f[3])), shortname: vec![], elevation: None });
                            }
                            b(dev.declare(&decl, &elev, &mut env)?).into()
                        }
                        "ginfo" => {
                            let mut g = [0u8; cai302::GENERAL_INFO_SIZE];
                            let ok = dev.read_general_info(&mut g, &mut env)?;
                            format!("{}:{}", b(ok), if ok { hexs(&g) } else { "-".into() })
                        }
                        "reboot" => {
                            dev.reboot(&mut env)?;
                            "ok".into()
                        }
                        "poweroff" => {
                            dev.power_off(&mut env)?;
                            "ok".into()
                        }
                        "startlog" => {
                            dev.start_logging(&mut env)?;
                            "ok".into()
                        }
                        "stoplog" => {
                            dev.stop_logging(&mut env)?;
                            "ok".into()
                        }
                        "vol" => {
                            dev.set_volume(num(arg(0)), &mut env)?;
                            "ok".into()
                        }
                        "clrpts" => {
                            dev.clear_points(&mut env)?;
                            "ok".into()
                        }
                        "clrpilot" => {
                            dev.clear_pilot(&mut env)?;
                            "ok".into()
                        }
                        "clrlog" => {
                            dev.clear_log(&mut env)?;
                            "ok".into()
                        }
                        "plist" => {
                            let mut l: Vec<cai302::Pilot> = vec![];
                            let mut ai = 0xEEEEu32;
                            let ok = dev.read_pilot_list(&mut l, &mut ai, &mut env)?;
                            let mut r = format!("{} {} {}", b(ok), l.len(), ai);
                            for p in &l {
                                r.push(' ');
                                r.push_str(&hexs(p));
                            }
                            r
                        }
                        "apilot" => {
                            let mut p = [0xEEu8; 50];
                            let ok = dev.read_active_pilot(&mut p, &mut env)?;
                            format!("{}:{}", b(ok), if ok { hexs(&p) } else { "-".into() })
                        }
                        "wapilot" => b(dev.write_active_pilot(&hex50(arg(0)), &mut env)?).into(),
                        "wpilot" => b(dev.write_pilot(num(arg(0)), &hex50(arg(1)), &mut env)?).into(),
                        "addpilot" => b(dev.add_pilot(&hex50(arg(0)), &mut env)?).into(),
                        "unit" => {
                            let mut p = hex50(arg(0));
                            let which = num(arg(1));
                            let v = num(arg(2));
                            match which {
                                0 => cai302::pilot_set_vario_unit(&mut p, v),
                                1 => cai302::pilot_set_altitude_unit(&mut p, v),
                                2 => cai302::pilot_set_temperature_unit(&mut p, v),
                                3 => cai302::pilot_set_pressure_unit(&mut p, v),
                                4 => cai302::pilot_set_distance_unit(&mut p, v),
                                5 => cai302::pilot_set_speed_unit(&mut p, v),
                                _ => cai302::pilot_set_sink_tone(&mut p, v),
                            }
                            format!(
                                "{},{},{},{},{},{},{}:{}",
                                cai302::pilot_get_vario_unit(&p),
                                cai302::pilot_get_altitude_unit(&p),
                                cai302::pilot_get_temperature_unit(&p),
                                cai302::pilot_get_pressure_unit(&p),
                                cai302::pilot_get_distance_unit(&p),
                                cai302::pilot_get_speed_unit(&p),
                                cai302::pilot_get_sink_tone(&p),
                                hexs(&p)
                            )
                        }
                        "npc" => dev.read_navpoint_count(&mut env)?.to_string(),
                        "navp" => {
                            let mut n = [0xEEu8; cai302::NAVPOINT_SIZE];
                            let ok = dev.read_navpoint(num(arg(0)), &mut n, &mut env)?;
                            format!("{}:{}", b(ok), if ok { hexs(&n) } else { "-".into() })
                        }
                        "wnav" => {
                            let mut f: Vec<&str> = arg(1).split(':').collect();
                            while f.len() < 7 {
                                f.push("-");
                            }
                            let ty = num(f[3]);
                            let fl = u32::from_str_radix(f[4], 16).unwrap_or(0);
                            let w = NavWaypoint {
                                location: GeoPoint { longitude: Angle::degrees(dbl(f[1])), latitude: Angle::degrees(dbl(f[0])) },
                                name: unhex(f[5]),
                                comment: unhex(f[6]),
                                has_elevation: f[2] != "-",
                                elevation: if f[2] != "-" { dbl(f[2]) } else { 0.0 },
                                airfield: ty == 1,
                                outlanding: ty == 2,
                                turn_point: fl & 1 != 0,
                                start_point: fl & 2 != 0,
                                finish_point: fl & 4 != 0,
                                home: fl & 8 != 0,
                            };
                            b(dev.write_navpoint(num(arg(0)), &w, &mut env)?).into()
                        }
                        "closenav" => {
                            dev.close_navpoints(&mut env)?;
                            "ok".into()
                        }
                        "bulkon" => b(dev.enable_bulk_mode(&mut env)?).into(),
                        "bulkoff" => b(dev.disable_bulk_mode(&mut env)?).into(),
                        "ufdata" => {
                            let mut d = vec![0xEEu8; num(arg(1)) as usize];
                            let n = cai302::upload_file_data(dev.port, arg(0) == "1", &mut d, &mut env)?;
                            format!("{}:{}", n, hexs(&d))
                        }
                        "logq" => {
                            cai302::log_mode_quick(dev.port, &mut env)?;
                            "ok".into()
                        }
                        "ufbin" => {
                            let mut d = [0xEEu8; cai302::FILE_BINARY_SIZE];
                            let ok = cai302::upload_file_binary(dev.port, num(arg(0)), &mut d, &mut env)?;
                            format!("{}:{}", b(ok), if ok { hexs(&d) } else { "-".into() })
                        }
                        "nce" => {
                            let mut n = cai302::NoCancelEnv { other: &mut env, sleep_fn: counting_sleep };
                            n.set_progress_range(7);
                            n.set_progress_position(3);
                            n.set_error_message(b"ab");
                            let c = n.is_cancelled();
                            n.sleep(4 * MS);
                            format!("nc={}", b(c))
                        }
                        "rsleep" => {
                            cai302::real_sleep(0);
                            "ok".into()
                        }
                        "flist" => {
                            let mut fl = RecordedFlightList::default();
                            let ok = dev.read_flight_list(&mut fl, &mut env)?;
                            let mut r = format!("{} {}", b(ok) , fl.v.len());
                            for fi in &fl.v {
                                r.push_str(&format!(
                                    " [{} {} {} {} {} {} {} {} {} {}]",
                                    fi.cai302, fi.date.year, fi.date.month, fi.date.day, fi.start_time.hour, fi.start_time.minute, fi.start_time.second, fi.end_time.hour, fi.end_time.minute, fi.end_time.second
                                ));
                            }
                            r
                        }
                        "dflight" => {
                            let mut fi = RecordedFlightInfo::new();
                            fi.cai302 = num(arg(0)) as u8;
                            let pk = arg(1);
                            let used = if pk == "bad" { format!("{}/w8c_nodir/w8c_dl.igc", d) } else { fpath.clone() };
                            let _ = std::fs::remove_file(&fpath);
                            if pk == "dir" {
                                let _ = std::fs::create_dir(&fpath);
                            }
                            if pk == "pre" {
                                let _ = std::fs::write(&fpath, b"OLD");
                            }
                            let r = dev.download_flight(&fi, std::path::Path::new(&used), &mut env);
                            if pk == "dir" {
                                let _ = std::fs::remove_dir(&fpath);
                            }
                            let fc = match rdfile(&fpath) {
                                Some(c) => hexs(&c),
                                None => "absent".to_string(),
                            };
                            if r.is_err() {
                                let _ = std::fs::remove_file(&fpath);
                            }
                            fextra = format!("F:{}/{}", fc, stray(&d));
                            let _ = std::fs::remove_file(&fpath);
                            match r {
                                Ok(v) => b(v).into(),
                                Err(e) => return Err(e),
                            }
                        }
                        _ => "?".into(),
                    })
                })();
                let (r, exc) = match out {
                    Ok(s) => (s, String::new()),
                    Err(e) => (String::new(), desc(e)),
                };
                let r = if op == "dflight" && !fextra.is_empty() {
                    if r.is_empty() { fextra.clone() } else { format!("{} {}", r, fextra) }
                } else {
                    r
                };
                if !res.is_empty() {
                    res.push_str(" ; ");
                }
                res.push_str(op);
                res.push('=');
                if exc.is_empty() {
                    res.push_str(&r);
                } else {
                    if !r.is_empty() {
                        res.push_str(&r);
                        res.push(' ');
                    }
                    res.push_str("EX:");
                    res.push_str(&exc);
                }
            }
            final_mode = dev.mode as u32;
        }
        println!(
            "{} | TX:{} EV:{} BD:{} MODE:{} SLP:{} SLN:{} RXL:{}/{} CAN:{} PS:{},{},{},{} W:{}",
            res,
            hexs(&port.tx),
            if env.log.is_empty() { "-" } else { &env.log },
            if port.bd.is_empty() { "-" } else { &port.bd },
            final_mode,
            SLEEP_MS.load(Ordering::Relaxed),
            env.sleep_ns,
            port.buf.len() - port.bp,
            port.segs.len() - port.si,
            env.calls.get(),
            port.stops,
            port.flushes,
            port.drains,
            port.baud,
            port.waits
        );
    }
}
