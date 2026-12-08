// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k20_warn.cpp (gleiches Zeilenprotokoll, Welle k20):
// ProtectedAirspaceWarningManager und AirspaceWarningCopy auf einem AirspaceWarningManager.
use basis_core::{AtmosphericPressure, TimeStamp};
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::airspaces::Airspaces;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, AirspaceWarningConfig, AirspaceWarningManager};
use engine_glide::{AircraftState, GlidePolar};
use engine_task::stats::task_stats::TaskStats;
use geo_core::{AltitudeReference, GeoPoint};
use luftraumleser::airspace_warning_copy::{AirspaceWarningCopy, ProtectedAirspaceWarningManager};
use math_core::Angle;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

fn hx(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl Args<'_> {
    fn n(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(self.it.next().unwrap(), 16).unwrap())
    }
    fn i(&mut self) -> i32 {
        self.it.next().unwrap().parse().unwrap()
    }
    fn u(&mut self) -> u32 {
        self.it.next().unwrap().parse().unwrap()
    }
    fn s(&mut self) -> String {
        self.it.next().unwrap().to_string()
    }
    fn gp(&mut self) -> GeoPoint {
        let lon = self.n();
        let lat = self.n();
        GeoPoint::new(Angle::native(lon), Angle::native(lat))
    }
    fn fs(&mut self) -> AircraftState {
        let mut s = AircraftState::blank();
        s.location = self.gp();
        s.altitude = self.n();
        s.altitude_agl = self.n();
        s.working_band_fraction = self.n();
        s.time = TimeStamp::new(self.n());
        s.ground_speed = self.n();
        s.track = Angle::native(self.n());
        s.vario = self.n();
        s
    }
    fn wpolar(&mut self) -> GlidePolar {
        let inv = self.i();
        let mc = self.n();
        let bugs = self.n();
        let ballast = self.n();
        if inv != 0 { GlidePolar::invalid() } else { GlidePolar::new(mc, bugs, ballast) }
    }
    #[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
    fn wcfg(&mut self) -> AirspaceWarningConfig {
        let mut c = AirspaceWarningConfig::default();
        c.warning_time = self.u();
        c.repetitive_sound = self.i() != 0;
        c.acknowledgement_time = self.u();
        c.altitude_warning_margin = self.u();
        let bits = self.s();
        for (k, ch) in bits.bytes().enumerate().take(c.class_warnings.len()) {
            c.class_warnings[k] = ch == b'1';
        }
        c
    }
}

fn act(code: i32) -> AirspaceActivity {
    let mut a = AirspaceActivity::new();
    if code == 100 {
        a.set_weekdays();
    } else if code == 101 {
        a.set_weekend();
    } else {
        a = AirspaceActivity::from_day_of_week(code as i8);
    }
    a
}

fn id_of(p: &AirspacePtr) -> *const () {
    Rc::as_ptr(p) as *const ()
}

fn snap(
    o: &mut String,
    m: &mut AirspaceWarningManager,
    changed: bool,
    s0: engine_airspace::Serial,
    pool: &BTreeMap<i32, AirspacePtr>,
    idof: &HashMap<*const (), i32>,
) {
    let serial_changed = s0 != m.get_serial();
    let prot = ProtectedAirspaceWarningManager::new(m);
    let mut copy = AirspaceWarningCopy::new();
    copy.visit_protected(&prot);
    o.push_str(&format!(
        "{} {} {} {}",
        changed as i32,
        serial_changed as i32,
        prot.is_empty() as i32,
        copy.get_serial().value()
    ));
    o.push_str(&format!(" L{}", copy.get_locations().len()));
    for l in copy.get_locations() {
        o.push_str(&format!(" {},{}", hx(l.longitude.native_value()), hx(l.latitude.native_value())));
    }
    o.push_str(" ;");
    for p in pool.values() {
        o.push_str(&format!(
            " {}{}{}{}",
            copy.has_warning(p) as i32,
            copy.is_acked(p) as i32,
            copy.is_inside(p) as i32,
            prot.get_ack_day(p) as i32
        ));
    }
    o.push_str(" ; T ");
    match prot.get_top_warning() {
        Some(top) => o.push_str(&format!(
            "{}:{}:{}:{}",
            idof[&id_of(&top.get_airspace_ptr())],
            top.get_warning_state() as i32,
            top.is_ack_expired() as i32,
            top.get_ack_day() as i32
        )),
        None => o.push('-'),
    }
}

