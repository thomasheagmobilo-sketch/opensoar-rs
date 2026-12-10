// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Differenztest Engine/Task/Factory (w10a), Gegenstueck zu vergleich/drv_factory.cpp.
#![allow(dead_code, unused_imports)] // Vorspann aus drv_engine_task.rs, nur ein Teil wird gebraucht
#![allow(clippy::needless_range_loop, clippy::needless_late_init, unused_variables, unused_assignments)] // Ablauf wie C++

use basis_core::TimeStamp;
use engine_glide::glide_solvers::glide_result::Validity;
use engine_glide::{AircraftState, GlideResult};
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::ordered::{
    FinishConstraints, StartConstraints, TaskFactoryType, TaskPointFactoryType, is_fai,
};
use engine_task::points::ScoredTaskPoint as ScoredPoint;
use engine_task::points::ScoredTaskPointHooks;
use engine_task::route_config::{ReachMode, RouteMode, RoutePolar};
use engine_task::shapes::{
    FAITrianglePointValidator, FAITriangleRules, FAITriangleSettings, FAITriangleValidator,
    OrderedTaskLike, Threshold, generate_fai_triangle_area,
};
use engine_task::task_behaviour::{AbortTaskMode, AutoMCMode, SectorDefaults, TaskStartMargins};
use engine_task::{
    AnnularSectorZone, Boundary, CylinderZone, DistanceStat, DistanceStatComputer, ElementStat,
    ElementStatComputer, IncrementalSpeedComputer, KeyholeZone, LineSectorZone, ObservationZone,
    ObservationZoneClient, ObservationZonePoint, SampledTaskPoint, ScoredTaskPoint, SectorZone,
    Shape, StartStats, SymmetricSectorZone, TaskBehaviour, TaskPoint, TaskPointType, TaskStats,
    TaskStatsComputer, TaskSummary, TaskSummaryPoint, TaskVario, TaskVarioComputer, TaskWaypoint,
    Waypoint, WindowStats, WindowStatsComputer,
};
use geo_core::flat::FlatProjection;
use geo_core::{AltitudeReference, GeoPoint, GeoVector, SearchPoint};
use math_core::Angle;
use std::io::{self, BufRead};
use std::rc::Rc;

fn double_to_hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn hex_to_double(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

fn cpp_stoul(s: &str) -> u64 {
    let mut result: u64 = 0;
    for ch in s.bytes() {
        if !ch.is_ascii_digit() {
            break;
        }
        result = result.saturating_mul(10).saturating_add((ch - b'0') as u64);
    }
    result
}

struct Args<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl<'a> Args<'a> {
    fn new(line: &'a str) -> Self {
        Self {
            it: line.split_whitespace(),
        }
    }

    fn raw(&mut self) -> &'a str {
        self.it.next().unwrap()
    }

    fn n(&mut self) -> f64 {
        hex_to_double(self.raw())
    }

    fn a(&mut self) -> Angle {
        Angle::native(self.n())
    }

    fn i(&mut self) -> i32 {
        self.raw().parse().unwrap()
    }

    fn u(&mut self) -> u32 {
        self.raw().parse().unwrap()
    }

    fn stoul(&mut self) -> u32 {
        cpp_stoul(self.raw()) as u32
    }

    fn b(&mut self) -> bool {
        self.i() != 0
    }

    fn gp(&mut self) -> GeoPoint {
        GeoPoint::new(self.a(), self.a())
    }

    #[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
    fn v(&mut self) -> GeoVector {
        GeoVector::new(self.n(), self.a())
    }
}

fn d(out: &mut Vec<String>, x: f64) {
    out.push(double_to_hex(x));
}

fn u(out: &mut Vec<String>, x: u32) {
    out.push(x.to_string());
}

fn b(out: &mut Vec<String>, x: bool) {
    out.push((x as u8).to_string());
}

fn p(out: &mut Vec<String>, point: GeoPoint) {
    d(out, point.longitude.native_value());
    d(out, point.latitude.native_value());
}

fn v(out: &mut Vec<String>, vector: GeoVector) {
    d(out, vector.distance);
    d(out, vector.bearing.native_value());
}

fn rp_ok(z: &dyn ObservationZonePoint, radius: f64, mag: f64) -> bool {
    let dmag = radius.min(100.0).max(radius * mag);
    (0..360).any(|dg| {
        (0..90).any(|k| {
            let loc = GeoVector::new((0.1 + k as f64 / 100.0) * dmag, Angle::degrees(dg as f64))
                .end_point(&z.get_reference());
            z.is_in_sector(loc)
        })
    })
}

fn rp(out: &mut Vec<String>, z: &dyn ObservationZonePoint, radius: f64) {
    for mag in [0.3, 1.0] {
        if rp_ok(z, radius, mag) {
            p(out, z.get_random_point_in_sector(mag));
        } else {
            out.push("x".to_string());
        }
    }
}

fn boundary(out: &mut Vec<String>, b: &Boundary) {
    u(out, b.len() as u32);
    for point in b.iter() {
        p(out, *point);
    }
}

fn glide_result(ok: bool, alt_diff: f64, time: f64) -> GlideResult {
    let mut r = GlideResult::blank();
    r.reset();
    r.validity = if ok {
        Validity::OK
    } else {
        Validity::NO_SOLUTION
    };
    r.altitude_difference = alt_diff;
    r.time_elapsed = time;
    r
}

fn make_waypoint(location: GeoPoint, id: u32) -> Rc<Waypoint> {
    let wp = Waypoint::new(location);
    wp.id.set(id);
    Rc::new(wp)
}

fn make_waypoints(locs: &[GeoPoint], ids: &[u32], unique: bool) -> Vec<Rc<Waypoint>> {
    let mut result: Vec<Rc<Waypoint>> = Vec::new();
    for i in 0..locs.len() {
        if !unique && i > 1 && i < 3 && !result.is_empty() {
            result.push(result[1].clone());
        } else {
            result.push(make_waypoint(locs[i], ids[i]));
        }
    }
    result
}

struct TestTask {
    wps: Vec<Rc<Waypoint>>,
    size: u32,
    settings: OrderedTaskSettings,
}

