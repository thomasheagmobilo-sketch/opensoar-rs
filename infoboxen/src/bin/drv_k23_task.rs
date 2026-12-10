// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_task.cpp (InfoBoxes/Content/Task.cpp). Aktiver Wegpunkt und Start-Zeitgrenzen kommen
// wie im Original aus einem echten ProtectedTaskManager (do_goto bzw. set_ordered_task_settings).
#[path = "../../treiber/k23_common.rs"]
mod common;
use common::{Ctx, d, val};
use computer::protected_task_manager::ProtectedTaskManager;
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::stats::task_stats::TaskStats;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::TaskManager;
use engine_task::waypoint::Waypoint;
use engine_task::waypoint_source::WaypointSource;
use basis_core::time::rough_time::RoughTime;
use engine_glide::glide_solvers::glide_result::{GlideResult, Validity as GV};
use geo_core::GeoPoint;
use infoboxen::content::task as tk;
use infoboxen::data::InfoBoxData;
use math_core::Angle;
use std::cell::RefCell;
use std::rc::Rc;

/// Eingaben, die nicht in Ctx liegen (Wegpunkt, Uhr, Karteneinstellung, Starthöhe); je Zeile vollständig vom Generator gesetzt
#[derive(Default)]
struct Ex {
    wp_has: u64,
    lat: f64,
    lon: f64,
    name: [u64; 4],
    comment: [u64; 4],
    khz: u64,
    now: i64,
    show95: bool,
    maxh: u64,
}

thread_local! { static EX: RefCell<Ex> = RefCell::new(Ex::default()); }

struct EmptyWps;
impl WaypointSource for EmptyWps {
    fn get_nearest_landable(&self, _loc: &GeoPoint, _range: f64) -> Option<engine_task::waypoint::WaypointPtr> {
        None
    }
    fn visit_within_range(&self, _loc: &GeoPoint, _range: f64, _visitor: &mut dyn FnMut(&engine_task::waypoint::WaypointPtr)) {}
    fn get_home(&self) -> Option<engine_task::waypoint::WaypointPtr> {
        None
    }
    fn generate_takeoff_point(&self, loc: &GeoPoint, _terrain_alt: f64) -> Waypoint {
        Waypoint::new(*loc)
    }
    fn check_exists_or_append(&self, wp: engine_task::waypoint::WaypointPtr) -> engine_task::waypoint::WaypointPtr {
        wp
    }
}

fn text(p: &[u64; 4]) -> Vec<u8> {
    let mut v = Vec::new();
    for w in p {
        v.extend_from_slice(&w.to_le_bytes());
    }
    while v.last() == Some(&0) {
        v.pop();
    }
    v
}

fn glide(g: &mut GlideResult, k: &str, v: u64) -> bool {
    match k {
        "val" => g.validity = match v { 0 => GV::OK, 1 => GV::WIND_EXCESSIVE, 2 => GV::MACCREADY_INSUFFICIENT, _ => GV::NO_SOLUTION },
        "ad" => g.altitude_difference = d(v),
        "pad" => g.pure_glide_altitude_difference = d(v),
        "pmin" => g.pure_glide_min_arrival_altitude = d(v),
        "ph" => g.pure_glide_height = d(v),
        "hc" => g.height_climb = d(v),
        "te" => g.time_elapsed = d(v),
        _ => return false,
    }
    true
}

