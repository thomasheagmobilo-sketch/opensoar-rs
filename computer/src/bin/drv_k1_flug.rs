// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k1_flug: Spiegel von vergleich/drv_k1_flug.cpp.
#[path = "k1_gemein/mod.rs"]
mod g;

use computer::circling_computer::CirclingComputer;
use computer::flying_computer::FlyingComputer;
use computer::lift_database_computer::LiftDatabaseComputer;
use computer::settings::CirclingSettings;
use computer::state::{DerivedInfo, MoreData, WaveInfo, WaveResult};
use computer::thermal_band_computer::ThermalBandComputer;
use computer::thermal_locator::ThermalLocator;
use computer::wave_computer::WaveComputer;
use engine_glide::navigation::trace_history::TraceVariableHistory;
use engine_glide::thermal_band::thermal_band::ThermalBand;
use basis_core::TimeStamp;
use computer::state::FlyingState;
use computer::thermal_base::{estimate_thermal_base, TerrainHeights};
use engine_glide::navigation::aircraft::AircraftState;
use geo_core::{GeoPoint, SpeedVector};
use terrain_core::types::TerrainHeight;
use math_core::Angle;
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

impl TerrainHeights for TestMap {
    fn height_or_0(&self, p: &GeoPoint) -> f64 {
        let ix = (p.longitude.native_value() * 400.0).floor() as i64;
        let iy = (p.latitude.native_value() * 400.0).floor() as i64;
        let h = smix(self.seed ^ (ix as u64).wrapping_mul(0x9E3779B1) ^ ((iy as u64) << 32) ^ (iy as u64).wrapping_mul(0x85EBCA6B));
        let r = h % 100;
        let th = if r < 10 {
            TerrainHeight::INVALID
        } else if r < 15 {
            TerrainHeight::new(-30001)
        } else {
            TerrainHeight::new(((h >> 20) % 3500) as i16)
        };
        th.get_value_or_0() as f64
    }
}

/// Fall-Typ "tbase": Spiegel von tbase_case in drv_k1_flug.cpp.
fn tbase_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let n: u32 = it.next().unwrap().parse().unwrap();
    for _ in 0..n {
        let seed: u64 = it.next().unwrap().parse().unwrap();
        let has: u32 = it.next().unwrap().parse().unwrap();
        let la = g::h2d(it.next().unwrap());
        let lo = g::h2d(it.next().unwrap());
        let al = g::h2d(it.next().unwrap());
        let av = g::h2d(it.next().unwrap());
        let wb = g::h2d(it.next().unwrap());
        let wn = g::h2d(it.next().unwrap());
        let map = TestMap { seed };
        let terr: Option<&dyn TerrainHeights> = if has != 0 { Some(&map) } else { None };
        let (gl, ga) = estimate_thermal_base(terr, g::geo(la, lo), al, av, SpeedVector::new(Angle::degrees(wb), wn));
        o.push(';');
        g::loc(o, &gl);
        g::d(o, ga);
    }
}

/// Fall-Typ "fstate": Spiegel von fstate_case in drv_k1_flug.cpp.
fn fstate_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    let takeoff_speed = g::h2d(it.next().unwrap());
    let n: u32 = it.next().unwrap().parse().unwrap();
    let mut fc = FlyingComputer::zeroed();
    fc.reset();
    let mut fl = FlyingState::zeroed();
    fl.reset();
    for _ in 0..n {
        let op = it.next().unwrap();
        match op {
            "S" => {
                let a = g::h2d(it.next().unwrap());
                let b = g::h2d(it.next().unwrap());
                let c = g::h2d(it.next().unwrap());
                let d = g::h2d(it.next().unwrap());
                let e = g::h2d(it.next().unwrap());
                let f = g::h2d(it.next().unwrap());
                let mut st = AircraftState::blank();
                st.time = TimeStamp::new(a);
                st.location = g::geo(b, c);
                st.altitude = d;
                st.ground_speed = e;
                fc.compute_state(takeoff_speed, &st, f, &mut fl);
            }
            "F" => {
                let a = g::h2d(it.next().unwrap());
                fc.finish(&mut fl, TimeStamp::new(a));
            }
            _ => {
                fc.reset();
                fl.reset();
            }
        }
        o.push(';');
        g::i(o, fl.flying as i64);
        g::i(o, fl.on_ground as i64);
        g::i(o, fl.powered as i64);
        g::d(o, fl.flight_time);
        g::ts(o, fl.takeoff_time);
        g::loc(o, &fl.takeoff_location);
        g::d(o, fl.takeoff_altitude);
        g::ts(o, fl.landing_time);
        g::loc(o, &fl.landing_location);
        g::d(o, fc.stationary_clock.value);
        g::d(o, fc.moving_clock.value);
        g::d(o, fc.climbing_clock.value);
        g::ts(o, fc.moving_since);
        g::loc(o, &fc.moving_at);
        g::d(o, fc.moving_altitude);
        g::ts(o, fc.stationary_since);
        g::loc(o, &fc.stationary_at);
        g::d(o, fc.last_ground_altitude);
    }
}