impl OrderedTaskLike for TestTask {
    fn factory_is_unique(&self) -> bool {
        for i in 0..self.size {
            for j in (i + 1)..self.size {
                if i == 0 && j + 1 == self.size {
                    continue;
                }
                if Rc::ptr_eq(&self.wps[i as usize], &self.wps[j as usize]) {
                    return false;
                }
            }
        }
        true
    }

    fn task_size(&self) -> u32 {
        self.size
    }

    fn planned_distance(&self, index: u32) -> f64 {
        if index == 0 || index as usize >= self.wps.len() {
            return 0.0;
        }
        self.wps[(index - 1) as usize]
            .location
            .distance(&self.wps[index as usize].location)
    }

    fn point_location(&self, index: u32) -> GeoPoint {
        self.wps
            .get(index as usize)
            .map(|wp| wp.location)
            .unwrap_or_else(GeoPoint::zero)
    }

    fn waypoint_id(&self, index: u32) -> u32 {
        self.wps.get(index as usize).map(|wp| wp.id.get()).unwrap_or(0)
    }

    fn settings(&self) -> &OrderedTaskSettings {
        &self.settings
    }
}

struct AlwaysHooks;

impl ScoredTaskPointHooks for AlwaysHooks {
    fn check_enter_transition(&self, _now: &AircraftState, _last: &AircraftState) -> bool {
        true
    }

    fn check_exit_transition(&self, _now: &AircraftState, _last: &AircraftState) -> bool {
        true
    }
}

fn task_type(x: u32) -> engine_task::TaskType {
    match x {
        0 => engine_task::TaskType::NONE,
        1 => engine_task::TaskType::ORDERED,
        2 => engine_task::TaskType::ABORT,
        _ => engine_task::TaskType::GOTO,
    }
}

fn task_factory_type(x: u32) -> TaskFactoryType {
    match x {
        0 => TaskFactoryType::FAI_GENERAL,
        1 => TaskFactoryType::FAI_TRIANGLE,
        2 => TaskFactoryType::FAI_OR,
        3 => TaskFactoryType::FAI_GOAL,
        4 => TaskFactoryType::RACING,
        5 => TaskFactoryType::AAT,
        6 => TaskFactoryType::MAT,
        7 => TaskFactoryType::MIXED,
        8 => TaskFactoryType::TOURING,
        _ => TaskFactoryType::COUNT,
    }
}

fn task_point_type(x: u32) -> TaskPointType {
    match x {
        0 => TaskPointType::UNORDERED,
        1 => TaskPointType::START,
        2 => TaskPointType::AST,
        3 => TaskPointType::AAT,
        _ => TaskPointType::FINISH,
    }
}

fn shape(x: u32) -> Shape {
    match x {
        0 => Shape::LINE,
        1 => Shape::CYLINDER,
        2 => Shape::MAT_CYLINDER,
        3 => Shape::SECTOR,
        4 => Shape::FAI_SECTOR,
        5 => Shape::DAEC_KEYHOLE,
        6 => Shape::BGAFIXEDCOURSE,
        7 => Shape::BGAENHANCEDOPTION,
        8 => Shape::BGA_START,
        9 => Shape::ANNULAR_SECTOR,
        10 => Shape::SYMMETRIC_QUADRANT,
        _ => Shape::CUSTOM_KEYHOLE,
    }
}

fn waypoint_type(x: u32) -> engine_task::waypoint::WaypointType {
    use engine_task::waypoint::WaypointType as W;
    match x {
        0 => W::NORMAL,
        1 => W::AIRFIELD,
        2 => W::OUTLANDING,
        3 => W::MOUNTAIN_TOP,
        4 => W::MOUNTAIN_PASS,
        5 => W::BRIDGE,
        6 => W::TUNNEL,
        7 => W::TOWER,
        8 => W::POWERPLANT,
        9 => W::OBSTACLE,
        10 => W::THERMAL_HOTSPOT,
        11 => W::MARKER,
        12 => W::VOR,
        13 => W::NDB,
        14 => W::DAM,
        15 => W::CASTLE,
        16 => W::INTERSECTION,
        17 => W::REPORTING_POINT,
        18 => W::PGTAKEOFF,
        _ => W::PGLANDING,
    }
}

fn threshold(x: u32) -> Threshold {
    match x {
        0 => Threshold::FAI,
        1 => Threshold::KM500,
        _ => Threshold::MAX,
    }
}

fn altitude_reference(x: u32) -> AltitudeReference {
    match x {
        0 => AltitudeReference::AGL,
        1 => AltitudeReference::MSL,
        _ => AltitudeReference::STD,
    }
}

fn route_mode(x: u32) -> RouteMode {
    match x {
        0 => RouteMode::NONE,
        1 => RouteMode::TERRAIN,
        2 => RouteMode::AIRSPACE,
        _ => RouteMode::BOTH,
    }
}

fn reach_mode(x: u32) -> ReachMode {
    match x {
        0 => ReachMode::OFF,
        2 => ReachMode::TURNING,
        _ => ReachMode::STRAIGHT,
    }
}

fn route_polar(x: u32) -> RoutePolar {
    if x == 0 {
        RoutePolar::TASK
    } else {
        RoutePolar::SAFETY
    }
}

fn auto_mc_mode(x: u32) -> AutoMCMode {
    match x {
        0 => AutoMCMode::FINALGLIDE,
        2 => AutoMCMode::BOTH,
        _ => AutoMCMode::CLIMBAVERAGE,
    }
}

fn abort_task_mode(x: u32) -> AbortTaskMode {
    match x {
        1 => AbortTaskMode::TASK,
        2 => AbortTaskMode::HOME,
        _ => AbortTaskMode::SIMPLE,
    }
}

fn leg_point(
    location: GeoPoint,
    radius: f64,
    id: u32,
    tp_type: TaskPointType,
    behaviour: &TaskBehaviour,
) -> Rc<engine_task::ordered::OrderedTaskPoint> {
    let wp = make_waypoint(location, id);
    let oz = CylinderZone::new(location, radius);
    let is_scored = false;
    engine_task::ordered::OrderedTaskPoint::new(tp_type, Box::new(oz), wp, behaviour, is_scored)
}

