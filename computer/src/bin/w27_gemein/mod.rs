// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Gemeinsames der w27-Treiber; Spiegel von vergleich/w27_common.hpp.
#![allow(dead_code)]

use engine_glide::glide_solvers::glide_result::GlideResult;
use engine_route::terrain::synthetic_height;
use engine_task::ordered::TaskFactoryType;
use engine_task::stats::{DistanceStat, ElementStat, TaskStats};
use engine_task::points::task_waypoint::TaskWaypoint;
use engine_task::task_events::TaskEvents;
use engine_task::task_manager::TaskManager;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use engine_trace_wp::waypoint::{Waypoint, WaypointType, Waypoints};
use geo_core::flat::FlatGeoPoint;
use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;
use std::cell::RefCell;
use std::rc::Rc;
use terrain_core::map::RasterMap;
use terrain_core::tile::HeightMatrixIn;
use terrain_core::types::RasterLocation;

pub fn d(out: &mut Vec<String>, x: f64) {
    out.push(format!("{:016x}", x.to_bits()));
}
pub fn u(out: &mut Vec<String>, x: u32) {
    out.push(x.to_string());
}
pub fn b(out: &mut Vec<String>, x: bool) {
    out.push((x as u8).to_string());
}
pub fn p(out: &mut Vec<String>, point: GeoPoint) {
    d(out, point.longitude.native_value());
    d(out, point.latitude.native_value());
}
pub fn v(out: &mut Vec<String>, vector: GeoVector) {
    d(out, vector.distance);
    d(out, vector.bearing.native_value());
}

fn ot_gr(o: &mut Vec<String>, r: &GlideResult) {
    let mut r = r.clone();
    if !r.is_defined() {
        r.head_wind = 0.0;
        r.v_opt = 0.0;
        r.min_arrival_altitude = 0.0;
        r.vector = GeoVector::invalid();
        r.pure_glide_min_arrival_altitude = 0.0;
        r.pure_glide_height = 0.0;
        r.pure_glide_altitude_difference = 0.0;
        r.cruise_track_bearing = Angle::zero();
        r.effective_wind_angle = Angle::zero();
        r.height_climb = 0.0;
        r.height_glide = 0.0;
        r.time_elapsed = 0.0;
        r.time_virtual = 0.0;
        r.altitude_difference = 0.0;
        r.effective_wind_speed = 0.0;
    } else if !r.is_ok() {
        r.cruise_track_bearing = Angle::zero();
        r.time_virtual = 0.0;
        r.pure_glide_height = 0.0;
        r.height_climb = 0.0;
        r.height_glide = 0.0;
        r.time_elapsed = 0.0;
        r.pure_glide_altitude_difference = 0.0;
        r.head_wind = 0.0;
        r.v_opt = 0.0;
    } else {
        r.cruise_track_bearing = Angle::zero();
        r.time_virtual = 0.0;
    }
    b(o, r.is_ok());
    u(o, r.validity as u32);
    d(o, r.v_opt);
    v(o, r.vector);
    d(o, r.time_elapsed);
    d(o, r.time_virtual);
    d(o, r.height_climb);
    d(o, r.height_glide);
    d(o, r.altitude_difference);
    d(o, r.min_arrival_altitude);
    d(o, r.pure_glide_height);
    d(o, r.head_wind);
}

fn ot_ds(o: &mut Vec<String>, x: &DistanceStat) {
    d(o, x.distance);
    d(o, x.speed);
    d(o, x.speed_incremental);
}

fn ot_es(o: &mut Vec<String>, e: &ElementStat) {
    p(o, e.location_remaining);
    v(o, e.vector_remaining);
    v(o, e.next_leg_vector);
    d(o, e.time_started.value);
    d(o, e.time_elapsed);
    d(o, e.time_remaining_now);
    d(o, e.time_remaining_start);
    d(o, e.time_planned);
    d(o, e.gradient);
    ot_ds(o, &e.remaining_effective);
    ot_ds(o, &e.remaining);
    ot_ds(o, &e.planned);
    ot_ds(o, &e.travelled);
    ot_ds(o, &e.pirker);
    ot_gr(o, &e.solution_planned);
    ot_gr(o, &e.solution_travelled);
    ot_gr(o, &e.solution_remaining);
    ot_gr(o, &e.solution_mc0);
}

fn ot_stats(o: &mut Vec<String>, s: &TaskStats) {
    u(o, s.active_index);
    b(o, s.task_valid);
    b(o, s.has_targets);
    b(o, s.is_mat);
    b(o, s.has_optional_starts);
    b(o, s.task_finished);
    b(o, s.inside_oz);
    b(o, s.need_to_arm);
    b(o, s.flight_mode_final_glide);
    d(o, s.glide_required);
    d(o, s.cruise_efficiency);
    d(o, s.effective_mc);
    d(o, s.mc_best);
    d(o, s.distance_nominal);
    d(o, s.distance_max_total);
    d(o, s.distance_max);
    d(o, s.distance_min);
    d(o, s.distance_scored);
    d(o, s.inst_speed_slow);
    d(o, s.inst_speed_fast);
    ot_es(o, &s.total);
    ot_es(o, &s.current_leg);
    let started = s.start.has_started();
    d(o, s.start.time.value);
    d(o, if started { s.start.altitude } else { 0.0 });
    d(o, if started { s.start.ground_speed } else { 0.0 });
}