fn stats(s: &mut TaskStats, k: &str, v: u64) -> bool {
    if let Some((e, rest)) = k.split_once('.') {
        let el = match e {
            "cl" => &mut s.current_leg,
            "tot" => &mut s.total,
            _ => return false,
        };
        if let Some((g, gk)) = rest.split_once('.') {
            return match g {
                "sr" => glide(&mut el.solution_remaining, gk, v),
                "s0" => glide(&mut el.solution_mc0, gk, v),
                _ => false,
            };
        }
        match rest {
            "vrd" => el.vector_remaining.distance = d(v),
            "vrb" => el.vector_remaining.bearing = Angle::degrees(d(v)),
            "trn" => el.time_remaining_now = d(v),
            "trs" => el.time_remaining_start = d(v),
            "grad" => el.gradient = d(v),
            "remd" => el.remaining.distance = d(v),
            "effd" => el.remaining_effective.distance = d(v),
            "effs" => el.remaining_effective.speed = d(v),
            "trvd" => el.travelled.distance = d(v),
            "trvs" => el.travelled.speed = d(v),
            "pld" => el.planned.distance = d(v),
            "pls" => el.planned.speed = d(v),
            _ => return false,
        }
        return true;
    }
    match k {
        "valid" => s.task_valid = v != 0,
        "inside" => s.inside_oz = v != 0,
        "finished" => s.task_finished = v != 0,
        "targets" => s.has_targets = v != 0,
        "dmax" => s.distance_max = d(v),
        "dmin" => s.distance_min = d(v),
        "dmaxt" => s.distance_max_total = d(v),
        "ifast" => s.inst_speed_fast = d(v),
        "islow" => s.inst_speed_slow = d(v),
        "ceff" => s.cruise_efficiency = d(v),
        "emc" => s.effective_mc = d(v),
        "start" => s.start.time = basis_core::TimeStamp::new(d(v)),
        "hdur" => s.last_hour.duration = d(v),
        "hspeed" => s.last_hour.speed = d(v),
        _ => return false,
    }
    true
}

fn apply(c: &mut Ctx, k: &str, v: u64) -> bool {
    if let Some(r) = k.strip_prefix("t.") {
        return stats(&mut c.calc.task_stats, r, v);
    }
    if let Some(r) = k.strip_prefix("o.") {
        return stats(&mut c.calc.ordered_task_stats, r, v);
    }
    let cs = &mut c.calc.common_stats;
    match k {
        "track" => c.basic.track = Angle::degrees(d(v)),
        "track_av" => val(&mut c.basic.track_available, v),
        "lat" => c.basic.location.latitude = Angle::degrees(d(v)),
        "lon" => c.basic.location.longitude = Angle::degrees(d(v)),
        "loc_av" => val(&mut c.basic.location_available, v),
        "baro_av" => val(&mut c.basic.baro_altitude_available, v),
        "gps_av" => val(&mut c.basic.gps_altitude_available, v),
        "nav" => c.basic.nav_altitude = d(v),
        "gs" => c.basic.ground_speed = d(v),
        "gs_av" => val(&mut c.basic.ground_speed_available, v),
        "time" => c.basic.time = basis_core::TimeStamp::new(d(v)),
        "time_av" => val(&mut c.basic.time_available, v),
        "dtl_h" => c.calc.date_time_local.time.hour = v as u8,
        "dtl_m" => c.calc.date_time_local.time.minute = v as u8,
        "dtl_s" => c.calc.date_time_local.time.second = v as u8,
        "aat_rem" => cs.aat_time_remaining = d(v),
        "aat_tgt" => cs.aat_speed_target = d(v),
        "aat_max" => cs.aat_speed_max = d(v),
        "aat_min" => cs.aat_speed_min = d(v),
        "tu" => cs.time_under_start_max_height = basis_core::TimeStamp::new(d(v)),
        "open_s" => cs.start_open_time_span.start = RoughTime { value: v as u32 },
        "open_e" => cs.start_open_time_span.end = RoughTime { value: v as u32 },
        "pev_start" => cs.pev_start = v as i64,
        "pev_open" => cs.pev_open = v as i64,
        "pev_closed" => cs.pev_closed = v as i64,
        "osum_active" => cs.ordered_summary.active = v as u32,
        "drift" => c.settings.task.glide.predict_wind_drift = v != 0,
        _ => return EX.with(|e| ex(&mut e.borrow_mut(), k, v)),
    }
    true
}

fn ex(e: &mut Ex, k: &str, v: u64) -> bool {
    match k {
        "wp_has" => e.wp_has = v,
        "wp_lat" => e.lat = d(v),
        "wp_lon" => e.lon = d(v),
        "nm0" => e.name[0] = v,
        "nm1" => e.name[1] = v,
        "nm2" => e.name[2] = v,
        "nm3" => e.name[3] = v,
        "cm0" => e.comment[0] = v,
        "cm1" => e.comment[1] = v,
        "cm2" => e.comment[2] = v,
        "cm3" => e.comment[3] = v,
        "khz" => e.khz = v,
        "now" => e.now = v as i64,
        "show95" => e.show95 = v != 0,
        "maxh" => e.maxh = v,
        _ => return false,
    }
    true
}