/// W4C: wie C++ `make_leg_point(..., kind)`; kind Bit 0 = AAT-Zwischenpunkt, Bit 1 = Sektor.
fn leg_point_kind(
    location: GeoPoint,
    radius: f64,
    id: u32,
    tp_type: TaskPointType,
    behaviour: &TaskBehaviour,
    kind: u32,
) -> Rc<engine_task::ordered::OrderedTaskPoint> {
    let wp = make_waypoint(location, id);
    let oz: Box<dyn ObservationZonePoint> =
        if kind & 4 != 0 && (tp_type == TaskPointType::START || tp_type == TaskPointType::FINISH) {
            Box::new(LineSectorZone::new(location, radius))
        } else if kind & 2 != 0 {
            Box::new(SymmetricSectorZone::new(location, radius))
        } else {
            Box::new(CylinderZone::new(location, radius))
        };
    match tp_type {
        TaskPointType::START | TaskPointType::FINISH => {
            engine_task::ordered::OrderedTaskPoint::new(tp_type, oz, wp, behaviour, false)
        }
        _ => {
            if kind & 1 != 0 {
                engine_task::ordered::OrderedTaskPoint::new_aat(oz, wp, behaviour)
            } else {
                let adv_ast = W4_ADV[0].load(std::sync::atomic::Ordering::Relaxed)
                    && W4_ADV[3].load(std::sync::atomic::Ordering::Relaxed);
                let ast =
                    engine_task::ordered::OrderedTaskPoint::new_ast(oz, wp, behaviour, adv_ast);
                // cova9: ASTPoint::SetScoreExit (ASTPoint.hpp:45); 4. Parameter von new_ast ist boundary_scored
                if adv_ast {
                    ast.set_score_exit(true);
                }
                ast
            }
        }
    }
}

// ---- W4B1: Aufgabenkette fuer die Loeser-Befehle ----
struct W4 {
    pts: Vec<Rc<engine_task::ordered::OrderedTaskPoint>>,
    st: Vec<AircraftState>,
    gset: engine_glide::GlideSettings,
    gp: engine_glide::GlidePolar,
    active: usize,
    proj: FlatProjection,
}

fn gr(o: &mut Vec<String>, r: &GlideResult) {
    let mut r = r.clone();
    /* wie drv_engine_glide: nicht definierte Felder (C++ uninitialisiert) auf 0 */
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
        /* SolveVertical setzt time_virtual nicht (uninitialisiert) */
        r.time_virtual = 0.0;
    }
    let r = &r;
    b(o, r.is_ok());
    u(o, r.validity as u32);
    d(o, r.v_opt);
    v(o, r.vector);
    d(o, r.time_elapsed);
    d(o, r.time_virtual);
    d(o, r.height_climb);
    d(o, r.height_glide);
    d(o, r.altitude_difference);
    d(o, r.start_altitude);
    d(o, r.min_arrival_altitude);
    d(o, r.pure_glide_height);
    d(o, r.head_wind);
}

fn w4c_targets(o: &mut Vec<String>, t: &W4) {
    for pt in &t.pts {
        if pt.get_type() == TaskPointType::AAT {
            p(o, pt.get_target());
        }
    }
}

// w4c_advance: [aktiv, require_arm, start score_exit, ast score_exit]
static W4_ADV: [std::sync::atomic::AtomicBool; 4] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];
static W4_CONS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static W4_EXT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn w4_read(a: &mut Args, o: &mut Vec<String>) -> W4 {
    w4_read_x(a, o, W4_EXT.load(std::sync::atomic::Ordering::Relaxed))
}