fn warn(line: &str) -> String {
    let mut a = Args { it: line.split_whitespace() };
    a.it.next();
    let mut o = String::new();
    let cfg = a.wcfg();
    let ptg = a.n();
    let ptf = a.n();
    let mut pol = a.wpolar();
    let s0st = a.fs();
    let mut as_ = Airspaces::new();
    let mut pool: BTreeMap<i32, AirspacePtr> = BTreeMap::new();
    let mut idof: HashMap<*const (), i32> = HashMap::new();
    let nas = a.i();
    for _ in 0..nas {
        let id = a.i();
        let loc = a.gp();
        let r = a.n();
        let cls = a.i();
        let days = a.i();
        let base = AirspaceAltitude { altitude: a.n(), flight_level: 0.0, altitude_above_terrain: 0.0, reference: AltitudeReference::MSL };
        let top = AirspaceAltitude { altitude: a.n(), flight_level: 0.0, altitude_above_terrain: 0.0, reference: AltitudeReference::MSL };
        let mut p = AbstractAirspace::new_circle(loc, r);
        let c = AirspaceClass::from_u8(cls as u8).unwrap();
        p.set_properties(String::new(), c, c, base, top);
        p.set_days(act(days));
        let ptr: AirspacePtr = Rc::new(RefCell::new(p));
        pool.insert(id, Rc::clone(&ptr));
        idof.insert(id_of(&ptr), id);
        as_.add(ptr);
    }
    as_.optimise();
    as_.set_flight_levels(AtmosphericPressure::hecto_pascal(1013.25));
    let nops = a.i();
    let no_ts = TaskStats::default();
    let mut m = AirspaceWarningManager::new(&cfg, &as_);
    m.set_prediction_time_glide(ptg);
    m.set_prediction_time_filter(ptf);
    m.reset(&s0st);
    for k in 0..nops {
        let op = a.s();
        let sb = m.get_serial();
        let mut changed = false;
        o.push_str(&format!("{}| {} ", if k > 0 { " " } else { "" }, op));
        match op.as_str() {
            "u" => {
                let st = a.fs();
                let circ = a.i() != 0;
                let dt = a.u();
                changed = m.update(&st, &pol, &no_ts, circ, dt);
            }
            "ack" => {
                let id = a.i();
                ProtectedAirspaceWarningManager::new(&mut m).acknowledge(&pool[&id]);
            }
            "ackw" => {
                let id = a.i();
                let set = a.i() != 0;
                ProtectedAirspaceWarningManager::new(&mut m).acknowledge_warning(&pool[&id], set);
            }
            "acki" => {
                let id = a.i();
                let set = a.i() != 0;
                ProtectedAirspaceWarningManager::new(&mut m).acknowledge_inside(&pool[&id], set);
            }
            "ackd" => {
                let id = a.i();
                let set = a.i() != 0;
                ProtectedAirspaceWarningManager::new(&mut m).acknowledge_day(&pool[&id], set);
            }
            "acka" => ProtectedAirspaceWarningManager::new(&mut m).acknowledge_all(),
            "clear" => ProtectedAirspaceWarningManager::new(&mut m).clear(),
            "rst" => {
                let st = a.fs();
                m.reset(&st);
            }
            "act" => as_.set_activity(act(a.i())),
            "pol" => pol = a.wpolar(),
            "gad" => {
                let id = a.i();
                o.push_str(&format!("{} ", ProtectedAirspaceWarningManager::new(&mut m).get_ack_day(&pool[&id]) as i32));
            }
            _ => {}
        }
        snap(&mut o, &mut m, changed, sb, &pool, &idof);
    }
    o
}

fn main() {
    let stdin = io::stdin();
    let mut so = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.split_whitespace().next().is_none() {
            let _ = writeln!(so);
            continue;
        }
        if line.starts_with("warn ") {
            let _ = writeln!(so, "{}", warn(&line));
        } else {
            let _ = writeln!(so, "?");
        }
    }
}
