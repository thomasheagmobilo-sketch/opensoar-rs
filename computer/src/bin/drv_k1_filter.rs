// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k1_filter: Spiegel von vergleich/drv_k1_filter.cpp.
#[path = "k1_gemein/mod.rs"]
mod g;

use basis_core::{Temperature, TimeStamp};
use computer::auto_qnh::AutoQnh;
use computer::average_vario_computer::AverageVarioComputer;
use computer::climb_average_calculator::ClimbAverageCalculator;
use computer::cu_computer::CuComputer;
use computer::glide_ratio_computer::GlideRatioComputer;
use computer::ground_speed_computer::GroundSpeedComputer;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use computer::thermal_base::estimate_thermal_base;
use engine_trace_wp::waypoint::{Waypoint, WaypointType, Waypoints};
use geo_core::flat::FlatGeoPoint;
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
        let aeff: u32 = it.next().unwrap().parse().unwrap();
        let qnh_time: u32 = it.next().unwrap().parse().unwrap();
        let cac_init: u32 = it.next().unwrap().parse().unwrap();
        let grc_init: u32 = it.next().unwrap().parse().unwrap();
        let nwp: u32 = it.next().unwrap().parse().unwrap();
        let mut wps = Waypoints::new();
        for _ in 0..nwp {
            let a = it.next().unwrap();
            let b = it.next().unwrap();
            let c = it.next().unwrap();
            let he: u32 = it.next().unwrap().parse().unwrap();
            let ty: u32 = it.next().unwrap().parse().unwrap();
            let mut w = Waypoint::new(g::geo(g::h2d(a), g::h2d(b)));
            w.elevation = g::h2d(c);
            w.has_elevation = he != 0;
            w.type_ = WaypointType::from_index(ty as u8);
            w.id = 0;
            w.flat_location = FlatGeoPoint::new(0, 0);
            wps.append_new(w);
        }
        wps.optimise();
        let n: u32 = it.next().unwrap().parse().unwrap();

        let mut cac = ClimbAverageCalculator::zeroed();
        let mut avc = AverageVarioComputer::new();
        let mut gsc = GroundSpeedComputer::new();
        let mut grc = GlideRatioComputer::zeroed();
        let mut qnh = AutoQnh::new(qnh_time);
        let mut cu = CuComputer::new();
        let mut basic = MoreData::zeroed();
        basic.reset();
        let mut calc = DerivedInfo::zeroed();
        calc.reset();
        let mut settings = ComputerSettings::zeroed();
        settings.average_eff_time = aeff as u8;
        if cac_init != 0 {
            cac.reset();
        }
        if grc_init != 0 {
            grc.reset();
        }
        cu.reset();
        avc.reset();

        let mut o = String::new();
        for _ in 0..n {
            let st = g::read_step(&mut it);
            g::apply(&mut basic, &st);
            calc.flight.flying = st.f2 & 1 != 0;
            calc.flight.on_ground = (st.f2 >> 1) & 1 != 0;
            calc.circling_info.circling = (st.f2 >> 2) & 1 != 0;
            let last_circling = (st.f2 >> 3) & 1 != 0;
            calc.terrain.terrain_valid = (st.f2 >> 4) & 1 != 0;
            calc.terrain.terrain_altitude = st.e[6];
            calc.terrain.altitude_agl = st.e[7];
            if (st.f2 >> 7) & 1 != 0 {
                settings.pressure_available.update(basic.clock);
            } else {
                settings.pressure_available.clear();
            }
            settings.forecast_temperature = Temperature::from_celsius(20.0 + ((st.f2 >> 10) & 15) as f64);
            if (st.f2 >> 5) & 1 != 0 {
                cac.reset();
            }
            if (st.f2 >> 6) & 1 != 0 {
                grc.reset();
            }
            if (st.f2 >> 8) & 1 != 0 {
                qnh.reset();
            }

            if (st.f2 >> 9) & 1 == 0 {
                gsc.compute(&mut basic);
            }
            let circ = calc.circling_info.circling;
            avc.compute(&basic, circ, last_circling, &mut calc.vario);
            let mut v = calc.vario;
            grc.compute(&basic, &calc, &mut v, &settings);
            calc.vario = v;
            qnh.process(&basic, &mut calc, &settings, &wps);
            cu.compute(&basic, &calc, &settings);
            let cav = cac.get_average(basic.time, basic.gps_altitude, st.e[0]);
            let cex = cac.expired(TimeStamp::new(st.c[1]), st.e[1]);
            let (gl, ga) = estimate_thermal_base(
                None,
                basic.location,
                st.e[2],
                st.e[3],
                SpeedVector::new(Angle::degrees(st.e[4]), st.e[5]),
            );

            o.push(';');
            g::d(&mut o, basic.ground_speed);
            g::val(&mut o, &basic.ground_speed_available);
            g::d(&mut o, calc.vario.average);
            g::d(&mut o, calc.vario.netto_average);
            g::d(&mut o, calc.vario.gr);
            g::d(&mut o, calc.vario.average_gr);
            g::i(&mut o, grc.gr_calculator_initialised as i64);
            g::loc(&mut o, &grc.last_location);
            g::d(&mut o, grc.last_altitude);
            g::val(&mut o, &grc.last_location_available);
            let gc = &grc.gr_calculator;
            g::i(&mut o, gc.totaldistance as i64);
            g::i(&mut o, gc.start as i64);
            g::i(&mut o, gc.size as i64);
            g::i(&mut o, gc.valid as i64);
            let mut h = 0u64;
            for r in 0..180 {
                h = g::mix(h, gc.records[r].distance as f64);
                h = g::mix(h, gc.records[r].altitude as f64);
            }
            g::i(&mut o, (h >> 1) as i64);
            g::i(&mut o, qnh.countdown_autoqnh as i64);
            g::d(&mut o, calc.pressure.get_pascal());
            g::val(&mut o, &calc.pressure_available);
            let cs = &cu.cu_sonde;
            g::d(&mut o, cs.thermal_height);
            g::d(&mut o, cs.cloud_base);
            g::i(&mut o, cs.last_level as i64);
            g::d(&mut o, cs.ground_height);
            g::d(&mut o, cs.max_ground_temperature.to_kelvin());
            let mut hc = 0u64;
            for l in cs.cslevels.iter() {
                hc = g::mix(hc, l.dry_temperature.to_kelvin());
                hc = g::mix(hc, l.air_temperature.to_kelvin());
                hc = g::mix(hc, l.dewpoint.to_kelvin());
                hc = g::mix(hc, l.thermal_index.to_kelvin());
                hc = g::mix(hc, l.has_data as u8 as f64);
                hc = g::mix(hc, l.has_dewpoint as u8 as f64);
                hc = g::mix(hc, l.thermal_height);
                hc = g::mix(hc, l.cloud_base);
            }
            g::i(&mut o, (hc >> 1) as i64);
            g::d(&mut o, cav);
            g::i(&mut o, cex as i64);
            g::i(&mut o, cac.newest_val_index as i64);
            let mut hh = 0u64;
            for r in 0..40 {
                hh = g::mix(hh, cac.history[r].time.to_duration());
                hh = g::mix(hh, cac.history[r].altitude);
            }
            g::i(&mut o, (hh >> 1) as i64);
            g::loc(&mut o, &gl);
            g::d(&mut o, ga);
        }
        writeln!(out, "{}", o).unwrap();
    }
}