#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
fn w4_read_x(a: &mut Args, o: &mut Vec<String>, ext: bool) -> W4 {
    let mc = a.n();
    let bugs = a.n();
    let ballast = a.n();
    let drift = a.b();
    let n = a.u() as usize;
    let active = a.u() as usize;
    let mut gset = engine_glide::GlideSettings::new();
    gset.set_defaults();
    gset.predict_wind_drift = drift;
    let mut gp = engine_glide::GlidePolar::new(0.0, bugs, ballast);
    gp.set_mc(mc);
    let mut tb = TaskBehaviour::default();
    tb.set_defaults();
    let mut settings = OrderedTaskSettings::default();
    settings.set_defaults();
    if W4_ADV[0].load(std::sync::atomic::Ordering::Relaxed) {
        settings.start_constraints.require_arm =
            W4_ADV[1].load(std::sync::atomic::Ordering::Relaxed);
        settings.start_constraints.score_exit =
            W4_ADV[2].load(std::sync::atomic::Ordering::Relaxed);
    }
    let mut fai_height = 0.0;
    let cons = W4_CONS.load(std::sync::atomic::Ordering::Relaxed);
    if cons {
        settings.start_constraints.max_speed = a.n();
        settings.start_constraints.max_height = a.u();
        settings.start_constraints.max_height_ref = if a.b() {
            AltitudeReference::MSL
        } else {
            AltitudeReference::AGL
        };
        settings.finish_constraints.min_height = a.u();
        settings.finish_constraints.min_height_ref = if a.b() {
            AltitudeReference::MSL
        } else {
            AltitudeReference::AGL
        };
        let fai = a.b();
        settings.start_constraints.fai_finish = fai;
        settings.finish_constraints.fai_finish = fai;
        fai_height = a.n();
        let ov = a.u();
        let ob = a.u();
        if ov != 9999 {
            settings.start_constraints.open_time_span = basis_core::RoughTimeSpan::new(
                basis_core::RoughTime::from_minute_of_day(ov),
                basis_core::RoughTime::from_minute_of_day(ob),
            );
        }
    }
    let mut locs: Vec<GeoPoint> = Vec::new();
    let mut ent: Vec<u32> = Vec::new();
    let mut kinds: Vec<u32> = vec![0; n];
    let mut mns: Vec<u32> = vec![0; n];
    let mut mxs: Vec<u32> = vec![0; n];
    let mut pts: Vec<Rc<engine_task::ordered::OrderedTaskPoint>> = Vec::new();
    for i in 0..n {
        let pp = a.gp();
        let r = a.n();
        let e = a.u();
        if ext {
            kinds[i] = a.u();
            mns[i] = a.u();
            mxs[i] = a.u();
        }
        let ty = if i == 0 {
            TaskPointType::START
        } else if i + 1 == n {
            TaskPointType::FINISH
        } else {
            TaskPointType::AST
        };
        pts.push(leg_point_kind(pp, r, (i + 1) as u32, ty, &tb, kinds[i]));
        if ty == TaskPointType::START {
            pts[i].set_start_constraints(&settings.start_constraints);
        }
        if ty == TaskPointType::FINISH {
            pts[i].set_finish_constraints(&settings.finish_constraints);
            if cons {
                pts[i].set_fai_finish_height(fai_height);
            }
        }
        locs.push(pp);
        ent.push(e);
    }
    for i in 0..n {
        let prev = if i > 0 {
            Some(pts[i - 1].clone())
        } else {
            None
        };
        let next = if i + 1 < n {
            Some(pts[i + 1].clone())
        } else {
            None
        };
        pts[i].set_neighbours(prev, next);
    }
    let projection = FlatProjection::new(locs[0]);
    for i in 0..n {
        pts[i].update_oz_from_observation_zone(&projection);
        pts[i].set_search_max_total(&SearchPoint::new(locs[i]));
        if ext && (kinds[i] & 1) != 0 && i > 0 && i + 1 < n {
            // AAT: Min/Max-Suchpunkte auf dem Rand
            let bp = pts[i].get_boundary_points();
            let len = bp.len();
            pts[i].set_search_min(&bp[(mns[i] as usize) % len]);
            pts[i].set_search_max(&bp[(mxs[i] as usize) % len]);
        }
    }
    let nst = a.u() as usize;
    let mut st: Vec<AircraftState> = Vec::new();
    for _ in 0..nst {
        let mut s = AircraftState::blank();
        s.time = TimeStamp::new(a.n());
        s.location = a.gp();
        s.altitude = a.n();
        s.ground_speed = a.n();
        s.true_airspeed = s.ground_speed;
        s.track = Angle::native(a.n());
        let wb = a.n();
        let wn = a.n();
        s.wind = geo_core::SpeedVector::new(Angle::native(wb), wn);
        st.push(s);
    }
    let act = if active < n { active } else { n - 1 };
    pts[0].scan_active(&pts[act]);
    for i in 0..n {
        if ent[i] == 0 {
            continue;
        }
        let mut now = AircraftState::blank();
        let mut last = AircraftState::blank();
        now.time = TimeStamp::new(10.0 + i as f64);
        last.time = TimeStamp::new(9.0 + i as f64);
        now.location = locs[i];
        last.location = GeoPoint::new(
            Angle::native(locs[i].longitude.native_value() + 1.0),
            locs[i].latitude,
        );
        pts[i].transition_enter(&now, &last);
        if ent[i] == 2 {
            let mut now2 = AircraftState::blank();
            let mut last2 = AircraftState::blank();
            now2.time = TimeStamp::new(20.0 + i as f64);
            last2.time = TimeStamp::new(19.0 + i as f64);
            now2.location = last.location;
            last2.location = locs[i];
            pts[i].transition_exit(&now2, &last2, &projection);
        }
    }
    let _planned = pts[0].scan_distance_planned();
    let _trav = pts[0].scan_distance_travelled(&if nst > 0 { st[0].location } else { locs[0] });
    let _rem = pts[0].scan_distance_remaining(&if nst > 0 { st[0].location } else { locs[0] });
    for i in 0..n {
        b(o, pts[i].has_entered());
        b(o, pts[i].has_exited());
        d(o, pts[i].elevation());
    }
    W4 {
        pts,
        st,
        gset,
        gp,
        active,
        proj: projection,
    }
}

// ---- W4B2: OrderedTask aufbauen und befliegen ----
use engine_task::abstract_task::AbstractTask;
use engine_task::ordered::OrderedTask;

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

struct OtTask {
    tb: TaskBehaviour,
    settings: OrderedTaskSettings,
    gp: engine_glide::GlidePolar,
    task: OrderedTask,
    n: usize,
}

/// mc bugs ballast drift ftype aatmin maxspeed maxheight minfinish n {lon lat radius kind}*n
fn ot_read(a: &mut Args) -> OtTask {
    let mc = a.n();
    let bugs = a.n();
    let ballast = a.n();
    let drift = a.b();
    let ft = a.u();
    let mut gp = engine_glide::GlidePolar::new(0.0, bugs, ballast);
    gp.set_mc(mc);
    let mut tb = TaskBehaviour::default();
    tb.set_defaults();
    tb.glide.predict_wind_drift = drift;
    tb.task_type_default = task_factory_type(ft);
    let mut settings = OrderedTaskSettings::default();
    settings.set_defaults();
    settings.aat_min_time = a.u() as f64;
    settings.start_constraints.max_speed = a.n();
    settings.start_constraints.max_height = a.u();
    settings.finish_constraints.min_height = a.u();
    let n = a.u() as usize;
    let mut task = OrderedTask::new(&tb);
    task.set_ordered_task_settings(&settings);
    for i in 0..n {
        let pp = a.gp();
        let rad = a.n();
        let kind = a.u();
        let ty = if i == 0 {
            TaskPointType::START
        } else if i + 1 == n {
            TaskPointType::FINISH
        } else if kind & 1 != 0 {
            TaskPointType::AAT
        } else {
            TaskPointType::AST
        };
        let np = leg_point_kind(pp, rad, (i + 1) as u32, ty, &tb, kind);
        np.set_ordered_task_settings(&settings);
        task.append(&np);
    }
    task.update_geometry();
    OtTask {
        tb,
        settings,
        gp,
        task,
        n,
    }
}

fn ot_state(a: &mut Args) -> AircraftState {
    let mut s = AircraftState::blank();
    s.time = TimeStamp::new(a.n());
    s.location = a.gp();
    s.altitude = a.n();
    s.ground_speed = a.n();
    s.true_airspeed = s.ground_speed;
    s.track = Angle::native(a.n());
    let wb = a.n();
    let wn = a.n();
    s.wind = geo_core::SpeedVector::new(Angle::native(wb), wn);
    s.flying = a.b();
    s
}

fn virt_all<
    T: engine_task::points::task_point::TaskPointExt + engine_glide::glide_solvers::TaskPointLike,
