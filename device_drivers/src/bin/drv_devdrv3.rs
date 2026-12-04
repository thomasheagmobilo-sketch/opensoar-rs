// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8d, Rust-Seite; Zeilenformat siehe vergleich/drv_devdrv3.cpp.
use basis_core::TimeStamp;
use device_drivers::atr833::{self, Atr833Device};
use device_drivers::generic::{self, GenericDevice};
use device_drivers::nmea_out;
use device_drivers::port::*;
use device_drivers::xcom760::{self, Xcom760Device};
use device_drivers::Device;
use engine_airspace::radio_frequency::RadioFrequency;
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
        let mut env = SEnv { calls: Cell::new(0), cancel_after: t[2].parse().unwrap_or(0), sleep_ns: 0, log: String::new() };
        let mut info = NmeaInfo::zeroed();
        info.clock = TimeStamp::new(t[3].parse::<f64>().unwrap_or(0.0));
        let arg = |k: usize| -> &str { if 4 + k < t.len() { t[4 + k] } else { "-" } };
        let mut res = String::new();
        let mut exc = String::from("-");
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
                "reg" => {
                    let (n, d, f, c) = match arg(0) {
                        "g" => (generic::NAME, generic::DISPLAY_NAME, generic::FLAGS, 1),
                        "n" => (nmea_out::NAME, nmea_out::DISPLAY_NAME, nmea_out::FLAGS, 0),
                        "x" => (xcom760::NAME, xcom760::DISPLAY_NAME, xcom760::FLAGS, 1),
                        _ => (atr833::NAME, atr833::DISPLAY_NAME, atr833::FLAGS, 1),
                    };
                    res = format!("{}|{}|{:x}|{}", n, d, f, c);
                }
                "gparse" => {
                    let mut dev = GenericDevice;
                    res = b(dev.parse_nmea(&unhex(arg(0)), &mut info)).into();
                }
                "xvol" | "xaf" | "xsf" => {
                    let v: u64 = arg(0).parse().unwrap_or(0);
                    let mut dev = Xcom760Device::new(&mut port);
                    if op == "xvol" {
                        res = b(tryr!(dev.put_volume(v as u32, &mut env))).into();
                    } else {
                        let f = RadioFrequency::from_kilo_hertz(v as u32);
                        let r = if op == "xaf" { dev.put_active_frequency(f, b"n", &mut env) } else { dev.put_standby_frequency(f, b"n", &mut env) };
                        res = b(tryr!(r)).into();
                    }
                }
                _ => {
                    let mut dev = Atr833Device::new(&mut port);
                    match op {
                        "arx" => {
                            let mut r = String::new();
                            for c in arg(0).split(',') {
                                let d = unhex(c);
                                r.push_str(b(dev.data_received(&d, &mut info)));
                            }
                            res = if r.is_empty() { "-".into() } else { r };
                        }
                        "aaf" | "asf" => {
                            let f = RadioFrequency::from_kilo_hertz(arg(0).parse::<u64>().unwrap_or(0) as u32);
                            let r = if op == "aaf" { dev.put_active_frequency(f, b"n", &mut env) } else { dev.put_standby_frequency(f, b"n", &mut env) };
                            res = b(tryr!(r)).into();
                        }
                        "aen" => res = b(tryr!(dev.enable_nmea(&mut env))).into(),
                        "alink" => {
                            tryr!(dev.link_timeout());
                            res = "-".into();
                        }
                        "atick" => {
                            tryr!(dev.on_sys_ticker());
                            tryr!(dev.on_sys_ticker());
                            res = "-".into();
                        }
                        _ => res = "?".into(),
                    }
                }
            }
        }
        let s = &info.settings;
        let af = if s.active_frequency.is_defined() { s.active_frequency.get_kilo_hertz() } else { 0 };
        let sf = if s.standby_frequency.is_defined() { s.standby_frequency.get_kilo_hertz() } else { 0 };
        println!(
            "{} | EX:{} TX:{} EV:{} AL:{} HA:{} AF:{} HS:{} SF:{} SW:{} SLN:{} CAN:{} W:{}",
            res,
            exc,
            hexs(&port.tx),
            if env.log.is_empty() { "-" } else { &env.log },
            info.alive.to_integer(),
            s.has_active_frequency.to_integer(),
            af,
            s.has_standby_frequency.to_integer(),
            sf,
            s.swap_frequencies.to_integer(),
            env.sleep_ns,
            env.calls.get(),
            port.waits
        );
    }
}