#[derive(Default)]
pub struct EvLog {
    pub v: Vec<u32>,
}

impl TaskEvents for EvLog {
    fn enter_transition(&mut self, tp: &TaskWaypoint) {
        self.v.push(1);
        self.v.push(tp.get_waypoint().id.get());
    }
    fn exit_transition(&mut self, tp: &TaskWaypoint) {
        self.v.push(2);
        self.v.push(tp.get_waypoint().id.get());
    }
    fn active_advanced(&mut self, tp: &TaskWaypoint, i: i32) {
        self.v.push(3);
        self.v.push(tp.get_waypoint().id.get());
        self.v.push(i as u32);
    }
    fn request_arm(&mut self, tp: &TaskWaypoint) {
        self.v.push(4);
        self.v.push(tp.get_waypoint().id.get());
    }
    fn task_start(&mut self) {
        self.v.push(5);
    }
    fn task_finish(&mut self) {
        self.v.push(6);
    }
}

pub fn tm_state(o: &mut Vec<String>, tm: &TaskManager, ev: &Rc<RefCell<EvLog>>) {
    u(o, tm.get_mode() as u32);
    u(o, tm.get_active_task_point_index());
    b(o, tm.check_task());
    b(o, tm.check_ordered_task());
    b(o, tm.stats_valid());
    u(o, tm.get_ordered_task().task_size());
    ot_stats(o, tm.get_stats());
    let c = tm.get_common_stats();
    u(o, c.task_type as u32);
    b(o, c.active_has_next);
    b(o, c.active_has_previous);
    b(o, c.next_is_last);
    b(o, c.previous_is_first);
    b(o, c.landable_reachable);
    d(o, c.aat_time_remaining);
    d(o, c.aat_speed_target);
    d(o, c.aat_speed_max);
    d(o, c.aat_speed_min);
    d(o, c.v_block);
    d(o, c.v_dolphin);
    d(o, c.current_risk_mc);
    b(o, c.time_under_start_max_height.is_defined());
    d(o, c.time_under_start_max_height.to_duration()); // mut2: task_manager.rs:255
    u(o, tm.get_alternates().len() as u32);
    for ap in tm.get_alternates().iter() {
        u(o, ap.waypoint.id.get());
        ot_gr(o, &ap.solution);
    }
    {
        let ab = tm.get_abort_task().abort();
        u(o, ab.task_size());
        u(o, ab.get_active_index());
        for i in 0..ab.task_size() as usize {
            u(o, ab.get_alternate(i).get_waypoint_ptr().id.get());
            ot_gr(o, ab.get_alternate_solution(i));
        }
    }
    let mut e = ev.borrow_mut();
    u(o, e.v.len() as u32);
    for x in e.v.iter() {
        u(o, *x);
    }
    e.v.clear();
}

#[allow(clippy::too_many_arguments)]
pub fn build_map(sx: u32, sy: u32, tsx: u32, tsy: u32, mask: u32, mode: u32, lo0: f64, lo1: f64, la0: f64, la1: f64) -> RasterMap {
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

pub struct Tok<'a>(pub std::str::SplitWhitespace<'a>);

impl<'a> Tok<'a> {
    pub fn s(&mut self) -> &'a str {
        self.0.next().unwrap_or("")
    }
    pub fn u(&mut self) -> u32 {
        self.s().parse().unwrap()
    }
    pub fn i(&mut self) -> i32 {
        self.s().parse().unwrap()
    }
    pub fn n(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(self.s(), 16).unwrap())
    }
    pub fn geo(&mut self) -> GeoPoint {
        let lat = self.n();
        let lon = self.n();
        GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
    }
}

pub fn lies_wegpunkte(t: &mut Tok, n: u32) -> Rc<WaypointsAdapter> {
    let mut wps = Waypoints::new();
    for _ in 0..n {
        let mut w = Waypoint::new(t.geo());
        w.elevation = t.n();
        w.has_elevation = true;
        w.type_ = WaypointType::from_index(t.u() as u8);
        w.id = 0;
        w.flat_location = FlatGeoPoint::new(0, 0);
        wps.append_new(w);
    }
    wps.optimise();
    Rc::new(WaypointsAdapter::new(wps))
}

pub fn factory_type(k: u32) -> TaskFactoryType {
    match k {
        0 => TaskFactoryType::MAT,
        1 => TaskFactoryType::AAT,
        2 => TaskFactoryType::RACING,
        _ => TaskFactoryType::FAI_GENERAL,
    }
}