>(
    o: &mut Vec<String>,
    t: &T,
    reference: GeoPoint,
) {
    use engine_glide::glide_solvers::TaskPointLike;
    use engine_task::points::task_point::TaskPointExt;
    u(o, TaskPointExt::get_type(t) as u32);
    p(o, TaskPointExt::get_location(t));
    p(o, TaskPointExt::get_location_remaining(t));
    v(o, TaskPointExt::get_vector_remaining(t, &reference));
    v(o, TaskPointExt::get_next_leg_vector(t));
    d(o, TaskPointExt::get_elevation(t));
    b(o, TaskPointExt::has_target(t));
    d(o, TaskPointExt::distance(t, &reference));
    v(o, TaskPointLike::vector_remaining(t, reference));
    d(o, TaskPointLike::elevation(t));
}

fn ot_summary(o: &mut Vec<String>, t: &OrderedTask) {
    u(o, t.task_size());
    b(o, t.has_start());
    b(o, t.has_finish());
    b(o, t.has_optional_starts());
    u(o, t.get_active_task_point_index());
    u(o, t.check_task().bits());
    b(o, t.is_full());
    b(o, t.has_targets());
    b(o, t.get_stats().task_valid);
    b(o, t.get_stats().has_targets);
    b(o, t.get_stats().is_mat);
    b(o, t.get_stats().has_optional_starts);
    u(o, t.get_optional_start_point_count());
    for i in 0..t.get_optional_start_point_count() as usize {
        d(
            o,
            t.get_optional_start_point(i)
                .get_location()
                .longitude
                .native_value(),
        );
    }
    if !t.get_optional_start_points().is_empty() {
        u(o, t.get_optional_start_points().len() as u32);
    }
    u(o, t.get_last_intermediate_achieved());
    let ty = t.get_factory_types(true);
    u(o, ty.len() as u32);
    for x in ty {
        u(o, x as u32);
    }
    u(
        o,
        engine_task::ordered::task_advance::TaskAdvance::get_state(t.get_task_advance()) as u32,
    );
    if t.task_size() > 0 {
        u(o, t.get_point_search_points(0).len() as u32);
    }
}

// ---- W4B3: Factory-Zustand und TaskManager-Treiberhilfen ----
use engine_task::ordered::abstract_task_factory::{TaskFactory, get_oz_size};
use engine_task::ordered::task_factory::get_type as factory_get_type;
use engine_task::task_events::TaskEvents;
use engine_task::task_manager::TaskManager;
use engine_task::waypoint::WaypointPtr;
use engine_task::waypoint_source::WaypointSource;
use std::cell::RefCell;

fn pf_type(x: u32) -> TaskPointFactoryType {
    use TaskPointFactoryType as T;
    match x {
        0 => T::START_SECTOR,
        1 => T::START_LINE,
        2 => T::START_CYLINDER,
        3 => T::FAI_SECTOR,
        4 => T::CUSTOM_KEYHOLE,
        5 => T::DAEC_KEYHOLE,
        6 => T::BGAFIXEDCOURSE_SECTOR,
        7 => T::BGAENHANCEDOPTION_SECTOR,
        8 => T::AST_CYLINDER,
        9 => T::MAT_CYLINDER,
        10 => T::AAT_CYLINDER,
        11 => T::AAT_SEGMENT,
        12 => T::FINISH_SECTOR,
        13 => T::FINISH_LINE,
        14 => T::FINISH_CYLINDER,
        15 => T::START_BGA,
        16 => T::AAT_ANNULAR_SECTOR,
        17 => T::SYMMETRIC_QUADRANT,
        _ => T::AAT_KEYHOLE,
    }
}

fn fac_state(o: &mut Vec<String>, task: &mut OrderedTask) {
    // FAI_TRIANGLE-Validate liest sonst vector_planned uninitialisiert
    task.update_geometry();
    // zweiter Lauf: stats.task_valid wird vor der Distanzaktualisierung berechnet (vector_planned frischer Beine im Original uninitialisiert, UB)
    task.update_geometry();
    ot_summary(o, task);
    let tf = TaskFactory::new(task);
    u(o, tf.validate().bits());
    u(o, tf.validate_fai_ozs().bits());
    u(o, tf.validate_mat_ozs().bits());
    b(o, tf.is_closed());
    b(o, tf.is_unique());
    b(o, tf.is_homogeneous());
    u(o, tf.get_default_start_type() as u32);
    u(o, tf.get_default_intermediate_type() as u32);
    u(o, tf.get_default_finish_type() as u32);
    let n = tf.task.task_size();
    for i in 0..n {
        let tp = tf.task.get_task_point(i as usize).clone();
        u(o, factory_get_type(&tp) as u32);
        let (sh, sz) = tp.with_oz(|oz| (oz.shape() as u32, get_oz_size(oz)));
        u(o, sh);
        d(o, sz);
        u(o, tp.get_waypoint_ptr().id.get());
    }
    for i in 0..=n {
        let set = tf.get_valid_types(i);
        let mut m = 0u32;
        for k in 0..19u32 {
            if set.contains(pf_type(k)) {
                m |= 1 << k;
            }
        }
        u(o, m);
    }
    // cova7: Zusatzstartpunkte (Typ, Zonenform, Wegpunkt)
    let nopt = tf.task.get_optional_start_point_count();
    u(o, nopt);
    for i in 0..nopt {
        let tp = tf.task.get_optional_start_point(i as usize).clone();
        u(o, factory_get_type(&tp) as u32);
        let sh = tp.with_oz(|oz| oz.shape() as u32);
        u(o, sh);
        u(o, tp.get_waypoint_ptr().id.get());
    }
}

