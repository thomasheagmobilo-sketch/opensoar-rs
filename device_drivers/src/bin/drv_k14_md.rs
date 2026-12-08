// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber k14 (MultipleDevices), Rust-Seite; Zeilenformat siehe vergleich/drv_k14_md.cpp.
mod k14_common;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use device_drivers::multiple_devices::{DeviceDescriptor, MultipleDevices, PortListener};
use device_drivers::port::Env;
use engine_airspace::radio_frequency::RadioFrequency;
use k14_common::*;
use nmea::ext::TransponderCode;
use std::cell::RefCell;
use std::io::BufRead;
use std::rc::Rc;

type Log = Rc<RefCell<String>>;

fn md_d(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}

struct TestDev {
    idx: usize,
    vega: bool,
    log: Log,
}
impl TestDev {
    fn l(&self, s: &str) {
        self.log.borrow_mut().push_str(&format!("{}:{};", self.idx, s));
    }
    fn c(env: &mut dyn Env) -> &'static str {
        if env.is_cancelled() { "C" } else { "-" }
    }
}
impl Drop for TestDev {
    fn drop(&mut self) {
        self.l("del");
    }
}
impl DeviceDescriptor for TestDev {
    type Basic = i32;
    type Derived = i32;
    fn set_dispatcher(&mut self, exclude: usize) {
        self.l(&format!("sd{}", exclude));
    }
    fn on_sys_ticker(&mut self) {
        self.l("tick");
    }
    fn open(&mut self, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("open{}", c));
        env.set_progress_position(self.idx as u32);
    }
    fn close(&mut self) {
        self.l("close");
    }
    fn auto_reopen(&mut self, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("reopen{}", c));
    }
    fn is_vega(&self) -> bool {
        self.vega
    }
    fn write_nmea(&mut self, text: &str, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("nmea={}{}", text, c));
    }
    fn put_mac_cready(&mut self, v: f64, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("mc{}{}", md_d(v), c));
    }
    fn put_bugs(&mut self, v: f64, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("bugs{}{}", md_d(v), c));
    }
    fn put_ballast(&mut self, f: f64, o: f64, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("ball{},{}{}", md_d(f), md_d(o), c));
    }
    fn put_volume(&mut self, v: u32, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("vol{}{}", v, c));
    }
    fn put_pilot_event(&mut self, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("pev{}", c));
    }
    fn put_active_frequency(&mut self, f: RadioFrequency, name: &[u8], env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("af{}={}{}", if f.is_defined() { f.get_kilo_hertz() } else { 0 }, String::from_utf8_lossy(name), c));
    }
    fn put_standby_frequency(&mut self, f: RadioFrequency, name: &[u8], env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("sf{}={}{}", if f.is_defined() { f.get_kilo_hertz() } else { 0 }, String::from_utf8_lossy(name), c));
    }
    fn put_transponder_code(&mut self, code: TransponderCode, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("tc{}{}", code.value, c));
    }
    fn put_qnh(&mut self, p: AtmosphericPressure, env: &mut dyn Env) {
        let c = Self::c(env);
        self.l(&format!("qnh{}{}", md_d(p.value), c));
    }
    fn on_sensor_update(&mut self, b: &i32) {
        self.l(&format!("su{}", b));
    }
    fn on_calculated_update(&mut self, b: &i32, c: &i32) {
        self.l(&format!("cu{},{}", b, c));
    }
}

struct Lis {
    id: u32,
    log: Log,
}
impl PortListener for Lis {
    fn port_state_changed(&mut self) {
        self.log.borrow_mut().push_str(&format!("L{}.state;", self.id));
    }
    fn port_error(&mut self, msg: &str) {
        self.log.borrow_mut().push_str(&format!("L{}.err={};", self.id, msg));
    }
}

struct Lis0 {
    id: u32,
    log: Log,
}
impl PortListener for Lis0 {
    fn port_state_changed(&mut self) {
        self.log.borrow_mut().push_str(&format!("L{}.state;", self.id));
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
        let port = new_port(t[1], t[3], t[4]);
        let mut env = new_env(t[2]);
        let log: Log = Rc::new(RefCell::new(String::new()));
        let vega: Vec<bool> = (0..8).map(|i| t[5].as_bytes().get(i) == Some(&b'1')).collect();
        {
            let lg = log.clone();
            let mut md = MultipleDevices::new(|i| {
                let d = TestDev { idx: i, vega: vega[i], log: lg.clone() };
                d.l("new");
                d
            });
            for c in &t[6..] {
                let a = if c.len() >= 2 { &c[2..] } else { "" };
                let d1 = |s: &str| c_strtod(s);
                let c: &str = c;
                if c == "tk" {
                    md.tick();
                } else if c == "op" {
                    md.open(&mut env);
                } else if c == "cl" {
                    md.close();
                } else if c == "ar" {
                    md.auto_reopen(&mut env);
                } else if c == "hv" {
                    log.borrow_mut().push_str(if md.has_vega() { "HV1;" } else { "HV0;" });
                } else if c.starts_with("vw") {
                    md.vega_write_nmea(a, &mut env);
                } else if c.starts_with("mc") {
                    md.put_mac_cready(d1(a), &mut env);
                } else if c.starts_with("bg") {
                    md.put_bugs(d1(a), &mut env);
                } else if c.starts_with("bl") {
                    let p = a.find(':').unwrap();
                    md.put_ballast(d1(&a[..p]), d1(&a[p + 1..]), &mut env);
                } else if c.starts_with("vo") {
                    md.put_volume(a.parse().unwrap_or(0), &mut env);
                } else if c == "pe" {
                    md.put_pilot_event(&mut env);
                } else if c.starts_with("af") || c.starts_with("sf") {
                    let p = a.find(':').unwrap();
                    let khz: u32 = a[..p].parse().unwrap_or(0);
                    let nm = &a.as_bytes()[p + 1..];
                    let f = if khz != 0 { RadioFrequency::from_kilo_hertz(khz) } else { RadioFrequency::null() };
                    if c.starts_with('a') {
                        md.put_active_frequency(f, nm, &mut env);
                    } else {
                        md.put_standby_frequency(f, nm, &mut env);
                    }
                } else if c.starts_with("tc") {
                    md.put_transponder_code(TransponderCode::new(a.parse().unwrap_or(0)), &mut env);
                } else if c.starts_with("qn") {
                    md.put_qnh(AtmosphericPressure::hecto_pascal(d1(a)), &mut env);
                } else if c.starts_with("su") {
                    md.notify_sensor_update(&a.parse().unwrap_or(0));
                } else if c.starts_with("cu") {
                    let p = a.find(':').unwrap();
                    md.notify_calculated_update(&a[..p].parse().unwrap_or(0), &a[p + 1..].parse().unwrap_or(0));
                } else if c.starts_with("al") {
                    let id: u32 = a.parse().unwrap_or(0);
                    let l: Box<dyn PortListener> = if id >= 5 { Box::new(Lis0 { id, log: log.clone() }) } else { Box::new(Lis { id, log: log.clone() }) };
                    md.add_port_listener(id as usize, l);
                } else if c.starts_with("rl") {
                    md.remove_port_listener(a.parse::<u32>().unwrap_or(0) as usize);
                } else if c == "ps" {
                    md.port_state_changed();
                } else if c.starts_with("pr") {
                    md.port_error(a);
                } else {
                    log.borrow_mut().push_str("?;");
                }
            }
        }
        let res = log.borrow().clone();
        println!("{}", tail(&res, "-", &port, &env));
    }
}
