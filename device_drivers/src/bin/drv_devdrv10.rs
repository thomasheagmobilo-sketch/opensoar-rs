// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber w8e, Rust-Seite; Zeilenformat siehe vergleich/drv_devdrv3.cpp.
use basis_core::TimeStamp;
use device_drivers::port::*;
use device_drivers::free_vario::{self, FreeVarioDerived, FreeVarioDevice};
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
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
                return Err(runtime("w8e write failed"));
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

fn bits(d: f64) -> String {
    format!("{:016x}", d.to_bits())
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
        let f = |k: usize| -> f64 { arg(k).parse::<f64>().unwrap_or(0.0) };
        let on = |k: usize| -> bool { arg(k).parse::<i32>().unwrap_or(0) != 0 };
        let mut res = String::new();
        let mut exc = String::new();
        let mut st = String::new();
        if op == "reg" {
            res = format!("{}|{}|{:x}|{}", free_vario::NAME, free_vario::DISPLAY_NAME, free_vario::FLAGS, 1);
            exc.push('-');
        } else {
            let mut e1 = String::new();
            let mut ok = true;
            let mut dev = FreeVarioDevice::new(&mut port);
            match op {
                "parse" => {
                    if on(1) {
                        info.settings.mac_cready_available.update(info.clock);
                    }
                    info.settings.mac_cready = f(2);
                    if on(3) {
                        info.settings.bugs_available.update(info.clock);
                    }
                    info.settings.bugs = f(4);
                    if on(5) {
                        info.settings.qnh_available.update(info.clock);
                    }
                    info.settings.qnh = AtmosphericPressure::hecto_pascal(f(6));
                    info.switch_state.flight_mode = arg(7).parse::<i32>().unwrap_or(0) as u8;
                    let l = unhex(arg(0));
                    match run(dev.parse_nmea(&l, &mut info), &mut e1) {
                        Some(r) => res.push_str(b(r)),
                        None => ok = false,
                    }
                    st = format!(
                        " ST:{},{},{},{},{},{},{},{},{},{}",
                        info.settings.mac_cready_available.is_valid() as i32,
                        bits(info.settings.mac_cready),
                        info.settings.mac_cready_available.to_integer(),
                        info.settings.bugs_available.is_valid() as i32,
                        bits(info.settings.bugs),
                        info.settings.bugs_available.to_integer(),
                        info.settings.qnh_available.is_valid() as i32,
                        bits(info.settings.qnh.get_hecto_pascal()),
                        info.settings.qnh_available.to_integer(),
                        info.switch_state.flight_mode as i32
                    );
                }
                "snsr" => {
                    let mut basic = NmeaInfo::zeroed();
                    basic.clock = info.clock;
                    if on(0) {
                        basic.total_energy_vario_available.update(basic.clock);
                    }
                    basic.total_energy_vario = f(1);
                    basic.netto_vario = f(2);
                    match run(dev.on_sensor_update(&basic), &mut e1) {
                        Some(()) => res.push_str("ok"),
                        None => ok = false,
                    }
                }
                "calc" => {
                    let mut basic = NmeaInfo::zeroed();
                    basic.clock = info.clock;
                    if on(0) {
                        basic.baro_altitude_available.update(basic.clock);
                    }
                    basic.baro_altitude = f(1);
                    if on(2) {
                        basic.gps_altitude_available.update(basic.clock);
                    }
                    basic.gps_altitude = f(3);
                    let calc = FreeVarioDerived { altitude_agl_valid: on(4), altitude_agl: f(5), v_stf: f(11), circling: on(12), average: f(13) };
                    basic.temperature_available = on(6);
                    basic.temperature = Temperature::from_celsius(f(7));
                    basic.true_airspeed = f(8);
                    if on(9) {
                        basic.ground_speed_available.update(basic.clock);
                    }
                    basic.ground_speed = f(10);
                    if on(14) {
                        basic.settings.mac_cready_available.update(basic.clock);
                    }
                    basic.settings.mac_cready = f(15);
                    if on(16) {
                        basic.settings.qnh_available.update(basic.clock);
                    }
                    basic.settings.qnh = AtmosphericPressure::hecto_pascal(f(17));
                    match run(dev.on_calculated_update(&basic, &calc), &mut e1) {
                        Some(()) => res.push_str("ok"),
                        None => ok = false,
                    }
                }
                "pmc" | "pbug" | "pqnh" => {
                    let r = match op {
                        "pmc" => dev.put_mac_cready(f(0), &mut env),
                        "pbug" => dev.put_bugs(f(0), &mut env),
                        _ => dev.put_qnh(&AtmosphericPressure::hecto_pascal(f(0)), &mut env),
                    };
                    match run(r, &mut e1) {
                        Some(v) => res.push_str(b(v)),
                        None => ok = false,
                    }
                }
                _ => res.push('?'),
            }
            if ok {
                exc.push('-');
            } else {
                res = "x".into();
                exc.push_str(&e1);
            }
        }
        println!(
            "{} | EX:{} TX:{} EV:{} AL:{} SLN:{} CAN:{} W:{}{}",
            res,
            exc,
            hexs(&port.tx),
            if env.log.is_empty() { "-" } else { &env.log },
            info.alive.to_integer(),
            env.sleep_ns,
            env.calls.get(),
            port.waits,
            st
        );
    }
}