struct EvLog {
    v: Vec<u32>,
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

#[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
struct EmptyWps;

impl WaypointSource for EmptyWps {
    fn get_nearest_landable(&self, _loc: &GeoPoint, _range: f64) -> Option<WaypointPtr> {
        None
    }
    fn visit_within_range(
        &self,
        _loc: &GeoPoint,
        _range: f64,
        _visitor: &mut dyn FnMut(&WaypointPtr),
    ) {
    }
    fn get_home(&self) -> Option<WaypointPtr> {
        None
    }
    fn generate_takeoff_point(&self, loc: &GeoPoint, _terrain_alt: f64) -> Waypoint {
        Waypoint::new(*loc)
    }
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr {
        wp
    }
}

#[path = "../../../engine_trace_wp/src/util/quad_tree.rs"]
#[allow(dead_code)]
mod quad_tree;
use quad_tree::{Point as QPoint, QuadAccessor, QuadTree};

struct WpAcc;
impl QuadAccessor<WaypointPtr> for WpAcc {
    fn get_x(w: &WaypointPtr) -> i32 {
        w.flat_location.get().x
    }
    fn get_y(w: &WaypointPtr) -> i32 {
        w.flat_location.get().y
    }
}

/// `Waypoints` des Originals (QuadTree mit Grenzen, Projektion, `Append`/`Optimise`).
struct VecWps {
    v: RefCell<Vec<WaypointPtr>>,
    home: std::cell::Cell<u32>,
    proj: RefCell<geo_core::flat::TaskProjection>,
    tree: RefCell<QuadTree<WaypointPtr, WpAcc>>,
    next_id: std::cell::Cell<u32>,
}

impl VecWps {
    fn new() -> Self {
        VecWps {
            v: RefCell::new(Vec::new()),
            home: std::cell::Cell::new(0),
            proj: RefCell::new(geo_core::flat::TaskProjection::default()),
            tree: RefCell::new(QuadTree::new()),
            next_id: std::cell::Cell::new(1),
        }
    }

    /// `Waypoints::Optimise`
    fn finish(&self) {
        let mut t = self.tree.borrow_mut();
        if t.is_empty() || t.have_bounds() {
            return;
        }
        let mut p = self.proj.borrow_mut();
        p.update();
        for w in self.v.borrow().iter() {
            // const_cast des Originals: Cell-Feld im Wegpunkt statt Schreiben durch Rc
            w.project(&p.projection);
        }
        t.optimise();
    }

    /// `Waypoints::Append`
    fn append(&self, wp: WaypointPtr) {
        let mut t = self.tree.borrow_mut();
        let mut p = self.proj.borrow_mut();
        if t.have_bounds() {
            wp.project(&p.projection);
            if !t.is_within_bounds(&wp) {
                t.flatten();
                t.clear_bounds();
            }
        } else if t.is_empty() {
            p.reset(wp.location);
        }
        p.scan(wp.location);
        wp.id.set(self.next_id.get());
        self.next_id.set(self.next_id.get().wrapping_add(1));
        t.add(wp.clone());
        self.v.borrow_mut().push(wp);
    }

    fn add(&self, w: Waypoint) {
        self.append(Rc::new(w));
    }

    fn query(&self, loc: &GeoPoint, range: f64) -> (QPoint, u32) {
        let p = self.proj.borrow();
        let f = p.projection.project_integer(loc);
        (
            QPoint::new(f.x, f.y),
            p.projection.project_range_integer(range) as u32,
        )
    }
}

impl WaypointSource for VecWps {
    fn get_nearest_landable(&self, loc: &GeoPoint, range: f64) -> Option<WaypointPtr> {
        let t = self.tree.borrow();
        if t.is_empty() {
            return None;
        }
        let (pt, mr) = self.query(loc, range);
        let f = t.find_nearest_if(&pt, mr, |w: &WaypointPtr| w.is_landable());
        if f.0 == t.end() {
            return None;
        }
        Some(t.get(&f.0).clone())
    }
    fn visit_within_range(
        &self,
        loc: &GeoPoint,
        range: f64,
        visitor: &mut dyn FnMut(&WaypointPtr),
    ) {
        let found: Vec<WaypointPtr> = {
            let t = self.tree.borrow();
            if t.is_empty() {
                return;
            }
            let (pt, mr) = self.query(loc, range);
            let mut f = Vec::new();
            t.visit_within_range(&pt, mr, |w: &WaypointPtr| f.push(w.clone()));
            f
        };
        for w in &found {
            visitor(w);
        }
    }
    fn get_home(&self) -> Option<WaypointPtr> {
        let h = self.home.get();
        if h == 0 {
            return None;
        }
        self.v.borrow().iter().find(|w| w.id.get() == h).cloned()
    }
    fn generate_takeoff_point(&self, loc: &GeoPoint, terrain_alt: f64) -> Waypoint {
        let mut w = Waypoint::new(*loc);
        w.elevation = terrain_alt;
        w.has_elevation = true;
        w.name = b"(takeoff)".to_vec();
        w.waypoint_type = engine_task::waypoint::WaypointType::OUTLANDING;
        w
    }
    fn check_exists_or_append(&self, wp: WaypointPtr) -> WaypointPtr {
        // RadixTree-Blattliste ist LIFO (`head = new Leaf(head, ..)`): `Get` liefert den zuletzt eingefuegten Treffer;
        // Schluessel = NormalizeSearchString (nur ASCII-Buchstaben/Ziffern, gross)
        let norm = |s: &[u8]| -> Vec<u8> {
            s.iter()
                .copied()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_uppercase())
                .collect()
        };
        let key = norm(&wp.name);
        let found = self
            .v
            .borrow()
            .iter()
            .rev()
            .find(|w| norm(&w.name) == key)
            .cloned();
        if let Some(f) = found
            && f.is_close_to(wp.location, 100.0)
        {
            return f;
        }
        // Original: `Append` setzt `w.id` per const_cast am geteilten Wegpunkt
        self.append(wp.clone());
        wp
    }
}

struct ThrTest {
    thr: f64,
}

impl engine_task::unordered::abort_intersection_test::AbortIntersectionTest for ThrTest {
    fn intersects(&self, d: &geo_core::AGeoPoint) -> bool {
        d.point.longitude.native_value() > self.thr
    }
}