fn exec(c: &mut Ctx, f: &str, data: &mut InfoBoxData) -> bool {
    let (wp_has, lat, lon, name, comment, khz, now, show95, maxh) = EX.with(|e| {
        let e = e.borrow();
        (e.wp_has, e.lat, e.lon, text(&e.name), text(&e.comment), e.khz, e.now, e.show95, e.maxh)
    });
    let mut tb = TaskBehaviour::default_values();
    tb.set_defaults();
    let mut tm = TaskManager::new(&tb, Rc::new(EmptyWps));
    let mut ots = OrderedTaskSettings::default();
    ots.set_defaults();
    ots.start_constraints.max_height = maxh as u32;
    tm.set_ordered_task_settings(&ots);
    if wp_has != 0 {
        let mut w = Waypoint::new(GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat)));
        w.name = name;
        w.comment = comment;
        // RadioFrequency::SetKiloHertz: Bereich 118000..137000, Vielfaches von 5, nicht %25==20
        let k = khz;
        w.radio_khz = if (118_000..137_000).contains(&k) && k.is_multiple_of(5) && k % 25 != 20 { k as u32 } else { 0 };
        tm.do_goto(Rc::new(w));
    }
    let ptm = ProtectedTaskManager::new(tm, &tb);
    let wp = ptm.get_active_waypoint();
    let wp = wp.as_deref();
    let (b, k, s) = (&c.basic, &c.calc, &c.settings);
    match f {
        "bearing" => tk::update_bearing(data, k),
        "bdiff" => tk::update_bearing_diff(data, b, k),
        "radial" => tk::update_radial(data, k),
        "nextwp" => tk::update_next_waypoint(data, b, k, wp),
        "ndist" => tk::update_next_distance(data, b, k, wp),
        "ndistnom" => tk::update_next_distance_nominal(data, b, k, wp),
        "nete" => tk::update_next_ete(data, k),
        "neta" => tk::update_next_eta(data, k),
        "nalt" => tk::update_next_altitude_diff(data, k, s),
        "nalt0" => tk::update_next_mc0_altitude_diff(data, k, s),
        "nreq" => tk::update_next_altitude_require(data, k),
        "narr" => tk::update_next_altitude_arrival(data, b, k),
        "ngr" => tk::update_next_gr(data, k),
        "fdist" => tk::update_final_distance(data, k),
        "fete" => tk::update_final_ete(data, k),
        "feta" => tk::update_final_eta(data, k),
        "falt" => tk::update_final_altitude_diff(data, k, s),
        "falt0" => tk::update_final_mc0_altitude_diff(data, k, s),
        "freq" => tk::update_final_altitude_require(data, k),
        "tspd" => tk::update_task_speed(data, k),
        "tspda" => tk::update_task_speed_achieved(data, k),
        "tspdi" => tk::update_task_speed_instant(data, k),
        "tspdh" => tk::update_task_speed_hour(data, k),
        "tspde" => tk::update_task_speed_est(data, k),
        "fgr" => tk::update_final_gr(data, k),
        "aatt" => tk::update_task_aat_time(data, k),
        "aatdt" => tk::update_task_aat_time_delta(data, k),
        "aatd" => tk::update_task_aat_distance(data, k, show95),
        "aatdmax" => tk::update_task_aat_distance_max(data, k, show95),
        "aatdmin" => tk::update_task_aat_distance_min(data, k),
        "aats" => tk::update_task_aat_speed(data, k),
        "aatsmax" => tk::update_task_aat_speed_max(data, k),
        "aatsmin" => tk::update_task_aat_speed_min(data, k),
        "tumh" => tk::update_task_time_under_max_height(data, b, k, ptm.get_ordered_task_settings().start_constraints.max_height as f64),
        "nevmg" => tk::update_next_ete_vmg(data, b, k),
        "navmg" => tk::update_next_eta_vmg(data, b, k),
        "fevmg" => tk::update_final_ete_vmg(data, b, k),
        "ceff" => tk::update_cruise_efficiency(data, k),
        "sopen" => tk::update_start_open(data, b, k, now),
        "sopena" => tk::update_start_open_arrival(data, b, k, now),
        "narrow" => tk::update_next_arrow(data, b, k, wp),
        "etaaat" => tk::update_task_eta_or_aat_dt(data, k),
        _ => return false,
    }
    EX.with(|e| *e.borrow_mut() = Ex::default());
    true
}

fn main() {
    common::run(apply, exec);
}
