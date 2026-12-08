// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k1_wind: Spiegel von vergleich/drv_k1_wind.cpp.
#[path = "k1_gemein/mod.rs"]
mod g;

use computer::settings::WindSettings;
use computer::state::{DerivedInfo, MoreData};
use computer::wind::computer::WindComputer;
use computer::wind::measurement_list::WindMeasurementList;
use basis_core::TimeStamp;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use geo_core::SpeedVector;
use math_core::Angle;
use std::io::{self, BufRead, Write};

fn sv(o: &mut String, v: &SpeedVector) {
    g::ang(o, v.bearing);
    g::d(o, v.norm);
}

/// Fall-Typ "liste": Spiegel von list_case in drv_k1_wind.cpp.
fn list_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut wl = WindMeasurementList::new();
    let ts = |t: &str| TimeStamp::new(g::h2d(t));
    for _ in 0..n {
        let op = it.next().unwrap();
        o.push(';');
        match op {
            "A" => {
                let a = it.next().unwrap();
                let b = it.next().unwrap();
                let c = it.next().unwrap();
                let d = it.next().unwrap();
                let q: u32 = it.next().unwrap().parse().unwrap();
                wl.add_measurement(ts(a), SpeedVector::new(Angle::degrees(g::h2d(b)), g::h2d(c)), g::h2d(d), q);
            }
            "G" => {
                let a = it.next().unwrap();
                let b = it.next().unwrap();
                let (v, f) = wl.get_wind(ts(a), g::h2d(b));
                g::d(o, v.x);
                g::d(o, v.y);
                g::i(o, f as i64);
            }
            "L" => {
                let a = it.next().unwrap();
                let i = wl.get_least_important_item(ts(a));
                g::i(o, i as i64);
                g::i(o, wl.measurements[i].score(ts(a)) as i64);
            }
            _ => wl.reset(),
        }
        g::i(o, wl.measurements.len() as i64);
        let mut hm: u64 = 0;
        for m in wl.measurements.iter() {
            hm = g::mix(hm, m.vector.x);
            hm = g::mix(hm, m.vector.y);
            hm = g::mix(hm, m.quality as f64);
            hm = g::mix(hm, m.time.to_duration());
            hm = g::mix(hm, m.altitude);
        }
        g::i(o, (hm >> 1) as i64);
    }
    o.push_str(" |");
    for m in wl.measurements.iter() {
        g::d(o, m.vector.x);
        g::d(o, m.vector.y);
        g::i(o, m.quality as i64);
        g::ts(o, m.time);
        g::d(o, m.altitude);
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let typ = it.next();
        if typ == Some("liste") {
            let mut o = String::new();
            list_case(&mut it, &mut o);
            writeln!(out, "{}", o).unwrap();
            continue;
        }
        let circ: u32 = it.next().unwrap().parse().unwrap();
        let zig: u32 = it.next().unwrap().parse().unwrap();
        let ext: u32 = it.next().unwrap().parse().unwrap();
        let pk: u32 = it.next().unwrap().parse().unwrap();
        let bugs = g::h2d(it.next().unwrap());
        let ballast = g::h2d(it.next().unwrap());
        let n: u32 = it.next().unwrap().parse().unwrap();
        let gp = if pk != 0 { GlidePolar::new(1.0, bugs, ballast) } else { GlidePolar::invalid() };
        let mut ws = WindSettings::zeroed();
        ws.circling_wind = circ != 0;
        ws.zig_zag_wind = zig != 0;
        ws.external_wind = ext != 0;
        ws.manual_wind_available.clear();
        let mut wc = WindComputer::zeroed();
        wc.reset();
        let mut basic = MoreData::zeroed();
        basic.reset();
        let mut calc = DerivedInfo::zeroed();
        calc.reset();

        let mut o = String::new();
        for _ in 0..n {
            let st = g::read_step(&mut it);
            g::apply(&mut basic, &st);
            calc.flight.flying = st.f2 & 1 != 0;
            calc.circling_info.circling = (st.f2 >> 2) & 1 != 0;
            calc.circling_info.turn_rate = Angle::degrees(st.e[0]);
            basic.acceleration.available = (st.f2 >> 3) & 1 != 0;
            basic.acceleration.real = (st.f2 >> 4) & 1 != 0;
            basic.acceleration.g_load = st.e[1];
            basic.external_wind = SpeedVector::new(Angle::degrees(st.e[2]), st.e[3]);
            if (st.f2 >> 5) & 1 != 0 {
                let ck = basic.clock;
                basic.external_wind_available.update(ck);
            } else {
                basic.external_wind_available.clear();
            }
            ws.manual_wind = SpeedVector::new(Angle::degrees(st.e[4]), st.e[5]);
            if (st.f2 >> 6) & 1 != 0 {
                ws.manual_wind_available.update(basic.clock);
            } else {
                ws.manual_wind_available.clear();
            }
            if (st.f2 >> 7) & 1 != 0 {
                wc.reset();
            }

            wc.compute(&ws, &gp, &basic, &mut calc);
            wc.compute_head_wind(&basic, &mut calc);
            wc.select(&ws, &basic, &mut calc);

            o.push(';');
            sv(&mut o, &calc.estimated_wind);
            g::val(&mut o, &calc.estimated_wind_available);
            sv(&mut o, &calc.wind);
            g::val(&mut o, &calc.wind_available);
            g::i(&mut o, calc.wind_source as i64);
            g::d(&mut o, calc.head_wind);
            g::val(&mut o, &calc.head_wind_available);
            g::i(&mut o, wc.ekf_active as i64);
            let cw = &wc.circling_wind;
            g::val(&mut o, &cw.last_track_available);
            g::val(&mut o, &cw.last_ground_speed_available);
            g::i(&mut o, cw.circle_count as i64);
            g::i(&mut o, cw.active as i64);
            g::ang(&mut o, cw.current_circle);
            g::ang(&mut o, cw.last_track);
            g::i(&mut o, cw.samples.len() as i64);
            let mut hs: u64 = 0;
            for s in cw.samples.iter() {
                hs = g::mix(hs, s.time.to_duration());
                hs = g::mix(hs, s.vector.bearing.native_value());
                hs = g::mix(hs, s.vector.norm);
            }
            g::i(&mut o, (hs >> 1) as i64);
            let eg = &wc.wind_ekf;
            g::d(&mut o, eg.ekf.x[0] as f64);
            g::d(&mut o, eg.ekf.x[1] as f64);
            g::d(&mut o, eg.ekf.x[2] as f64);
            g::d(&mut o, eg.ekf.k as f64);
            g::i(&mut o, eg.reset_pending as i64);
            g::val(&mut o, &eg.last_ground_speed_available);
            g::val(&mut o, &eg.last_airspeed_available);
            g::i(&mut o, eg.i as i64);
            g::ts(&mut o, eg.time_blackout);
            let ss = &wc.wind_store;
            g::d(&mut o, ss.last_altitude);
            g::i(&mut o, ss.updated as i64);
            g::ts(&mut o, ss.update_clock);
            g::i(&mut o, ss.windlist.measurements.len() as i64);
            let mut hm: u64 = 0;
            for m in ss.windlist.measurements.iter() {
                hm = g::mix(hm, m.vector.x);
                hm = g::mix(hm, m.vector.y);
                hm = g::mix(hm, m.quality as f64);
                hm = g::mix(hm, m.time.to_duration());
                hm = g::mix(hm, m.altitude);
            }
            g::i(&mut o, (hm >> 1) as i64);
        }
        writeln!(out, "{}", o).unwrap();
    }
}
