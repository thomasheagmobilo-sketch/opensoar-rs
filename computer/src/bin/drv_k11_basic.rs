// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k11_basic: Spiegel von vergleich/drv_k11_basic.cpp.
#[path = "k1_gemein/mod.rs"]
mod g;

use basis_core::AtmosphericPressure;
use computer::basic_computer::BasicComputer;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use geo_core::SpeedVector;
use math_core::Angle;
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let _typ = it.next();
        let navbaro: u32 = it.next().unwrap().parse().unwrap();
        let qnh = g::h2d(it.next().unwrap());
        let qa: u32 = it.next().unwrap().parse().unwrap();
        let n: u32 = it.next().unwrap().parse().unwrap();
        let mut cs = ComputerSettings::zeroed();
        cs.features.nav_baro_altitude_enabled = navbaro != 0;
        cs.pressure = AtmosphericPressure::hecto_pascal(qnh);
        if qa != 0 {
            cs.pressure_available.update(basis_core::TimeStamp::new(1.0));
        } else {
            cs.pressure_available.clear();
        }
        let mut bc = BasicComputer::default();
        let mut basic = MoreData::zeroed();
        basic.reset();
        let mut last = MoreData::zeroed();
        last.reset();
        let mut last_gps = MoreData::zeroed();
        last_gps.reset();
        let mut calc = DerivedInfo::zeroed();
        calc.reset();
        let mut o = String::new();
        for _ in 0..n {
            let st = g::read_step(&mut it);
            last = basic.clone();
            g::apply(&mut basic, &st);
            basic.pressure_altitude = st.e[4];
            if (st.f2 >> 3) & 1 != 0 {
                let ck = basic.clock;
                basic.pressure_altitude_available.update(ck);
            } else {
                basic.pressure_altitude_available.clear();
            }
            basic.dyn_pressure = AtmosphericPressure::hecto_pascal(st.e[5]);
            if (st.f2 >> 8) & 1 != 0 {
                let ck = basic.clock;
                basic.dyn_pressure_available.update(ck);
            } else {
                basic.dyn_pressure_available.clear();
            }
            basic.pitot_pressure = AtmosphericPressure::hecto_pascal(st.e[6]);
            if (st.f2 >> 9) & 1 != 0 {
                let ck = basic.clock;
                basic.pitot_pressure_available.update(ck);
            } else {
                basic.pitot_pressure_available.clear();
            }
            basic.noncomp_vario = st.e[7];
            if (st.f2 >> 10) & 1 != 0 {
                let ck = basic.clock;
                basic.noncomp_vario_available.update(ck);
            } else {
                basic.noncomp_vario_available.clear();
            }
            basic.acceleration.available = (st.f2 >> 6) & 1 != 0;
            basic.acceleration.real = (st.f2 >> 7) & 1 != 0;
            calc.flight.flying = st.f2 & 1 != 0;
            calc.wind = SpeedVector::new(Angle::degrees(st.e[0]), st.e[1]);
            if (st.f2 >> 1) & 1 != 0 {
                calc.wind_available.update(basic.clock);
            } else {
                calc.wind_available.clear();
            }
            calc.circling_info.turn_rate_heading = Angle::degrees(st.e[2]);
            calc.vario.sink_rate = st.e[3];
            if (st.f2 >> 5) & 1 != 0 {
                bc = BasicComputer::default();
            }
            if (st.f2 >> 4) & 1 != 0 {
                let q = if cs.pressure_available.is_valid() { cs.pressure } else { AtmosphericPressure::zero() };
                BasicComputer::fill(&mut basic, q, &cs.features);
            } else {
                BasicComputer::fill_settings(&mut basic, &cs);
            }
            bc.compute(&mut basic, &last, &last_gps, &calc);
            o.push(';');
            g::d(&mut o, basic.nav_altitude);
            g::d(&mut o, basic.energy_height);
            g::d(&mut o, basic.te_altitude);
            g::d(&mut o, basic.gps_vario);
            g::val(&mut o, &basic.gps_vario_available);
            g::d(&mut o, basic.brutto_vario);
            g::val(&mut o, &basic.brutto_vario_available);
            g::d(&mut o, basic.netto_vario);
            g::val(&mut o, &basic.netto_vario_available);
            g::d(&mut o, basic.static_pressure.get_pascal());
            g::val(&mut o, &basic.static_pressure_available);
            g::d(&mut o, basic.pressure_altitude);
            g::val(&mut o, &basic.pressure_altitude_available);
            g::ang(&mut o, basic.track);
            g::val(&mut o, &basic.track_available);
            g::d(&mut o, basic.ground_speed);
            g::val(&mut o, &basic.ground_speed_available);
            g::d(&mut o, basic.true_airspeed);
            g::d(&mut o, basic.indicated_airspeed);
            g::val(&mut o, &basic.airspeed_available);
            g::i(&mut o, basic.airspeed_real as i64);
            g::ang(&mut o, basic.attitude.heading);
            g::val(&mut o, &basic.attitude.heading_available);
            g::ang(&mut o, basic.attitude.bank_angle);
            g::val(&mut o, &basic.attitude.bank_angle_available);
            g::ang(&mut o, basic.attitude.pitch_angle);
            g::val(&mut o, &basic.attitude.pitch_angle_available);
            g::d(&mut o, basic.acceleration.g_load);
            g::i(&mut o, basic.acceleration.available as i64);
            g::i(&mut o, basic.acceleration.real as i64);
            g::val(&mut o, &basic.baro_altitude_available);
            g::d(&mut o, basic.baro_altitude);
            if (st.f2 >> 2) & 1 != 0 {
                last_gps = basic.clone();
            }
        }
        writeln!(out, "{}", o).unwrap();
    }
}
