// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k12_airdata: Spiegel von vergleich/drv_k12_airdata.cpp.
#[path = "k1_gemein/mod.rs"]
mod g;

use computer::state::{DerivedInfo, MoreData, WaveInfo};
use engine_glide::navigation::trace_history::TraceVariableHistory;
use engine_glide::thermal_band::thermal_band::ThermalBand;
use computer::thermal_base::TerrainHeights;
use geo_core::{GeoPoint, SpeedVector};
use terrain_core::types::TerrainHeight;
use math_core::Angle;
use computer::glide_computer_air_data::{AirTerrain, GlideComputerAirData};
use computer::settings::ComputerSettings;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_trace_wp::waypoint::{Waypoint, WaypointType, Waypoints};
use geo_core::flat::FlatGeoPoint;
use geo_core::GeoVector;
use basis_core::BrokenDateTime;
use computer::state::OneClimbInfo;
use std::io::{self, BufRead, Write};

fn hist(o: &mut String, mut h: TraceVariableHistory) {
    let mut hh: u64 = 0;
    let mut cnt: i64 = 0;
    while !h.is_empty() {
        hh = g::mix(hh, h.shift());
        cnt += 1;
    }
    g::i(o, cnt);
    g::i(o, (hh >> 1) as i64);
}

fn band(o: &mut String, b: &ThermalBand) {
    g::d(o, b.h_min);
    g::d(o, b.dh);
    g::i(o, b.slices.len() as i64);
    let mut hh: u64 = 0;
    for s in b.slices.iter() {
        hh = g::mix(hh, s.w_t);
        hh = g::mix(hh, s.w_n);
        hh = g::mix(hh, s.n);
        hh = g::mix(hh, s.time);
        hh = g::mix(hh, s.dt);
        if std::env::var("DBGB").is_ok() { g::d(o, s.w_t); g::d(o, s.w_n); g::d(o, s.n); g::d(o, s.time); g::d(o, s.dt); }
    }
    g::i(o, (hh >> 1) as i64);
}

fn winfo(o: &mut String, w: &WaveInfo) {
    g::loc(o, &w.location);
    g::loc(o, &w.a);
    g::loc(o, &w.b);
    g::ang(o, w.normal);
    g::ts(o, w.time);
}

/// Testkarte (Spiegel der Hoehenfunktion in drv_k1_flug.cpp): Zellen 1/400 rad, Hoehe aus Hash(seed, Zelle).
struct TestMap {
    seed: u64,
}

fn smix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

impl AirTerrain for TestMap {
    fn get_terrain_height(&self, p: &GeoPoint) -> TerrainHeight {
        self.th(p)
    }
}

impl TestMap {
    fn th(&self, p: &GeoPoint) -> TerrainHeight {
        let ix = (p.longitude.native_value() * 400.0).floor() as i64;
        let iy = (p.latitude.native_value() * 400.0).floor() as i64;
        let h = smix(self.seed ^ (ix as u64).wrapping_mul(0x9E3779B1) ^ ((iy as u64) << 32) ^ (iy as u64).wrapping_mul(0x85EBCA6B));
        let r = h % 100;
        if r < 10 {
            TerrainHeight::INVALID
        } else if r < 15 {
            TerrainHeight::new(-30001)
        } else {
            TerrainHeight::new(((h >> 20) % 3500) as i16)
        }
    }
}

impl TerrainHeights for TestMap {
    fn height_or_0(&self, p: &GeoPoint) -> f64 {
        self.th(p).get_value_or_0() as f64
    }
}

fn sv(o: &mut String, v: &SpeedVector) {
    g::ang(o, v.bearing);
    g::d(o, v.norm);
}

