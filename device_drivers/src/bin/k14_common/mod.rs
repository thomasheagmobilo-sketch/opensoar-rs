// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// k14: gemeinsame Prüfstütze der Rust-Treiber drv_k14_*.rs (Skript-Port SPort, Umgebung SEnv), Vorbild drv_devdrv8.rs.
#![allow(dead_code)]
use device_drivers::port::*;
use std::cell::Cell;

pub const STOP_MSG: &str = "\u{1}HARNESS_STOP";

pub fn hexs(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|c| format!("{:02x}", c)).collect()
}
pub fn unhex(t: &str) -> Vec<u8> {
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

pub fn cz(mut v: Vec<u8>) -> Vec<u8> {
    if let Some(p) = v.iter().position(|&c| c == 0) {
        v.truncate(p);
    }
    v
}

#[derive(Clone)]
pub struct Seg {
    pub kind: u8,
    pub bytes: Vec<u8>,
    pub adv: i64,
}
pub fn parse_script(rx: &str) -> Vec<Seg> {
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

pub struct SPort {
    pub segs: Vec<Seg>,
    pub si: usize,
    pub buf: Vec<u8>,
    pub bp: usize,
    pub ws: usize,
    pub wadv: i64,
    pub waits: u32,
    pub wfail: u32,
    pub wcnt: u32,
    pub rfail: u32,
    pub rcnt: u32,
    pub baud: u32,
    pub stops: i32,
    pub starts: i32,
    pub flushes: i32,
    pub tx: Vec<u8>,
    pub bd: String,
    pub limbo: u32,
    pub fin_ready: bool,
    pub gs_calls: Cell<u32>,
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
    fn get_state(&self) -> PortState {
        self.gs_calls.set(self.gs_calls.get() + 1);
        if self.gs_calls.get() <= self.limbo {
            PortState::Limbo
        } else if self.fin_ready {
            PortState::Ready
        } else {
            PortState::Failed
        }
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
        self.starts += 1;
        true
    }
    fn read(&mut self, dest: &mut [u8]) -> PResult<usize> {
        if self.rfail != 0 {
            self.rcnt += 1;
            if self.rcnt == self.rfail {
                return Err(runtime("k14 read failed"));
            }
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

pub struct SEnv {
    pub calls: Cell<i32>,
    pub cancel_after: i32,
    pub sleep_ns: i64,
    pub log: String,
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

pub fn run<T>(r: PResult<T>, exc: &mut String) -> Option<T> {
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

pub fn b(v: bool) -> &'static str {
    if v { "1" } else { "0" }
}


/// Port nach Zeilenfeldern: wp = ws[:adv[:fail[:limbo[:fin[:rfail]]]]], baud, rx-Skript. Setzt auch die Uhr zurück.
pub fn new_port(wp: &str, baud: &str, rx: &str) -> SPort {
    let f: Vec<&str> = wp.split(':').collect();
    let num = |k: usize| -> u64 { f.get(k).and_then(|x| x.parse().ok()).unwrap_or(0) };
    reset_clock();
    SPort {
        segs: parse_script(rx),
        si: 0,
        buf: vec![],
        bp: 0,
        ws: num(0) as usize,
        wadv: num(1) as i64,
        waits: 0,
        wfail: num(2) as u32,
        wcnt: 0,
        rfail: num(5) as u32,
        rcnt: 0,
        baud: baud.parse().unwrap_or(0),
        stops: 0,
        starts: 0,
        flushes: 0,
        tx: vec![],
        bd: String::new(),
        limbo: num(3) as u32,
        fin_ready: f.get(4).map(|x| *x != "0").unwrap_or(true),
        gs_calls: Cell::new(0),
    }
}

pub fn new_env(cancel: &str) -> SEnv {
    SEnv { calls: Cell::new(0), cancel_after: cancel.parse().unwrap_or(0), sleep_ns: 0, log: String::new() }
}

/// Schlusszeile "| EX:.. TX:.. EV:.. BD:.. STP:.. FL:.. SLN:.. CAN:.. W:.."
pub fn tail(res: &str, exc: &str, port: &SPort, env: &SEnv) -> String {
    format!(
        "{} | EX:{} TX:{} EV:{} BD:{} STP:{}/{} FL:{} SLN:{} CAN:{} W:{}",
        res,
        exc,
        hexs(&port.tx),
        if env.log.is_empty() { "-" } else { &env.log },
        if port.bd.is_empty() { "-" } else { &port.bd },
        port.stops,
        port.starts,
        port.flushes,
        env.sleep_ns,
        env.calls.get(),
        port.waits
    )
}

/// strtod-Ersatz der Prüfzeilen ("nan", "inf", "-inf", Dezimalzahlen); ungültig = 0.
pub fn c_strtod(s: &str) -> f64 {
    s.parse::<f64>().unwrap_or(0.0)
}

/// Fehlertext wie `run`, aber für Abläufe mit Teilergebnissen: setzt nur exc und liefert true bei Fehler.
pub fn fail<T>(r: PResult<T>, exc: &mut String) -> Option<T> {
    run(r, exc)
}
