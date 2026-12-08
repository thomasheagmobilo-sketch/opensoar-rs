// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k13_glide: Spiegel von vergleich/drv_k13_glide.cpp (GlideComputer als Ganzes, echte RasterMap).
#[path = "k1_gemein/mod.rs"]
mod g;

use computer::state::{MoreData, WaveInfo};
use engine_glide::navigation::trace_history::TraceVariableHistory;
use engine_glide::thermal_band::thermal_band::ThermalBand;
use computer::glide_computer::GlideComputer;
use computer::route_planner_glue::RasterMapTerrain;
use computer::protected_task_manager::ProtectedTaskManager;
use engine_route::terrain::synthetic_height;
use engine_task::task_manager::TaskManager;
use engine_task::ordered::{OrderedTask, OrderedTaskSettings, TaskFactoryType};
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::route_config::{ReachMode, RouteMode};
use engine_task::task_behaviour::AutoMCMode;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use engine_airspace::airspaces::Airspaces;
use terrain_core::map::RasterMap;
use terrain_core::tile::HeightMatrixIn;
use terrain_core::types::RasterLocation;
use std::rc::Rc;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use computer::settings::ComputerSettings;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_trace_wp::waypoint::{Waypoint, WaypointType, Waypoints};
use geo_core::flat::FlatGeoPoint;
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