fn climb(o: &mut String, c: &OneClimbInfo) {
    g::ts(o, c.start_time);
    g::ts(o, c.end_time);
    g::d(o, c.duration);
    g::d(o, c.gain);
    g::d(o, c.start_altitude);
    g::d(o, c.lift_rate);
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let _typ = it.next();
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
        let pk: u32 = it.next().unwrap().parse().unwrap();
        let bugs = g::h2d(it.next().unwrap());
        let ballast = g::h2d(it.next().unwrap());
        let circ: u32 = it.next().unwrap().parse().unwrap();
        let zig: u32 = it.next().unwrap().parse().unwrap();
        let ext: u32 = it.next().unwrap().parse().unwrap();
        let wave_en: u32 = it.next().unwrap().parse().unwrap();
        let cthr = g::h2d(it.next().unwrap());
        let rthr = g::h2d(it.next().unwrap());
        let utc_min: i32 = it.next().unwrap().parse().unwrap();
        let aeff: u32 = it.next().unwrap().parse().unwrap();
        let has_terrain: u32 = it.next().unwrap().parse().unwrap();
        let seed: u64 = it.next().unwrap().parse().unwrap();
        let n: u32 = it.next().unwrap().parse().unwrap();
        let map = TestMap { seed };
        let terr: Option<&dyn AirTerrain> = if has_terrain != 0 { Some(&map) } else { None };
        let mut settings = ComputerSettings::zeroed();
        settings.polar.glide_polar_task = if pk != 0 { GlidePolar::new(1.0, bugs, ballast) } else { GlidePolar::invalid() };
        settings.wind.circling_wind = circ != 0;
        settings.wind.zig_zag_wind = zig != 0;
        settings.wind.external_wind = ext != 0;
        settings.wind.manual_wind_available.clear();
        settings.wave.enabled = wave_en != 0;
        settings.circling.set_defaults();
        settings.circling.cruise_to_circling_mode_switch_threshold = cthr;
        settings.circling.circling_to_cruise_mode_switch_threshold = rthr;
        settings.utc_offset = basis_core::time::rough_time::RoughTimeDelta::from_minutes(utc_min);
        settings.average_eff_time = aeff as u8;
        let mut ad = GlideComputerAirData::new();
        let mut basic = MoreData::zeroed();
        basic.reset();
        let mut calc = DerivedInfo::zeroed();
        calc.reset();
        calc.flight.reset();
        ad.reset_flight(&mut calc, true);

        let mut o = String::new();
        for _ in 0..n {
            let st = g::read_step(&mut it);
            let mut x = [0.0f64; 6];
            for v in x.iter_mut() {
                *v = g::h2d(it.next().unwrap());
            }
            let _xf: u32 = it.next().unwrap().parse().unwrap();
            let mut dt = [0u32; 6];
            for v in dt.iter_mut() {
                *v = it.next().unwrap().parse().unwrap();
            }
            g::apply(&mut basic, &st);
            basic.gps_vario = st.e[0];
            basic.energy_height = st.e[1];
            basic.te_altitude = st.e[2];
            basic.engine_noise_level = st.e[7] as u32;
            basic.external_wind = SpeedVector::new(Angle::degrees(st.e[3]), st.e[4]);
            settings.wind.manual_wind = SpeedVector::new(Angle::degrees(st.e[5]), st.e[6]);
            basic.acceleration.g_load = x[0];
            basic.acceleration.available = st.f2 & 1 != 0;
            basic.acceleration.real = (st.f2 >> 1) & 1 != 0;
            let ck = basic.clock;
            if (st.f2 >> 2) & 1 != 0 { basic.external_wind_available.update(ck); } else { basic.external_wind_available.clear(); }
            if (st.f2 >> 3) & 1 != 0 { settings.wind.manual_wind_available.update(ck); } else { settings.wind.manual_wind_available.clear(); }
            basic.gps.replay = (st.f2 >> 4) & 1 != 0;
            basic.switch_state.flight_mode = x[5] as u32 as u8;
            settings.circling.external_trigger_cruise_enabled = (st.f2 >> 10) & 1 != 0;
            if (st.f2 >> 11) & 1 != 0 { settings.pressure_available.update(ck); } else { settings.pressure_available.clear(); }
            if (st.f2 >> 12) & 1 != 0 { basic.engine_noise_level_available.update(ck); } else { basic.engine_noise_level_available.clear(); }
            basic.date_time_utc = BrokenDateTime::new(dt[0], dt[1], dt[2], dt[3], dt[4], dt[5]);
            calc.task_stats.current_leg.vector_remaining = if (st.f2 >> 8) & 1 != 0 { GeoVector::new(x[2], Angle::degrees(x[1])) } else { GeoVector::invalid() };
            calc.task_stats.current_leg.next_leg_vector = if (st.f2 >> 9) & 1 != 0 { GeoVector::new(x[4], Angle::degrees(x[3])) } else { GeoVector::invalid() };

            if (st.f2 >> 5) & 1 != 0 { ad.reset_flight(&mut calc, true); }
            if (st.f2 >> 6) & 1 != 0 { ad.reset_flight(&mut calc, false); }
            if (st.f2 >> 7) & 1 != 0 { ad.reset_stats(); }

            let last_flying = calc.flight.flying;
            ad.process_basic(terr, &basic, &mut calc, &settings);
            ad.flight_times(&basic, &mut calc, &settings);
            if calc.flight.flying && !last_flying {
                ad.reset_flight(&mut calc, false);
            }
            ad.process_vertical(terr, &wps, &basic, &mut calc, &settings);

            let fc = &ad.flying_computer;
            let cc = &ad.circling_computer;
            let tl = &ad.thermallocator;
            let tb = &ad.thermal_band_computer;
            let ld = &ad.lift_database_computer;
            let wc = &ad.wave_computer;
            let wr = &calc.wave;
            let wen = settings.wave.enabled;
            let o0 = std::mem::take(&mut o);
            o.push(';');
            let f = &calc.flight;
            g::i(&mut o, f.flying as i64);
            g::i(&mut o, f.on_ground as i64);
            g::i(&mut o, f.powered as i64);
            g::d(&mut o, f.flight_time);
            g::ts(&mut o, f.takeoff_time);
            g::loc(&mut o, &f.takeoff_location);
            g::d(&mut o, f.takeoff_altitude);
            g::ts(&mut o, f.release_time);
            g::ts(&mut o, f.power_on_time);
            g::ts(&mut o, f.power_off_time);
            g::loc(&mut o, &f.release_location);
            g::loc(&mut o, &f.power_on_location);
            g::loc(&mut o, &f.power_off_location);
            g::loc(&mut o, &f.far_location);
            g::d(&mut o, f.far_distance);
            g::ts(&mut o, f.landing_time);
            g::loc(&mut o, &f.landing_location);
            // FlyingComputer
            g::d(&mut o, fc.stationary_clock.value);
            g::d(&mut o, fc.moving_clock.value);
            g::d(&mut o, fc.climbing_clock.value);
            g::ts(&mut o, fc.moving_since);
            g::loc(&mut o, &fc.moving_at);
            g::d(&mut o, fc.moving_altitude);
            g::ts(&mut o, fc.stationary_since);
            g::loc(&mut o, &fc.stationary_at);
            g::ts(&mut o, fc.powered_since);
            g::loc(&mut o, &fc.powered_at);
            g::ts(&mut o, fc.unpowered_since);
            g::loc(&mut o, &fc.unpowered_at);
            g::d(&mut o, fc.climbing_altitude);
            g::ts(&mut o, fc.sinking_since);
            g::loc(&mut o, &fc.sinking_location);
            g::d(&mut o, fc.sinking_altitude);
            g::d(&mut o, fc.last_ground_altitude);
            // CirclingInfo
            let c = &calc.circling_info;
            g::ang(&mut o, c.turn_rate);
            g::ang(&mut o, c.turn_rate_heading);
            g::ang(&mut o, c.turn_rate_smoothed);
            g::ang(&mut o, c.turn_rate_heading_smoothed);
            g::loc(&mut o, &c.climb_start_location);
            g::d(&mut o, c.climb_start_altitude);
            g::d(&mut o, c.climb_start_altitude_te);
            g::ts(&mut o, c.climb_start_time);
            g::loc(&mut o, &c.cruise_start_location);
            g::d(&mut o, c.cruise_start_altitude);
            g::d(&mut o, c.cruise_start_altitude_te);
            g::ts(&mut o, c.cruise_start_time);
            g::i(&mut o, c.turn_mode as i64);
            g::i(&mut o, c.turning as i64);
            g::i(&mut o, c.circling as i64);
            g::d(&mut o, c.circling_percentage);
            g::d(&mut o, c.circling_climb_percentage);
            g::d(&mut o, c.noncircling_climb_percentage);
            g::d(&mut o, c.time_cruise);
            g::d(&mut o, c.time_circling);
            g::d(&mut o, c.time_climb_circling);
            g::d(&mut o, c.time_climb_noncircling);
            g::d(&mut o, c.max_height_gain);
            g::d(&mut o, c.total_height_gain);
            // CirclingComputer
            g::ang(&mut o, cc.last_track);
            g::ang(&mut o, cc.last_heading);
            g::ts(&mut o, cc.turn_start_time);
            g::loc(&mut o, &cc.turn_start_location);
            g::d(&mut o, cc.turn_start_energy_height);
            g::d(&mut o, cc.turn_start_altitude);
            g::d(&mut o, cc.min_altitude);
            // ThermalLocator
            g::loc(&mut o, &calc.thermal_locator.estimate_location);
            g::i(&mut o, calc.thermal_locator.estimate_valid as i64);
            g::i(&mut o, tl.n_index as i64);
            g::i(&mut o, tl.n_points as i64);
            let mut hp: u64 = 0;
            for p in tl.points.iter() {
                hp = g::mix(hp, p.location.longitude.native_value());
                hp = g::mix(hp, p.location.latitude.native_value());
                hp = g::mix(hp, p.loc_drift.x);
                hp = g::mix(hp, p.loc_drift.y);
                hp = g::mix(hp, p.t_0.to_duration());
                hp = g::mix(hp, p.w);
                hp = g::mix(hp, p.lift_weight);
                hp = g::mix(hp, p.recency_weight);
            }
            g::i(&mut o, (hp >> 1) as i64);
            // ThermalBand
            band(&mut o, &calc.thermal_encounter_band.band);
            g::ts(&mut o, calc.thermal_encounter_band.time_start);
            band(&mut o, &calc.thermal_encounter_collection.band);
            g::i(&mut o, tb.in_encounter as i64);
            g::val(&mut o, &tb.last_vario_available);
            // LiftDatabase
            let mut hl: u64 = 0;
            for r in 0..36 {
                hl = g::mix(hl, calc.vario.lift_database.0[r]);
            }
            g::i(&mut o, (hl >> 1) as i64);
            g::i(&mut o, ld.last_circling as i64);
            g::ang(&mut o, ld.last_heading);
            hist(&mut o, calc.trace_history.circling_average);
            // Wave
            g::i(&mut o, wc.last_enabled as i64);
            g::i(&mut o, wen as i64);
            g::val(&mut o, &wc.last_location_available);
            g::val(&mut o, &wc.last_netto_vario_available);
            g::d(&mut o, wc.sinking_clock.value);
            let ls = &wc.ls;
            g::i(&mut o, ls.sum_n as i64);
            g::d(&mut o, ls.sum_xw);
            g::d(&mut o, ls.sum_yw);
            g::d(&mut o, ls.sum_weights);
            g::d(&mut o, ls.sum_xxw);
            g::d(&mut o, ls.sum_xyw);
            g::d(&mut o, ls.m);
            g::d(&mut o, ls.b);
            g::d(&mut o, ls.sum_error);
            g::d(&mut o, ls.max_error);
            g::d(&mut o, ls.y_ave);
            g::d(&mut o, ls.x_mean);
            g::d(&mut o, ls.y_mean);
            g::d(&mut o, ls.x_s);
            g::d(&mut o, ls.y_s);
            g::d(&mut o, ls.xy_c);
            g::d(&mut o, ls.x_var);
            g::d(&mut o, ls.y_var);
            g::d(&mut o, ls.xy_var);
            if ls.sum_n > 0 {
                g::d(&mut o, ls.get_min_x());
                g::d(&mut o, ls.get_max_x());
            }
            g::i(&mut o, wc.waves.len() as i64);
            for w in wc.waves.iter() {
                winfo(&mut o, w);
            }
            g::i(&mut o, wr.waves.len() as i64);
            for w in wr.waves.iter() {
                winfo(&mut o, w);
            }
            // --- k12: GlideComputerAirData-Zustand
            g::d(&mut o, calc.vario.sink_rate);
            g::d(&mut o, calc.vario.average);
            g::d(&mut o, calc.vario.netto_average);
            g::d(&mut o, calc.vario.gr);
            g::d(&mut o, calc.vario.cruise_gr);
            g::d(&mut o, calc.vario.average_gr);
            g::d(&mut o, calc.vario.ld_vario);
            climb(&mut o, &calc.climb.current_thermal);
            climb(&mut o, &calc.climb.last_thermal);
            g::d(&mut o, calc.climb.last_thermal_average_smooth);
            g::i(&mut o, calc.terrain.terrain_valid as i64);
            g::d(&mut o, calc.terrain.terrain_altitude);
            g::i(&mut o, calc.terrain.altitude_agl_valid as i64);
            g::d(&mut o, calc.terrain.altitude_agl);
            g::d(&mut o, calc.pressure.get_pascal());
            g::val(&mut o, &calc.pressure_available);
            {
                let mut hh: u64 = 0;
                for r in 0..computer::state::ClimbHistory::SIZE {
                    hh = g::mix(hh, calc.climb_history.vario[r]);
                    hh = g::mix(hh, calc.climb_history.count[r] as f64);
                }
                g::i(&mut o, (hh >> 1) as i64);
            }
            sv(&mut o, &calc.estimated_wind);
            g::val(&mut o, &calc.estimated_wind_available);
            sv(&mut o, &calc.wind);
            g::val(&mut o, &calc.wind_available);
            g::i(&mut o, calc.wind_source as i64);
            g::d(&mut o, calc.head_wind);
            g::val(&mut o, &calc.head_wind_available);
            g::ang(&mut o, calc.sun_azimuth);
            g::val(&mut o, &calc.sun_data_available);
            g::d(&mut o, calc.next_leg_eq_thermal);
            g::i(&mut o, calc.trace_history.circling_available.to_integer() as i64);
            g::i(&mut o, calc.thermal_locator.sources.len() as i64);
            for src in calc.thermal_locator.sources.iter() {
                g::d(&mut o, src.lift_rate);
                g::loc(&mut o, &src.location);
                g::d(&mut o, src.ground_height);
                g::ts(&mut o, src.time);
            }
            g::i(&mut o, ad.auto_qnh.countdown_autoqnh as i64);
            g::ts(&mut o, ad.delta_time.last_time());
            let gr = &ad.gr_computer;
            g::i(&mut o, gr.gr_calculator_initialised as i64);
            g::loc(&mut o, &gr.last_location);
            g::d(&mut o, gr.last_altitude);
            g::val(&mut o, &gr.last_location_available);
            {
                let gc = &gr.gr_calculator;
                g::i(&mut o, gc.totaldistance as i64);
                g::i(&mut o, gc.start as i64);
                g::i(&mut o, gc.size as i64);
                g::i(&mut o, gc.valid as i64);
            }
            if std::env::var("K1FULL").is_err() {
                let mut hv: u64 = 1469598103934665603;
                for ch in o.bytes() {
                    hv = (hv ^ ch as u64).wrapping_mul(1099511628211);
                }
                o = format!(";{:016x}", hv);
            }
            o = o0 + &o;
        }
        writeln!(out, "{}", o).unwrap();
    }
}