/// Fall-Typ "api": Spiegel von api_case in drv_k1_flug.cpp (Settings-/State-Zugriffe, Thermik-Aktualitaet).
fn api_case(it: &mut std::str::SplitWhitespace, o: &mut String) {
    use computer::settings::{ComputerSettings, TriState};
    use computer::state::{ClimbHistory, FlyingState as FS, OneClimbInfo, TeamCode, ThermalLocatorInfo, ThermalSource};
    use computer::thermal_recency::{thermal_fn, thermal_recency_fn};
    let kind = it.next().unwrap();
    macro_rules! rd { () => { g::h2d(it.next().unwrap()) }; }
    macro_rules! ui { () => { it.next().unwrap().parse::<u32>().unwrap() }; }
    let ts = |x: f64| TimeStamp::new(x);
    let b = |v: bool| v as i64;
    match kind {
        "set" => {
            let mode = ui!();
            let tri = ui!();
            let mut cs = ComputerSettings::zeroed();
            cs.set_defaults();
            g::i(o, b(cs.wind.circling_wind)); g::i(o, b(cs.wind.zig_zag_wind)); g::i(o, b(cs.wind.external_wind)); g::i(o, b(cs.wind.manual_wind_available.is_valid()));
            g::d(o, cs.polar.degradation_factor); g::d(o, cs.polar.bugs); g::i(o, b(cs.polar.glide_polar_task.is_valid()));
            g::i(o, b(cs.polar.ballast_timer_active)); g::i(o, b(cs.polar.auto_bugs));
            g::i(o, cs.features.final_glide_terrain as i64); g::i(o, b(cs.features.block_stf_enabled)); g::i(o, b(cs.features.nav_baro_altitude_enabled));
            g::i(o, b(cs.circling.external_trigger_cruise_enabled)); g::d(o, cs.circling.cruise_to_circling_mode_switch_threshold); g::d(o, cs.circling.circling_to_cruise_mode_switch_threshold);
            g::i(o, b(cs.wave.enabled)); g::i(o, cs.average_eff_time as i64);
            g::d(o, cs.forecast_temperature.value); g::d(o, cs.pressure.get_pascal()); g::i(o, b(cs.pressure_available.is_valid()));
            g::i(o, cs.stf_switch.stf_mode as i64); g::d(o, cs.stf_switch.switch_threshold);
            cs.wind.set_legacy_auto_wind_mode(mode);
            g::i(o, cs.wind.get_legacy_auto_wind_mode() as i64); g::i(o, b(cs.wind.is_auto_wind_enabled())); g::i(o, b(cs.wind.circling_wind_enabled())); g::i(o, b(cs.wind.zig_zag_wind_enabled()));
            let t = match tri { 0 => TriState::False, 1 => TriState::True, _ => TriState::Unknown };
            cs.stf_switch.set(t);
            g::i(o, cs.stf_switch.stf_mode as i64); g::d(o, cs.stf_switch.switch_threshold); g::i(o, b(cs.stf_switch.is_valid()));
        }
        "climb" => {
            let mut oc = OneClimbInfo::zeroed();
            oc.start_time = ts(rd!()); oc.end_time = ts(rd!()); oc.gain = rd!();
            oc.calculate_all();
            g::i(o, b(oc.is_defined())); g::d(o, oc.duration); g::d(o, oc.lift_rate);
            let mut ch = ClimbHistory::zeroed();
            ch.clear();
            let n = ui!();
            for _ in 0..n {
                let sp = ui!(); let v = rd!(); let cnt = ui!();
                for _ in 0..cnt { ch.add(sp, v); }
            }
            for sp in 0..105u32 {
                let c = ch.check(sp);
                g::i(o, b(c));
                if c { g::d(o, ch.get(sp)); }
            }
        }
        "tsrc" => {
            let n = ui!();
            let mut tli = ThermalLocatorInfo::zeroed();
            tli.clear();
            for _ in 0..n {
                let (la, lo, gh, lr, t) = (rd!(), rd!(), rd!(), rd!(), rd!());
                let src: &mut ThermalSource = tli.allocate_source();
                src.location = g::geo(la, lo); src.ground_height = gh; src.lift_rate = lr; src.time = ts(t);
            }
            let (alt, wb, wn) = (rd!(), rd!(), rd!());
            let w = SpeedVector::new(Angle::degrees(wb), wn);
            g::i(o, tli.sources.len() as i64);
            for sc in &tli.sources {
                g::loc(o, &sc.location); g::d(o, sc.ground_height); g::d(o, sc.lift_rate); g::ts(o, sc.time);
                g::loc(o, &sc.calculate_adjusted_location(alt, &w));
            }
        }
        "der" => {
            let mut di = DerivedInfo::zeroed();
            let tbv = ui!();
            di.terrain.terrain_base_valid = tbv != 0; di.terrain.terrain_altitude = rd!(); di.terrain.terrain_base = rd!();
            di.common_stats.height_max_working = rd!();
            let (h, safety) = (rd!(), rd!());
            let wav = ui!(); let (wb, wn, clock) = (rd!(), rd!(), rd!());
            if wav != 0 { di.wind_available.update(ts(clock)); }
            di.wind = SpeedVector::new(Angle::degrees(wb), wn);
            let mav = ui!(); let (mc_old, mc_new) = (rd!(), rd!());
            if mav != 0 { di.auto_mac_cready_available.update(ts(clock)); }
            di.auto_mac_cready = mc_old;
            g::d(o, di.terrain.get_terrain_base_fallback());
            let wz = di.get_wind_or_zero(); g::ang(o, wz.bearing); g::d(o, wz.norm);
            g::d(o, di.calculate_working_fraction(h, safety));
            di.provide_auto_mac_cready(ts(clock + 1.0), mc_new);
            g::val(o, &di.auto_mac_cready_available); g::d(o, di.auto_mac_cready);
            let (t0, t1) = (rd!(), rd!());
            di.estimated_wind_available.update(ts(t0)); di.head_wind_available.update(ts(t0)); di.auto_mac_cready_available.update(ts(t0)); di.sun_data_available.update(ts(t0));
            di.expire(ts(t1));
            g::val(o, &di.estimated_wind_available); g::val(o, &di.head_wind_available); g::val(o, &di.auto_mac_cready_available); g::val(o, &di.sun_data_available); g::val(o, &di.wind_available);
        }
        "fl" => {
            let (td, rdf, fly, pw, tcode) = (ui!(), ui!(), ui!(), ui!(), ui!());
            let mut fs = FS::zeroed();
            fs.takeoff_time = if td != 0 { ts(rd!()) } else { TimeStamp::undefined() };
            fs.release_time = if rdf != 0 { ts(rd!()) } else { TimeStamp::undefined() };
            fs.flying = fly != 0; fs.powered = pw != 0;
            g::i(o, b(fs.has_taken_off())); g::i(o, b(fs.is_towing())); g::i(o, b(fs.is_gliding()));
            let mut tc = TeamCode::zeroed();
            g::i(o, b(tc.is_defined()));
            if tcode != 0 { tc.code[0] = tcode as u8; }
            g::i(o, b(tc.is_defined())); tc.clear(); g::i(o, b(tc.is_defined()));
        }
        "trec" => {
            let n = ui!();
            for _ in 0..n {
                let x = ui!();
                g::d(o, thermal_recency_fn(x)); g::d(o, thermal_fn(x as i32));
            }
        }
        _ => {}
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
        if typ == Some("api") {
            let mut o = String::new();
            api_case(&mut it, &mut o);
            writeln!(out, "{}", o).unwrap();
            continue;
        }
        if typ == Some("tbase") || typ == Some("fstate") {
            let mut o = String::new();
            if typ == Some("tbase") {
                tbase_case(&mut it, &mut o);
            } else {
                fstate_case(&mut it, &mut o);
            }
            writeln!(out, "{}", o).unwrap();
            continue;
        }
        let tos = g::h2d(it.next().unwrap());
        let wave_en: u32 = it.next().unwrap().parse().unwrap();
        let cthr = g::h2d(it.next().unwrap());
        let rthr = g::h2d(it.next().unwrap());
        let n: u32 = it.next().unwrap().parse().unwrap();
        let takeoff_speed = tos;
        let mut cs = CirclingSettings { external_trigger_cruise_enabled: false, cruise_to_circling_mode_switch_threshold: 0.0, circling_to_cruise_mode_switch_threshold: 0.0 };
        cs.set_defaults();
        cs.cruise_to_circling_mode_switch_threshold = cthr;
        cs.circling_to_cruise_mode_switch_threshold = rthr;
        let mut wen = wave_en != 0;
        let mut fc = FlyingComputer::zeroed();
        fc.reset();
        let mut cc = CirclingComputer::zeroed();
        cc.reset();
        let mut tl = ThermalLocator::zeroed();
        tl.reset();
        let mut tb = ThermalBandComputer::zeroed();
        tb.reset();
        let mut ld = LiftDatabaseComputer::zeroed();
        let mut wc = WaveComputer::zeroed();
        wc.reset();
        let mut wr = WaveResult { waves: Vec::new() };
        let mut basic = MoreData::zeroed();
        basic.reset();
        let mut calc = DerivedInfo::zeroed();
        calc.reset();
        calc.flight.reset();
        ld.reset(&mut calc.vario.lift_database, &mut calc.trace_history.circling_average);

        let mut o = String::new();
        for _ in 0..n {
            let st = g::read_step(&mut it);
            g::apply(&mut basic, &st);
            calc.terrain.altitude_agl = st.e[0];
            calc.terrain.altitude_agl_valid = st.f2 & 1 != 0;
            basic.gps_vario = st.e[1];
            basic.energy_height = st.e[2];
            basic.engine_noise_level = st.e[3] as u32;
            if (st.f2 >> 1) & 1 != 0 {
                let ck = basic.clock;
                basic.engine_noise_level_available.update(ck);
            } else {
                basic.engine_noise_level_available.clear();
            }
            basic.gps.replay = (st.f2 >> 2) & 1 != 0;
            basic.switch_state.flight_mode = st.e[4] as u32 as u8;
            cs.external_trigger_cruise_enabled = (st.f2 >> 3) & 1 != 0;
            if (st.f2 >> 4) & 1 != 0 {
                fc.reset();
                calc.flight.reset();
                cc.reset();
                tl.reset();
                tb.reset();
                wc.reset();
                ld.reset(&mut calc.vario.lift_database, &mut calc.trace_history.circling_average);
            }
            if (st.f2 >> 5) & 1 != 0 {
                wen = !wen;
            }

            let mut flight = calc.flight;
            fc.compute(takeoff_speed, &basic, &calc, &mut flight);
            calc.flight = flight;
            let fl = calc.flight;
            cc.turn_rate(&mut calc.circling_info, &basic, &fl);
            cc.turning(&mut calc.circling_info, &basic, &fl, &cs);
            cc.percent_circling(&basic, &fl, &mut calc.circling_info);
            cc.max_height_gain(&basic, &fl, &mut calc.circling_info);
            let circ = calc.circling_info.circling;
            tl.process(circ, basic.time, &basic.location, basic.netto_vario, SpeedVector::new(Angle::degrees(st.e[5]), st.e[6]), &mut calc.thermal_locator);
            {
                let dc = &calc;
                let mut eb = dc.thermal_encounter_band.clone();
                let mut ec = dc.thermal_encounter_collection.clone();
                tb.compute(&basic, dc, &mut eb, &mut ec);
                calc.thermal_encounter_band = eb;
                calc.thermal_encounter_collection = ec;
            }
            let ci = calc.circling_info;
            ld.compute(&mut calc.vario.lift_database, &mut calc.trace_history.circling_average, &basic, &ci);
            wc.compute(&basic, &calc.flight, &mut wr, wen);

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
