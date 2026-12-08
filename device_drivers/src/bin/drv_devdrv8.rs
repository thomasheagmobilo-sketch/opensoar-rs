// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d (EW), Rust-Seite; Zeilenformat siehe vergleich/drv_devdrv8.cpp.
use device_drivers::decl::{static_string, Declaration, Waypoint};
use device_drivers::ew::{self, EwDevice};
use device_drivers::port::*;
use geo_core::GeoPoint;
use math_core::Angle;
use std::cell::Cell;
use std::io::BufRead;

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
        true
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

fn b(v: bool) -> &'static str {
    if v { "1" } else { "0" }
}

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 5 {
            println!("BAD");
            continue;
        }
        let op = t[0];
        let wp: Vec<&str> = t[1].split(':').collect();
        let num = |k: usize| -> u64 { wp.get(k).and_then(|x| x.parse().ok()).unwrap_or(0) };
        let mut port = SPort {
            segs: parse_script(t[4]),
            si: 0,
            buf: vec![],
            bp: 0,
            ws: num(0) as usize,
            wadv: num(1) as i64,
            waits: 0,
            wfail: num(2) as u32,
            wcnt: 0,
            baud: t[3].parse().unwrap_or(0),
            stops: 0,
            flushes: 0,
            tx: vec![],
            bd: String::new(),
        };
        reset_clock();
        let mut env = SEnv { calls: Cell::new(0), cancel_after: t[2].parse().unwrap_or(0), sleep_ns: 0, log: String::new() };
        let arg = |k: usize| -> &str { if 5 + k < t.len() { t[5 + k] } else { "-" } };
        let mut res = String::new();
        let mut exc = String::new();
        match op {
            "reg" => {
                res = format!("{}|{}|{:x}|{}", ew::NAME, ew::DISPLAY_NAME, ew::FLAGS, 1);
                exc.push('-');
            }
            "link" | "decl" => {
                let mut e1 = String::new();
                let r: Option<String>;
                {
                    let mut dev = EwDevice::new(&mut port);
                    if op == "link" {
                        r = run(dev.link_timeout(), &mut e1).map(|_| "ok".to_string());
                    } else {
                        let mut decl = Declaration::new();
                        decl.pilot_name = static_string(&cz(unhex(arg(0))), 64);
                        decl.aircraft_type = static_string(&cz(unhex(arg(1))), 32);
                        decl.aircraft_registration = static_string(&cz(unhex(arg(2))), 32);
                        let mut k = 3;
                        while 5 + k < t.len() {
                            let mut f: Vec<&str> = t[5 + k].split(':').collect();
                            while f.len() < 3 {
                                f.push("-");
                            }
                            let lat = f[0].parse::<f64>().unwrap_or(0.0);
                            let lon = f[1].parse::<f64>().unwrap_or(0.0);
                            let loc = GeoPoint { longitude: Angle::degrees(lon), latitude: Angle::degrees(lat) };
                            decl.append(Waypoint { location: loc, name: cz(unhex(f[2])), shortname: vec![], elevation: None });
                            k += 1;
                        }
                        r = run(dev.declare(&decl, &mut env), &mut e1).map(|v| b(v).to_string());
                    }
                }
                match r {
                    Some(v) => {
                        res = v;
                        exc.push('-');
                    }
                    None => {
                        res.push('x');
                        exc.push_str(&e1);
                    }
                }
            }
            _ => {
                res = "?".into();
                exc.push('-');
            }
        }
        println!(
            "{} | EX:{} TX:{} EV:{} BD:{} STP:{} FL:{} SLN:{} CAN:{} W:{}",
            res,
            exc,
            hexs(&port.tx),
            if env.log.is_empty() { "-" } else { &env.log },
            if port.bd.is_empty() { "-" } else { &port.bd },
            port.stops,
            port.flushes,
            env.sleep_ns,
            env.calls.get(),
            port.waits
        );
    }
}
