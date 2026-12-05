// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d, Rust-Seite; Zeilenformat siehe vergleich/drv_devdrv3.cpp.
use basis_core::TimeStamp;
use device_drivers::port::*;
use device_drivers::cailnav::{self, CaiLNavDevice};
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;
use std::cell::Cell;
use std::io::BufRead;

const STOP_MSG: &str = "\u{1}HARNESS_STOP";

fn hexs(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|c| format!("{:02x}", c)).collect()
}
#[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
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

struct SPort {
    ws: usize,
    wadv: i64,
    waits: u32,
    wfail: u32,
    wcnt: u32,
    tx: Vec<u8>,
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
    fn flush(&mut self) {}
    fn get_state_ready(&self) -> bool {
        true
    }
    fn set_baudrate(&mut self, _b: u32) {}
    fn get_baudrate(&self) -> u32 {
        0
    }
    fn stop_rx_thread(&mut self) -> bool {
        true
    }
    fn start_rx_thread(&mut self) -> bool {
        true
    }
    fn read(&mut self, _dest: &mut [u8]) -> PResult<usize> {
        Ok(0)
    }
    fn wait_read_raw(&mut self, _timeout: i64) -> PResult<()> {
        Err(timeout("Port read timeout"))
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

#[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
fn b(v: bool) -> &'static str {
    if v { "1" } else { "0" }
}

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 4 {
            println!("BAD");
            continue;
        }
        let op = t[0];
        let wp: Vec<&str> = t[1].split(':').collect();
        let num = |k: usize| -> u64 { wp.get(k).and_then(|x| x.parse().ok()).unwrap_or(0) };
        let mut port = SPort { ws: num(0) as usize, wadv: num(1) as i64, waits: 0, wfail: num(2) as u32, wcnt: 0, tx: vec![] };
        reset_clock();
        let env = SEnv { calls: Cell::new(0), cancel_after: t[2].parse().unwrap_or(0), sleep_ns: 0, log: String::new() };
        let mut info = NmeaInfo::zeroed();
        info.clock = TimeStamp::new(t[3].parse::<f64>().unwrap_or(0.0));
        let arg = |k: usize| -> &str { if 4 + k < t.len() { t[4 + k] } else { "-" } };
        let mut res = String::new();
        let mut exc = String::new();
        match op {
            "reg" => {
                res = format!("{}|{}|{:x}|{}", cailnav::NAME, cailnav::DISPLAY_NAME, cailnav::FLAGS, 1);
                exc.push('-');
            }
            "cai" => {
                let f = |k: usize| -> f64 { arg(k).parse::<f64>().unwrap_or(0.0) };
                let on = |k: usize| -> bool { arg(k).parse::<i32>().unwrap_or(0) != 0 };
                let mut basic = NmeaInfo::zeroed();
                basic.clock = info.clock;
                if on(0) {
                    basic.location_available.update(basic.clock);
                }
                basic.location = GeoPoint::new(Angle::degrees(f(2)), Angle::degrees(f(1)));
                if on(3) {
                    basic.time_available.update(basic.clock);
                }
                let d: Vec<u32> = arg(4).split(':').map(|x| x.parse().unwrap_or(0)).collect();
                basic.date_time_utc.date.year = d[0] as u16;
                basic.date_time_utc.date.month = d[1] as u8;
                basic.date_time_utc.date.day = d[2] as u8;
                basic.date_time_utc.time.hour = d[3] as u8;
                basic.date_time_utc.time.minute = d[4] as u8;
                basic.date_time_utc.time.second = d[5] as u8;
                basic.ground_speed = f(5);
                basic.track = Angle::degrees(f(6));
                if on(7) {
                    basic.variation_available.update(basic.clock);
                }
                basic.variation = Angle::degrees(f(8));
                let dest = if arg(9) == "inv" { GeoPoint::invalid() } else { GeoPoint::new(Angle::degrees(f(10)), Angle::degrees(f(9))) };
                let mut dev = CaiLNavDevice::new(&mut port);
                let mut e1 = String::new();
                match run(dev.on_calculated_update(&basic, dest, f(11)), &mut e1) {
                    Some(()) => {
                        res.push_str("ok");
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
            "{} | EX:{} TX:{} EV:{} AL:{} SLN:{} CAN:{} W:{}",
            res,
            exc,
            hexs(&port.tx),
            if env.log.is_empty() { "-" } else { &env.log },
            info.alive.to_integer(),
            env.sleep_ns,
            env.calls.get(),
            port.waits
        );
    }
}