#[allow(clippy::too_many_arguments)]
fn build_map(sx: u32, sy: u32, tsx: u32, tsy: u32, mask: u32, mode: u32, lo0: f64, lo1: f64, la0: f64, la1: f64) -> RasterMap {
    let mut map = RasterMap::new();
    let ntx = sx / tsx;
    let nty = sy / tsy;
    map.cache.set_size(RasterLocation::new(sx, sy), (tsx as u16, tsy as u16), RasterLocation::new(ntx, nty));
    map.cache.set_lat_lon_bounds(lo0, lo1, la0, la1);
    for ty in 0..nty {
        for tx in 0..ntx {
            let idx = ty * ntx + tx;
            let mut data: Vec<i32> = Vec::with_capacity((tsx * tsy) as usize);
            for y in 0..tsy {
                for x in 0..tsx {
                    data.push(synthetic_height((tx * tsx + x) as i64, (ty * tsy + y) as i64, mode) as i32);
                }
            }
            let m = HeightMatrixIn { numrows: tsy, numcols: tsx, data: &data };
            map.cache.put_overview_tile(idx, RasterLocation::new(tx * tsx, ty * tsy), RasterLocation::new((tx + 1) * tsx, (ty + 1) * tsy), &m);
            if (mask >> idx) & 1 != 0 {
                map.cache.tiles.get_linear_mut(idx as usize).set_request();
                map.cache.put_tile_data(idx, &m);
            }
        }
    }
    map.cache.finish_tile_update();
    map.update_projection();
    map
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
        let mut wps2 = Waypoints::new();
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
            wps.append_new(w.clone());
            wps2.append_new(w);
        }
        wps.optimise();
        wps2.optimise();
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
        let goto_idx: u32 = it.next().unwrap().parse().unwrap();
        let team_ref: i32 = it.next().unwrap().parse().unwrap();
        let tcb = it.next().unwrap();
        let tcd = it.next().unwrap();
        let mmode: u32 = it.next().unwrap().parse().unwrap();
        let mmask: u32 = it.next().unwrap().parse().unwrap();
        let lo0 = g::h2d(it.next().unwrap());
        let lo1 = g::h2d(it.next().unwrap());
        let la0 = g::h2d(it.next().unwrap());
        let la1 = g::h2d(it.next().unwrap());
        let rmode: u32 = it.next().unwrap().parse().unwrap();
        let reach: u32 = it.next().unwrap().parse().unwrap();
        let sft = g::h2d(it.next().unwrap());
        let sfa = g::h2d(it.next().unwrap());
        let cen: u32 = it.next().unwrap().parse().unwrap();
        let cpred: u32 = it.next().unwrap().parse().unwrap();
        let ctype: u32 = it.next().unwrap().parse().unwrap();
        let chand: u32 = it.next().unwrap().parse().unwrap();
        let tfid: u32 = it.next().unwrap().parse().unwrap();
        let n: u32 = it.next().unwrap().parse().unwrap();
        let mut clock: i64 = 1_000_000_000_000_000;
        let mut settings = ComputerSettings::zeroed();
        settings.task.set_defaults();
        settings.task.route_planner.set_defaults();
        settings.task.route_planner.mode = match rmode { 0 => RouteMode::NONE, 1 => RouteMode::TERRAIN, 2 => RouteMode::AIRSPACE, _ => RouteMode::BOTH };
        settings.task.route_planner.reach_calc_mode = match reach { 0 => ReachMode::OFF, 1 => ReachMode::STRAIGHT, _ => ReachMode::TURNING };
        settings.task.route_planner.safety_height_terrain = sft;
        settings.task.safety_height_arrival = sfa;
        settings.team_code.team_code_reference_waypoint = team_ref;
        settings.team_code.team_code.clear();
        settings.team_code.team_flarm_id = tfid;
        settings.features.block_stf_enabled = (seed & 1) != 0;
        settings.task.risk_gamma = [0.0, 0.3, 0.6, 0.95][((seed >> 1) & 3) as usize];
        // k15: Auto-MC aus Seed-Bits (Bit 8 ein/aus, Bits 9-10 Modus 0 FINALGLIDE, 1 CLIMBAVERAGE, sonst BOTH)
        // k15: Start-/Zielradius der geordneten Aufgabe aus Seed-Bits 11-14 (kleine Zonen: Ziel in kurzen Flugstuecken erreichbar)
        settings.task.sector_defaults.start_radius = [1000.0, 1000.0, 400.0, 150.0][((seed >> 11) & 3) as usize];
        settings.task.sector_defaults.finish_radius = [1000.0, 1000.0, 400.0, 150.0][((seed >> 13) & 3) as usize];
        settings.task.auto_mc = (seed >> 8) & 1 != 0;
        settings.task.auto_mc_mode = match (seed >> 9) & 3 { 0 => AutoMCMode::FINALGLIDE, 1 => AutoMCMode::CLIMBAVERAGE, _ => AutoMCMode::BOTH };
        settings.contest.enable = cen != 0;
        settings.contest.predict = cpred != 0;
        settings.contest.contest = engine_contest::Contest::from_index(ctype).unwrap();
        settings.contest.handicap = chand;
        if tcb != "-" {
            settings.team_code.team_code.update(Angle::native(g::h2d(tcb)), g::h2d(tcd));
        }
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
        let airspaces = Airspaces::new();
        let adapter = Rc::new(WaypointsAdapter::new(wps));
        let tm = TaskManager::new(&settings.task, adapter.clone());
        let mut ptm = ProtectedTaskManager::new(tm, &settings.task);
        if goto_idx >= 4 && nwp >= 2 {
            // geordnete Aufgabe (MAT) wie im C++-Treiber
            let mut task = OrderedTask::new(&settings.task);
            task.set_factory(TaskFactoryType::MAT);
            let mut ots = OrderedTaskSettings::default();
            ots.set_defaults();
            ots.start_constraints.fai_finish = goto_idx == 5;
            task.set_ordered_task_settings(&ots);
            {
                let mut factory = TaskFactory::new(&mut task);
                for i in 1..=nwp {
                    let Some(p) = adapter.waypoints().lookup_id(i) else { continue };
                    let tp = adapter.to_task_ptr(&p);
                    let created = if i == 1 {
                        factory.create_start(tp)
                    } else if i == nwp {
                        factory.create_finish(tp)
                    } else {
                        factory.create_intermediate(tp)
                    };
                    if let Some(created) = created {
                        factory.append(&created, false);
                    }
                }
            }
            task.update_geometry();
            ptm.exclusive_lease().commit(&task);
        } else if goto_idx > 0 && goto_idx <= nwp {
            let p = adapter.waypoints().lookup_id(goto_idx);
            if let Some(p) = p {
                let tp = adapter.to_task_ptr(&p);
                ptm.do_goto(tp);
            }
        }
        ptm.set_glide_polar(&settings.polar.glide_polar_task);
        let mut gc = GlideComputer::new(&settings, &wps2, &airspaces, ptm, clock);
        if has_terrain != 0 {
            let map = build_map(128, 128, 32, 32, mmask, mmode, lo0, lo1, la0, la1);
            gc.set_terrain(Some(Rc::new(RasterMapTerrain::new(map))));
        }
        let mut basic = MoreData::zeroed();
        basic.reset();
        gc.bb.calculated_info.reset();
        gc.bb.calculated_info.flight.reset();
        gc.reset_flight(true);

        let mut gev = computer::events::GlideComputerEvents::new();
        gev.on_computer_settings_update(&settings);
        let mut o = String::new();
        for s in 0..n {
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
            let dtns: i64 = it.next().unwrap().parse().unwrap();
            let opx: u32 = it.next().unwrap().parse().unwrap();
            let flm: u32 = it.next().unwrap().parse().unwrap();
            let fla = g::h2d(it.next().unwrap());
            let flo = g::h2d(it.next().unwrap());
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
            basic.flarm.traffic.clear();
            if flm != 0
                && let Some(ix) = basic.flarm.traffic.allocate_traffic()
            {
                let ft = &mut basic.flarm.traffic.array[ix];
                *ft = nmea::flarm::FlarmTraffic::default();
                ft.id = if flm == 3 { tfid + 1 } else if tfid != 0 { tfid } else { 99 };
                ft.location_available = flm != 2;
                ft.location = g::geo(fla, flo);
            }
            if !((seed >> 3).wrapping_add(s as u64)).is_multiple_of(5) { basic.flarm.status.available.update(ck); } else { basic.flarm.status.available.clear(); }
            basic.flarm.status.rx = (((seed >> 5).wrapping_add(s as u64 / 3)) % 4) as u16;
            if seed.wrapping_add(s as u64).is_multiple_of(3) { basic.flarm.traffic.new_traffic.update(ck); } else { basic.flarm.traffic.new_traffic.clear(); }
            basic.date_time_utc = BrokenDateTime::new(dt[0], dt[1], dt[2], dt[3], dt[4], dt[5]);
            clock += dtns;
            gc.steady_now = clock;

            if opx & 8 != 0 { gc.reset_flight(true); }
            if opx & 16 != 0 { gc.reset_flight(false); }
            if opx & 512 != 0 { gc.initialise(); }
            gc.bb.read_blackboard(&basic);
            gc.bb.read_computer_settings(&settings);
            // k15: Zusatzaufrufe der oeffentlichen GlideComputer-Schnittstelle (Expire, ClearAirspaces, SetContestIncremental)
            if opx & 32 != 0 { gc.expire(); }
            if opx & 64 != 0 { gc.clear_airspaces(); }
            if opx & 128 != 0 { gc.set_contest_incremental(true); }
            let idle_due = gc.process_gps(opx & 4 != 0);
            if opx & 1 != 0 { gc.process_idle(false); }
            if opx & 2 != 0 { gc.process_exhaustive(); }
            gev.on_calculated_update(&basic, &gc.bb.calculated_info, &mut gc.events);
            let evs: Vec<u32> = std::mem::take(&mut gc.events).iter().map(|e| e.code()).collect();

            let ad = gc.air_data_computer();
            let calc = &gc.bb.calculated_info;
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
            // --- k13: GlideComputer-Zustand
            g::i(&mut o, idle_due as i64);
            g::i(&mut o, evs.len() as i64);
            for c in evs.iter() {
                g::i(&mut o, *c as i64);
            }
            {
                let d = &calc.date_time_local;
                g::i(&mut o, d.date.year as i64);
                g::i(&mut o, d.date.month as i64);
                g::i(&mut o, d.date.day as i64);
                g::i(&mut o, d.time.hour as i64);
                g::i(&mut o, d.time.minute as i64);
                g::i(&mut o, d.time.second as i64);
            }
            {
                let cs = &calc.common_stats;
                g::d(&mut o, cs.height_min_working);
                g::d(&mut o, cs.height_max_working);
                g::d(&mut o, cs.height_fraction_working);
                g::d(&mut o, cs.vario_scale_positive);
                g::d(&mut o, cs.vario_scale_negative);
            }
            g::i(&mut o, calc.team.teammate_available as i64);
            g::i(&mut o, calc.team.flarm_teammate_code_current as i64);
            let def = calc.team.own_teammate_code.is_defined();
            g::i(&mut o, def as i64);
            g::ang(&mut o, if def { calc.team.own_teammate_code.get_bearing() } else { Angle::zero() });
            g::d(&mut o, if def { calc.team.own_teammate_code.get_range() } else { 0.0 });
            g::i(&mut o, calc.team.flarm_teammate_code.is_defined() as i64);
            if calc.team.teammate_available {
                g::d(&mut o, calc.team.teammate_vector.distance);
                g::ang(&mut o, calc.team.teammate_vector.bearing);
                g::loc(&mut o, &calc.team.teammate_location);
            } else {
                g::d(&mut o, 0.0);
                g::ang(&mut o, Angle::zero());
                g::loc(&mut o, &GeoPoint::new(Angle::zero(), Angle::zero()));
            }
            g::i(&mut o, calc.terrain.terrain_base_valid as i64);
            g::d(&mut o, calc.terrain.terrain_base);
            g::loc(&mut o, &calc.terrain.terrain_warning_location);
            g::d(&mut o, calc.v_stf);
            g::d(&mut o, calc.auto_zoom_distance);
            g::i(&mut o, calc.planned_route.len() as i64);
            for rp in calc.planned_route.as_slice() {
                g::loc(&mut o, &rp.point);
                g::d(&mut o, rp.altitude);
            }
            for ts in [&calc.task_stats, &calc.ordered_task_stats] {
                g::i(&mut o, ts.task_valid as i64);
                g::i(&mut o, ts.has_targets as i64);
                g::i(&mut o, ts.inside_oz as i64);
                g::i(&mut o, ts.need_to_arm as i64);
                g::i(&mut o, ts.task_finished as i64);
                g::i(&mut o, ts.flight_mode_final_glide as i64);
                g::d(&mut o, ts.total.remaining.get_distance());
                g::d(&mut o, ts.current_leg.vector_remaining.distance);
                g::d(&mut o, ts.current_leg.vector_remaining.bearing.native_value());
                g::i(&mut o, ts.current_leg.solution_remaining.is_ok() as i64);
                g::d(&mut o, if ts.current_leg.solution_remaining.is_ok() { ts.current_leg.solution_remaining.altitude_difference } else { 0.0 });
            }
            hist(&mut o, calc.trace_history.brutto_vario);
            {
                let fd = &gc.bb.finish_derived_info;
                g::i(&mut o, fd.flight.flying as i64);
                g::i(&mut o, fd.ordered_task_stats.task_finished as i64);
                g::d(&mut o, fd.common_stats.height_min_working);
                g::d(&mut o, fd.circling_info.time_circling);
            }
            g::i(&mut o, gc.team_code_ref_id as i64);
            g::i(&mut o, gc.team_code_ref_found as i64);
            g::loc(&mut o, &gc.team_code_ref_location);
            g::i(&mut o, gc.idle_clock.is_defined() as i64);
            g::d(&mut o, gc.trace_history_time.last_time().to_duration());
            for r in 0..4usize {
                let cs = &calc.contest_stats;
                g::d(&mut o, cs.result[r].score);
                g::d(&mut o, cs.result[r].distance);
                g::d(&mut o, cs.result[r].time);
                g::i(&mut o, cs.solution[r].len() as i64);
            }
            g::d(&mut o, calc.auto_mac_cready);
            g::val(&mut o, &calc.auto_mac_cready_available);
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
