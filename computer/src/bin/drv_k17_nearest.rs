// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k17_nearest: Spiegel von vergleich/drv_k17_nearest.cpp (gleiches Zeilenprotokoll, Gleitkommazahlen als Hex der Bits).
#![allow(clippy::field_reassign_with_default)]
use basis_core::{AtmosphericPressure, TimeStamp};
use computer::nearest_airspace::NearestAirspace;
use computer::state::{DerivedInfo, MoreData};
use engine_airspace::abstract_airspace::AbstractAirspace;
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::altitude::AirspaceAltitude;
use engine_airspace::class::AirspaceClass;
use engine_airspace::{AirspaceActivity, AirspaceWarningConfig, AirspaceWarningManager, Airspaces};
use geo_core::{AltitudeReference, GeoPoint};
use math_core::Angle;
use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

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
    fn s(&mut self) -> String {
        self.it.next().unwrap().to_string()
    }
    fn u(&mut self) -> u32 {
        self.it.next().unwrap().parse().unwrap()
    }
    fn gp(&mut self) -> GeoPoint {
        let lon = self.n();
        let lat = self.n();
        GeoPoint::new(Angle::native(lon), Angle::native(lat))
    }
    fn alt(&mut self) -> AirspaceAltitude {
        let reference = match self.i() {
            0 => AltitudeReference::AGL,
            1 => AltitudeReference::MSL,
            _ => AltitudeReference::STD,
        };
        AirspaceAltitude { reference, altitude: self.n(), flight_level: self.n(), altitude_above_terrain: self.n() }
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

fn main() {
    let stdin = io::stdin();
    let mut w = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.split_whitespace().next().is_none() {
            continue;
        }
        let mut a = Args { it: line.split_whitespace() };
        let mode = a.i();
        let qnh = a.n();
        let actc = a.i();
        let opt = a.i();
        let nas = a.i();
        let mut asp = Airspaces::new();
        let mut pool: Vec<AirspacePtr> = Vec::new();
        for _ in 0..nas {
            let kind = a.i();
            let mut p = if kind == 0 {
                let loc = a.gp();
                let r = a.n();
                AbstractAirspace::new_circle(loc, r)
            } else {
                let convex = a.i();
                let n = a.i();
                let pts: Vec<GeoPoint> = (0..n).map(|_| a.gp()).collect();
                let mut p = AbstractAirspace::new_polygon(&pts);
                if convex != 0 {
                    p.make_convex();
                }
                p
            };
            let name = a.s();
            let cls = a.i();
            let typ = a.i();
            let base = a.alt();
            let top = a.alt();
            let days = a.i();
            p.set_properties(name, AirspaceClass::from_u8(cls as u8).unwrap(), AirspaceClass::from_u8(typ as u8).unwrap(), base, top);
            p.set_days(act(days));
            let ptr: AirspacePtr = Rc::new(RefCell::new(p));
            pool.push(ptr.clone());
            asp.add(ptr);
        }
        if opt != 0 {
            asp.optimise();
        }
        asp.set_flight_levels(AtmosphericPressure::hecto_pascal(qnh));
        asp.set_activity(act(actc));
        let warn = a.i();
        let mut cfg = AirspaceWarningConfig::default();
        let mut acks: Vec<i32> = Vec::new();
        if warn != 0 {
            cfg.warning_time = a.u();
            cfg.acknowledgement_time = a.u();
            cfg.altitude_warning_margin = a.u();
            let bits = a.s();
            for (k, ch) in bits.bytes().enumerate().take(cfg.class_warnings.len()) {
                cfg.class_warnings[k] = ch == b'1';
            }
            let na = a.i();
            for _ in 0..na {
                acks.push(a.i());
            }
        }
        if !asp.is_empty() && !asp.get_projection().is_valid() {
            writeln!(w, "I").unwrap();
            continue;
        }
        let mut basic = MoreData::zeroed();
        let mut calc = DerivedInfo::zeroed();
        let loc_av = a.i();
        let loc = a.gp();
        let baro_av = a.i();
        let gps_av = a.i();
        let nav_alt = a.n();
        let agl = a.n();
        basic.info.location = loc;
        let one = TimeStamp::new(1.0);
        if loc_av != 0 {
            basic.location_available.update(one);
        }
        if baro_av != 0 {
            basic.baro_altitude_available.update(one);
        }
        if gps_av != 0 {
            basic.gps_altitude_available.update(one);
        }
        basic.nav_altitude = nav_alt;
        calc.terrain.altitude_agl = agl;
        let mut mgr = None;
        if warn != 0 {
            let mut m = AirspaceWarningManager::new(&cfg, &asp);
            for &k in &acks {
                if k >= 0 && (k as usize) < pool.len() {
                    m.acknowledge_day(&pool[k as usize], true);
                }
            }
            mgr = Some(m);
        }
        let r = if mode == 0 {
            NearestAirspace::find_horizontal(&basic, mgr.as_ref(), &asp)
        } else {
            NearestAirspace::find_vertical(&basic, &calc, mgr.as_ref(), &asp)
        };
        match &r.airspace {
            None => writeln!(w, "0").unwrap(),
            Some(p) => {
                let id = pool.iter().position(|q| Rc::ptr_eq(q, p)).unwrap();
                writeln!(w, "1 {} {:016x}", id, r.distance.to_bits()).unwrap();
            }
        }
    }
}