fn tm_state(o: &mut Vec<String>, tm: &TaskManager, ev: &Rc<RefCell<EvLog>>) {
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

use engine_task::factory::create::create_task_factory;
use engine_task::factory::legal_point_set::{ALL_TYPES, LegalPointSet};
use engine_task::ordered::abstract_task_factory::LegalAbstractPointType;
use engine_task::ordered::ordered_task_point::OrderedTaskPoint;

fn pf_info(o: &mut Vec<String>, tp: &OrderedTaskPoint) {
    u(o, tp.get_type() as u32);
    u(o, factory_get_type(tp) as u32);
    let (sh, sz) = tp.with_oz(|oz| (oz.shape() as u32, get_oz_size(oz)));
    u(o, sh);
    d(o, sz);
    u(o, tp.get_waypoint_ptr().id.get());
    if tp.get_type() == TaskPointType::START {
        b(o, tp.start_does_require_arm());
        b(o, tp.start_score_exit());
    }
}

fn pf_opt(o: &mut Vec<String>, np: Option<Rc<OrderedTaskPoint>>) {
    b(o, np.is_some());
    if let Some(np) = np {
        pf_info(o, &np);
    }
}

fn settings_out(o: &mut Vec<String>, s: &OrderedTaskSettings) {
    u(o, s.aat_min_time as u32);
    d(o, s.start_constraints.max_speed);
    u(o, s.start_constraints.max_height);
    u(o, s.start_constraints.max_height_ref as u32);
    b(o, s.start_constraints.require_arm);
    b(o, s.start_constraints.score_exit);
    b(o, s.start_constraints.fai_finish);
    u(o, s.finish_constraints.min_height);
    u(o, s.finish_constraints.min_height_ref as u32);
    b(o, s.finish_constraints.fai_finish);
}

fn mask_types(s: &LegalPointSet) -> u32 {
    let mut m = 0u32;
    for k in 0..19u32 {
        if s.contains(pf_type(k)) {
            m |= 1 << k;
        }
    }
    m
}

fn fac_info(o: &mut Vec<String>, f: &TaskFactory, sa: f64, ta: f64, fa: f64, s: &OrderedTaskSettings) {
    let c = f.constraints();
    b(o, c.task_scored);
    b(o, c.fai_finish);
    b(o, c.homogeneous_tps);
    b(o, c.is_closed);
    b(o, c.start_requires_arm);
    u(o, c.min_points);
    u(o, c.max_points);
    b(o, c.is_fixed_size());
    let (_, st, im, fi) = engine_task::factory::create::factory_parts(f.kind_of());
    u(o, mask_types(&st));
    u(o, mask_types(&im));
    u(o, mask_types(&fi));
    let (mut ms, mut mi, mut mf) = (0u32, 0u32, 0u32);
    for k in 0..19u32 {
        if f.is_valid_start_type(pf_type(k)) {
            ms |= 1 << k;
        }
        if f.is_valid_intermediate_type(pf_type(k)) {
            mi |= 1 << k;
        }
        if f.is_valid_finish_type(pf_type(k)) {
            mf |= 1 << k;
        }
    }
    u(o, ms);
    u(o, mi);
    u(o, mf);
    u(o, f.get_default_start_type() as u32);
    u(o, f.get_default_intermediate_type() as u32);
    u(o, f.get_default_finish_type() as u32);
    for _ in 0..3 {
        let (mut a, mut bb, mut dd) = (sa, ta, fa);
        f.get_point_default_sizes(&mut a, &mut bb, &mut dd);
        d(o, a);
        d(o, bb);
        d(o, dd);
    }
    let mut s2 = s.clone();
    f.update_ordered_task_settings(&mut s2);
    settings_out(o, &s2);
}

fn fac_extra(o: &mut Vec<String>, task: &mut OrderedTask) {
    let n = task.task_size();
    {
        let f = TaskFactory::new(task);
        for pos in 0..=n + 2 {
            b(o, f.is_position_start(pos));
            b(o, f.is_position_intermediate(pos));
            b(o, f.is_position_finish(pos));
            b(o, f.valid_abstract_type(LegalAbstractPointType::POINT_START, pos));
            b(o, f.valid_abstract_type(LegalAbstractPointType::POINT_AST, pos));
            b(o, f.valid_abstract_type(LegalAbstractPointType::POINT_AAT, pos));
            b(o, f.valid_abstract_type(LegalAbstractPointType::POINT_FINISH, pos));
            u(o, mask_types(&f.get_valid_intermediate_types(pos)));
        }
        for i in 0..n {
            let tp = f.task.get_task_point(i as usize).clone();
            u(o, f.get_mutated_point_type(&tp) as u32);
            let mut m = 0u32;
            let mut pos = 0;
            while pos <= n + 1 && pos < 32 {
                if f.is_valid_type(&tp, pos) {
                    m |= 1 << pos;
                }
                pos += 1;
            }
            u(o, m);
        }
    }
    for k in 0..9u32 {
        let g = create_task_factory(task_factory_type(k), task);
        u(o, g.validate().bits());
        b(o, g.is_closed());
        b(o, g.is_unique());
        b(o, g.is_homogeneous());
    }
}

fn read_settings(a: &mut Args) -> OrderedTaskSettings {
    let mut s = OrderedTaskSettings::default();
    s.set_defaults();
    s.aat_min_time = a.u() as f64;
    s.start_constraints.max_speed = a.n();
    s.start_constraints.max_height = a.u();
    s.start_constraints.max_height_ref = altitude_reference(a.u());
    s.start_constraints.require_arm = a.b();
    s.start_constraints.score_exit = a.b();
    s.start_constraints.fai_finish = a.b();
    s.finish_constraints.min_height = a.u();
    s.finish_constraints.min_height_ref = altitude_reference(a.u());
    s.finish_constraints.fai_finish = a.b();
    s
}

fn read_tb(a: &mut Args, ft: u32) -> TaskBehaviour {
    let mut tb = TaskBehaviour::default();
    tb.set_defaults();
    tb.task_type_default = task_factory_type(ft);
    tb.sector_defaults.start_type = pf_type(a.u());
    tb.sector_defaults.turnpoint_type = pf_type(a.u());
    tb.sector_defaults.finish_type = pf_type(a.u());
    tb
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut a = Args::new(&line);
        let cmd = match a.it.next() {
            Some(c) => c,
            None => continue,
        };
        let mut o: Vec<String> = Vec::new();
        match cmd {
            "ctor" => {
                let ft = a.u();
                let ft2 = a.u();
                let tb = read_tb(&mut a, ft);
                let (sa, ta, fa) = (a.n(), a.n(), a.n());
                let s = read_settings(&mut a);
                let mut task = OrderedTask::new(&tb);
                {
                    let f = TaskFactory::new(&mut task);
                    fac_info(&mut o, &f, sa, ta, fa, &s);
                }
                let g = create_task_factory(task_factory_type(ft2), &mut task);
                fac_info(&mut o, &g, sa, ta, fa, &s);
            }
            "point" => {
                let ft = a.u();
                let ft2 = a.u();
                let tb = read_tb(&mut a, ft);
                let mut settings = OrderedTaskSettings::default();
                settings.set_defaults();
                let pt = a.u();
                let (sr, tr, fr) = (a.n(), a.n(), a.n());
                let pp = a.gp();
                let mut task = OrderedTask::new(&tb);
                task.set_ordered_task_settings(&settings);
                let f = create_task_factory(task_factory_type(ft2), &mut task);
                pf_info(&mut o, &f.create_point_sized(pf_type(pt), make_waypoint(pp, 7), sr, tr, fr));
                pf_info(&mut o, &f.create_point(pf_type(pt), make_waypoint(pp, 8)));
                pf_opt(&mut o, f.create_start_typed(pf_type(pt), make_waypoint(pp, 9)));
                pf_opt(&mut o, f.create_intermediate_typed(pf_type(pt), make_waypoint(pp, 10)));
                pf_opt(&mut o, f.create_finish_typed(pf_type(pt), make_waypoint(pp, 11)));
                pf_opt(&mut o, f.create_start(make_waypoint(pp, 12)));
                pf_opt(&mut o, f.create_intermediate(make_waypoint(pp, 13)));
                pf_opt(&mut o, f.create_finish(make_waypoint(pp, 14)));
            }
            "mutate" => {
                let ft = a.u();
                let ft2 = a.u();
                let pt = a.u();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                tb.task_type_default = task_factory_type(ft);
                let mut settings = OrderedTaskSettings::default();
                settings.set_defaults();
                let (sr, tr, fr) = (a.n(), a.n(), a.n());
                let pp = a.gp();
                let mut task = OrderedTask::new(&tb);
                task.set_ordered_task_settings(&settings);
                let np = TaskFactory::new(&mut task).create_point_sized(
                    pf_type(pt),
                    make_waypoint(pp, 21),
                    sr,
                    tr,
                    fr,
                );
                let f = create_task_factory(task_factory_type(ft2), &mut task);
                let mt = f.get_mutated_point_type(&np);
                u(&mut o, mt as u32);
                pf_info(&mut o, &f.create_mutated_point(&np, mt));
                pf_info(&mut o, &f.create_mutated_point(&np, pf_type(pt)));
                let mut m = 0u32;
                for pos in 0..8u32 {
                    if f.is_valid_type(&np, pos) {
                        m |= 1 << pos;
                    }
                }
                u(&mut o, m);
            }
            "ops" => {
                let ft = a.u();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                tb.task_type_default = task_factory_type(ft);
                let mut settings = OrderedTaskSettings::default();
                settings.set_defaults();
                let mut task = OrderedTask::new(&tb);
                task.set_ordered_task_settings(&settings);
                fac_state(&mut o, &mut task);
                fac_extra(&mut o, &mut task);
                let nops = a.u();
                for i in 0..nops {
                    let op = a.u();
                    let idx = a.u();
                    let pt = a.u();
                    let pp = a.gp();
                    let am = a.b();
                    let id = 200 + i;
                    let ok;
                    if op == 7 {
                        task.set_factory(task_factory_type(idx));
                        ok = true;
                    } else {
                        let mut f = TaskFactory::new(&mut task);
                        ok = match op {
                            0 => {
                                let np = f.create_point(pf_type(pt), make_waypoint(pp, id));
                                f.append(&np, am)
                            }
                            1 => {
                                let np = f.create_point(pf_type(pt), make_waypoint(pp, id));
                                f.insert(&np, idx, am)
                            }
                            2 => {
                                let np = f.create_point(pf_type(pt), make_waypoint(pp, id));
                                f.replace(&np, idx, am)
                            }
                            3 => f.remove(idx, am),
                            4 => f.swap(idx, am),
                            5 => f.mutate_tps_to_task_type(),
                            6 => match f.create_start_typed(pf_type(pt), make_waypoint(pp, id)) {
                                Some(sp) => f.append_optional_start(&sp, am),
                                None => false,
                            },
                            8 => {
                                let np = if pt == 0 {
                                    f.create_start(make_waypoint(pp, id))
                                } else if pt == 1 {
                                    f.create_intermediate(make_waypoint(pp, id))
                                } else {
                                    f.create_finish(make_waypoint(pp, id))
                                }
                                .unwrap();
                                f.append(&np, am)
                            }
                            9 => f.check_add_finish(),
                            10 => f.remove_excess_tps_per_task_type(),
                            11 => f.mutate_closed_finish_per_task_type(),
                            12 => {
                                let rr = idx as f64 / 100.0;
                                let np = f.create_point_sized(
                                    pf_type(pt),
                                    make_waypoint(pp, id),
                                    rr,
                                    rr,
                                    rr,
                                );
                                f.append(&np, am)
                            }
                            13 => {
                                let np = f.create_start_oz(
                                    Box::new(SymmetricSectorZone::new(pp, idx as f64 / 100.0)),
                                    make_waypoint(pp, id),
                                );
                                f.append(&np, am)
                            }
                            14 => {
                                if idx < f.task.task_size() {
                                    f.relocate(idx, make_waypoint(pp, id));
                                    true
                                } else {
                                    false
                                }
                            }
                            15 => f.append_optional_start_wp(make_waypoint(pp, id)),
                            16 => match f
                                .create_intermediate_typed(pf_type(pt), make_waypoint(pp, id))
                            {
                                Some(np) => f.append(&np, am),
                                None => false,
                            },
                            17 => match f.create_finish_typed(pf_type(pt), make_waypoint(pp, id)) {
                                Some(np) => f.append(&np, am),
                                None => false,
                            },
                            18 => {
                                f.update_stats_geometry();
                                true
                            }
                            19 => {
                                f.update_geometry();
                                true
                            }
                            _ => {
                                let np = f.create_point(pf_type(pt), make_waypoint(pp, id));
                                f.append_optional_start(&np, am)
                            }
                        };
                    }
                    b(&mut o, ok);
                    fac_state(&mut o, &mut task);
                    fac_extra(&mut o, &mut task);
                }
            }
            _ => {}
        }
        println!("{} {}", cmd, o.join(" "));
    }
}
