// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use basis_core::TimeStamp;
use engine_glide::glide_solvers::glide_result::Validity;
use engine_glide::{AircraftState, GlideResult};
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::ordered::{
    is_fai, FinishConstraints, StartConstraints, TaskFactoryType, TaskPointFactoryType,
};
use engine_task::points::ScoredTaskPointHooks;
use engine_task::route_config::{ReachMode, RouteMode, RoutePolar};
use engine_task::shapes::{
    generate_fai_triangle_area, FAITrianglePointValidator, FAITriangleRules, FAITriangleSettings,
    FAITriangleValidator, OrderedTaskLike, Threshold,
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
use engine_task::points::ScoredTaskPoint as ScoredPoint;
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
        result = result
            .saturating_mul(10)
            .saturating_add((ch - b'0') as u64);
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
        self.wps
            .get(index as usize)
            .map(|wp| wp.id.get())
            .unwrap_or(0)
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
    let oz: Box<dyn ObservationZonePoint> = if kind & 4 != 0
        && (tp_type == TaskPointType::START || tp_type == TaskPointType::FINISH)
    {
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
                let ast = engine_task::ordered::OrderedTaskPoint::new_ast(oz, wp, behaviour, adv_ast);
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
        settings.start_constraints.require_arm = W4_ADV[1].load(std::sync::atomic::Ordering::Relaxed);
        settings.start_constraints.score_exit = W4_ADV[2].load(std::sync::atomic::Ordering::Relaxed);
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
        let prev = if i > 0 { Some(pts[i - 1].clone()) } else { None };
        let next = if i + 1 < n { Some(pts[i + 1].clone()) } else { None };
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
    W4 { pts, st, gset, gp, active, proj: projection }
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
    OtTask { tb, settings, gp, task, n }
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

fn virt_all<T: engine_task::points::task_point::TaskPointExt + engine_glide::glide_solvers::TaskPointLike>(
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
        d(o, t.get_optional_start_point(i).get_location().longitude.native_value());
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
    u(o, engine_task::ordered::task_advance::TaskAdvance::get_state(t.get_task_advance()) as u32);
    if t.task_size() > 0 {
        u(o, t.get_point_search_points(0).len() as u32);
    }
}

// ---- W4B3: Factory-Zustand und TaskManager-Treiberhilfen ----
use engine_task::ordered::abstract_task_factory::{get_oz_size, TaskFactory};
use engine_task::ordered::task_factory::get_type as factory_get_type;
use engine_task::task_manager::TaskManager;
use engine_task::task_events::TaskEvents;
use engine_task::waypoint_source::WaypointSource;
use engine_task::waypoint::WaypointPtr;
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
    fn visit_within_range(&self, _loc: &GeoPoint, _range: f64, _visitor: &mut dyn FnMut(&WaypointPtr)) {}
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
        (QPoint::new(f.x, f.y), p.projection.project_range_integer(range) as u32)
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
    fn visit_within_range(&self, loc: &GeoPoint, range: f64, visitor: &mut dyn FnMut(&WaypointPtr)) {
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
        let norm = |s: &[u8]| -> Vec<u8> { s.iter().copied().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect() };
        let key = norm(&wp.name);
        let found = self.v.borrow().iter().rev().find(|w| norm(&w.name) == key).cloned();
        if let Some(f) = found
            && f.is_close_to(wp.location, 100.0) {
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


#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
#[allow(unused_variables)] // Zuweisungsfolge wie C++ (Treiber/Port 1:1)
#[allow(unused_assignments)] // Zuweisungsfolge wie C++ (Treiber/Port 1:1)
#[allow(clippy::needless_late_init)] // Ablauf wie C++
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
        let cmd_full = cmd;
        // x_<Befehl>: W4-Kette im erweiterten Format (kind mn mx je Punkt)
        let (cmd, xe) = match cmd.strip_prefix("x_") {
            Some(r) => (r, true),
            None => (cmd, false),
        };
        W4_EXT.store(xe, std::sync::atomic::Ordering::Relaxed);
        W4_CONS.store(xe, std::sync::atomic::Ordering::Relaxed);

        match cmd {
            "tasktype" => {
                u(&mut o, a.u() & 0xff);
            }

            "taskfactorytype" => {
                b(&mut o, is_fai(task_factory_type(a.u())));
            }

            "taskpointfactorytype" => {
                let _ = a.u();
                o.push("UNKNOWN".into());
            }

            "route" => {
                let mut r = engine_task::RoutePlannerConfig::default();
                r.set_defaults();
                r.mode = route_mode(a.u());
                r.reach_calc_mode = reach_mode(a.u());
                r.reach_polar_mode = route_polar(a.u());
                r.allow_climb = a.b();
                r.use_ceiling = a.b();
                r.safety_height_terrain = a.n();
                b(&mut o, r.is_terrain_enabled());
                b(&mut o, r.is_airspace_enabled());
                b(&mut o, r.is_reach_enabled());
                b(&mut o, r.is_turning_reach_enabled());
                d(&mut o, r.safety_height_terrain);
            }

            "sectordefaults" => {
                let mut s = SectorDefaults {
                    start_type: TaskPointFactoryType::START_SECTOR,
                    start_radius: 0.0,
                    turnpoint_type: TaskPointFactoryType::AST_CYLINDER,
                    turnpoint_radius: 0.0,
                    finish_type: TaskPointFactoryType::FINISH_SECTOR,
                    finish_radius: 0.0,
                };
                s.set_defaults();
                u(&mut o, s.start_type as u32);
                d(&mut o, s.start_radius);
                u(&mut o, s.turnpoint_type as u32);
                d(&mut o, s.turnpoint_radius);
                u(&mut o, s.finish_type as u32);
                d(&mut o, s.finish_radius);
            }

            "startmargins" => {
                let mut m = TaskStartMargins {
                    max_speed_margin: 0.0,
                    max_height_margin: 0,
                };
                m.set_defaults();
                m.max_speed_margin = a.n();
                m.max_height_margin = a.u();
                d(&mut o, m.max_speed_margin);
                u(&mut o, m.max_height_margin);
            }

            "taskbehaviour" => {
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                tb.auto_mc_mode = auto_mc_mode(a.u());
                tb.auto_mc = a.b();
                tb.optimise_targets_range = a.b();
                tb.optimise_targets_bearing = a.b();
                tb.optimise_targets_margin = (a.n() as u32) as f64;
                tb.risk_gamma = a.n();
                tb.safety_mc = a.n();
                tb.safety_height_arrival = a.n();
                tb.task_type_default = task_factory_type(a.u());
                tb.abort_task_mode = abort_task_mode(a.u());
                tb.route_planner.mode = route_mode(a.u());
                d(&mut o, tb.optimise_targets_margin);
                b(&mut o, tb.auto_mc);
                b(&mut o, tb.optimise_targets_range);
                b(&mut o, tb.optimise_targets_bearing);
                u(&mut o, tb.auto_mc_mode as u32);
                d(&mut o, tb.risk_gamma);
                d(&mut o, tb.safety_mc);
                d(&mut o, tb.safety_height_arrival);
                u(&mut o, tb.task_type_default as u32);
                u(&mut o, tb.abort_task_mode as u32);
                b(&mut o, tb.is_auto_mc_final_glide_enabled());
                b(&mut o, tb.is_auto_mc_cruise_enabled());
                b(&mut o, tb.route_planner.is_terrain_enabled());
            }

            "taskevents" => {
                let _ = a.gp();
                u(&mut o, 6);
            }

            "taskinterface" => {
                let t = a.u() & 0xff;
                u(&mut o, t);
                u(&mut o, 3);
                u(&mut o, 1);
                b(&mut o, false);
                b(&mut o, true);
                b(&mut o, false);
            }

            "visitor" => {
                let _ = a.gp();
                u(&mut o, 1);
            }

            "waypoint" => {
                let loc = a.gp();
                let elev = a.n();
                let has_elev = a.b();
                let id = a.u();
                let wptype = waypoint_type(a.u());
                let flags = a.u();
                let close_flag = a.b();
                let mut wp = Waypoint::new(loc);
                wp.elevation = elev;
                wp.has_elevation = has_elev;
                wp.id.set(id);
                wp.waypoint_type = wptype;
                wp.flags.turn_point = flags & 1 != 0;
                wp.flags.home = flags & 2 != 0;
                wp.flags.start_point = flags & 4 != 0;
                wp.flags.finish_point = flags & 8 != 0;
                wp.flags.watched = flags & 16 != 0;
                let test = GeoPoint::new(
                    Angle::native(loc.longitude.native_value() + 0.01),
                    loc.latitude,
                );
                let other = Waypoint::new(loc);
                other.id.set(id);
                d(&mut o, wp.location.latitude.native_value());
                d(&mut o, wp.location.longitude.native_value());
                d(&mut o, wp.get_elevation_or_zero());
                u(&mut o, wp.id.get());
                b(&mut o, wp.is_landable());
                b(&mut o, wp.is_airport());
                b(&mut o, wp.is_turnpoint());
                b(&mut o, wp.is_startpoint());
                b(&mut o, wp.is_finishpoint());
                b(&mut o, wp.is_close_to(test, if close_flag { 100000.0 } else { 1000.0 }));
                b(&mut o, wp.same_id(&other));
            }

            "boundary" => {
                let center = a.gp();
                let radius = a.n();
                let start = a.a();
                let end = a.a();
                let mut bnd = Boundary::new();
                bnd.generate_arc_excluding(center, radius, start, end);
                boundary(&mut o, &bnd);
            }

            "ozpoint" => {
                let reference = a.gp();
                let other = a.gp();
                let sh = shape(a.u());
                let oz_a = CylinderZone::new_with_shape(sh, true, reference, 10000.0);
                let oz_b = CylinderZone::new_with_shape(sh, true, other, 10000.0);
                u(&mut o, oz_a.shape() as u32);
                p(&mut o, oz_a.get_reference());
                d(&mut o, oz_a.distance_to(other));
                b(&mut o, oz_a.equals(&oz_b));
            }

            "cylinder" => {
                let center = a.gp();
                let radius = a.n();
                let test = a.gp();
                let oz = CylinderZone::new(center, radius);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_radius());
                b(&mut o, oz.is_in_sector(test));
                b(&mut o, oz.can_start_through_top());
                b(&mut o, oz.transition_constraint(test, center));
                d(&mut o, oz.score_adjustment());
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                let clone = oz.clone_with_reference(test);
                p(&mut o, clone.get_reference());
                d(&mut o, clone.distance_to(center));
                b(&mut o, oz.equals(&*clone));
                rp(&mut o, &oz, oz.get_radius());
            }

            "matcylinder" => {
                let center = a.gp();
                let test = a.gp();
                let oz = CylinderZone::create_mat_cylinder_zone(center);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_radius());
                b(&mut o, oz.is_in_sector(test));
                d(&mut o, oz.score_adjustment());
                rp(&mut o, &*oz, oz.get_radius());
            }

            "sector" => {
                let center = a.gp();
                let radius = a.n();
                let start = a.a();
                let end = a.a();
                let test = a.gp();
                let mut oz = SectorZone::new(center, radius, start, end);
                oz.update_sector();
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_start_radial().native_value());
                d(&mut o, oz.get_end_radial().native_value());
                p(&mut o, oz.get_sector_start());
                p(&mut o, oz.get_sector_end());
                b(&mut o, oz.is_in_sector(test));
                d(&mut o, oz.score_adjustment());
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                let clone = oz.clone_with_reference(test);
                b(&mut o, oz.equals(&*clone));
                rp(&mut o, &oz, oz.get_radius());
            }

            "annular" => {
                let center = a.gp();
                let outer = a.n();
                let start = a.a();
                let end = a.a();
                let inner = a.n();
                let test = a.gp();
                let oz = AnnularSectorZone::new(center, outer, start, end, inner);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_inner_radius());
                d(&mut o, oz.get_radius());
                b(&mut o, oz.is_in_sector(test));
                d(&mut o, oz.score_adjustment());
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                let clone = oz.clone_with_reference(test);
                b(&mut o, oz.equals(&*clone));
                // w18: Winkel-Zugriffe
                d(&mut o, oz.get_start_radial().native_value());
                d(&mut o, oz.get_end_radial().native_value());
                let mut oz = oz;
                oz.set_start_radial(end);
                oz.set_end_radial(start);
                d(&mut o, oz.get_start_radial().native_value());
                d(&mut o, oz.get_end_radial().native_value());
                b(&mut o, oz.is_in_sector(test));
                rp(&mut o, &oz, oz.get_radius());
            }

            "symmetric" => {
                let center = a.gp();
                let radius = a.n();
                let angle = a.a();
                let legs = a.u();
                let prev = a.gp();
                let next = a.gp();
                let test = a.gp();
                let mut oz = SymmetricSectorZone::new(center, radius);
                oz.set_sector_angle(angle);
                let p_leg = if legs == 1 || legs == 2 {
                    Some(prev)
                } else {
                    None
                };
                let n_leg = if legs == 2 || legs == 3 {
                    Some(next)
                } else {
                    None
                };
                oz.set_legs(p_leg, n_leg);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_start_radial().native_value());
                d(&mut o, oz.get_end_radial().native_value());
                d(&mut o, oz.get_sector_angle().native_value());
                p(&mut o, oz.get_sector_start());
                p(&mut o, oz.get_sector_end());
                b(&mut o, oz.is_in_sector(test));
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                let clone = oz.clone_with_reference(test);
                b(&mut o, oz.equals(&*clone));
                rp(&mut o, &oz, oz.get_radius());
            }

            "faisector" => {
                let center = a.gp();
                let turnpoint = a.b();
                let test = a.gp();
                let oz = SymmetricSectorZone::create_fai_sector_zone(center, turnpoint);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_radius());
                b(&mut o, oz.is_in_sector(test));
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                rp(&mut o, &*oz, oz.get_radius());
            }

            "bgastart" => {
                let center = a.gp();
                let test = a.gp();
                let oz = SymmetricSectorZone::create_bga_start_sector_zone(center);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_radius());
                b(&mut o, oz.is_in_sector(test));
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                rp(&mut o, &*oz, oz.get_radius());
            }

            "keyhole" => {
                let center = a.gp();
                let radius = a.n();
                let angle = a.a();
                let factory = a.stoul();
                let test = a.gp();
                let oz: Box<dyn ObservationZonePoint> = match factory {
                    0 => Box::new(KeyholeZone::new(
                        Shape::CUSTOM_KEYHOLE,
                        true,
                        true,
                        center,
                        radius,
                        angle,
                    )),
                    1 => KeyholeZone::create_custom_keyhole_zone(center, radius, angle),
                    2 => KeyholeZone::create_daec_keyhole_zone(center),
                    3 => KeyholeZone::create_bga_fixed_course_zone(center),
                    _ => KeyholeZone::create_bga_enhanced_option_zone(center),
                };
                u(&mut o, oz.shape() as u32);
                let keyhole = oz
                    .as_any()
                    .downcast_ref::<KeyholeZone>()
                    .unwrap();
                d(&mut o, keyhole.get_inner_radius());
                let cylinder = oz
                    .as_any()
                    .downcast_ref::<CylinderZone>();
                if let Some(cylinder) = cylinder {
                    d(&mut o, cylinder.get_radius());
                } else {
                    d(&mut o, keyhole.get_radius());
                }
                b(&mut o, oz.is_in_sector(test));
                d(&mut o, oz.score_adjustment());
                let bnd = oz.get_boundary();
                // KeyholeZone never calls update_sector(): the last two entries
                // (sector start/end) are uninitialised in C++; skip them.
                let n = bnd.len().saturating_sub(2);
                u(&mut o, n as u32);
                for point in bnd.iter().take(n) {
                    p(&mut o, *point);
                }
                // w18: Winkel-Zugriffe
                d(&mut o, keyhole.get_sector_angle().native_value());
                d(&mut o, keyhole.get_start_radial().native_value());
                d(&mut o, keyhole.get_end_radial().native_value());
            }

            "line" => {
                let center = a.gp();
                let length = a.n();
                let test = a.gp();
                let oz = LineSectorZone::new(center, length);
                u(&mut o, oz.shape() as u32);
                d(&mut o, oz.get_length());
                b(&mut o, oz.is_in_sector(test));
                b(&mut o, oz.transition_constraint(test, center));
                d(&mut o, oz.score_adjustment());
                let bnd = oz.get_boundary();
                boundary(&mut o, &bnd);
                rp(&mut o, &oz, oz.get_length() / 2.0);
            }

            "ozmore" => {
                let k = a.u();
                let center = a.gp();
                let radius = a.n();
                let a1 = a.a();
                let a2 = a.a();
                let inner = a.n();
                let newr = a.n();
                let test = a.gp();
                let test2 = a.gp();
                let zs: Vec<Box<dyn ObservationZonePoint>>;
                let mut rad = [[0.0f64; 2]; 3];
                if k == 0 {
                    let x1 = CylinderZone::new(center, radius);
                    let mut x2 = CylinderZone::new(center, radius);
                    x2.set_radius(newr);
                    let x3 = CylinderZone::new(center, 10000.0);
                    rad[0][0] = x1.get_radius();
                    rad[1][0] = x2.get_radius();
                    rad[2][0] = x3.get_radius();
                    zs = vec![Box::new(x1), Box::new(x2), Box::new(x3)];
                } else if k == 1 {
                    let x1 = SectorZone::new(center, radius, a1, a2);
                    let mut x2 = SectorZone::new(center, radius, a1, a2);
                    x2.set_radius(newr);
                    let x3 = SectorZone::new(center, 10000.0, Angle::zero(), Angle::full_circle());
                    rad[0][0] = x1.get_radius();
                    rad[1][0] = x2.get_radius();
                    rad[2][0] = x3.get_radius();
                    zs = vec![Box::new(x1), Box::new(x2), Box::new(x3)];
                } else if k == 2 {
                    let x1 = AnnularSectorZone::new(center, radius, a1, a2, inner);
                    let mut x2 = AnnularSectorZone::new(center, radius, a1, a2, inner);
                    x2.set_radius(newr);
                    if inner > 0.0 {
                        x2.set_inner_radius(newr * 1.5);
                    } else {
                        x2.set_inner_radius(newr * 0.5);
                    }
                    let x3 = AnnularSectorZone::new_default(center);
                    rad[0] = [x1.get_radius(), x1.get_inner_radius()];
                    rad[1] = [x2.get_radius(), x2.get_inner_radius()];
                    rad[2] = [x3.get_radius(), x3.get_inner_radius()];
                    zs = vec![Box::new(x1), Box::new(x2), Box::new(x3)];
                } else if k == 3 {
                    let mut x1 = SymmetricSectorZone::new(center, radius);
                    x1.set_sector_angle(a1);
                    let mut x2 = SymmetricSectorZone::new(center, radius);
                    x2.set_sector_angle(a1);
                    x2.set_radius(newr);
                    let x3 = SymmetricSectorZone::new(center, 10000.0);
                    rad[0] = [x1.get_radius(), x1.get_sector_angle().native_value()];
                    rad[1] = [x2.get_radius(), x2.get_sector_angle().native_value()];
                    rad[2] = [x3.get_radius(), x3.get_sector_angle().native_value()];
                    zs = vec![Box::new(x1), Box::new(x2), Box::new(x3)];
                } else if k == 4 {
                    let x1 = KeyholeZone::create_custom_keyhole_zone(center, radius, a1);
                    let mut x2 = KeyholeZone::create_custom_keyhole_zone(center, radius, a1);
                    x2.set_inner_radius(newr);
                    let x3 = KeyholeZone::create_daec_keyhole_zone(center);
                    rad[0] = [x1.get_radius(), x1.get_inner_radius()];
                    rad[1] = [x2.get_radius(), x2.get_inner_radius()];
                    rad[2] = [x3.get_radius(), x3.get_inner_radius()];
                    zs = vec![x1, x2, x3];
                } else {
                    let x1 = LineSectorZone::new(center, radius);
                    let mut x2 = LineSectorZone::new(center, radius);
                    x2.set_length(newr);
                    let x3 = LineSectorZone::new_default(center);
                    rad[0][0] = x1.get_length();
                    rad[1][0] = x2.get_length();
                    rad[2][0] = x3.get_length();
                    zs = vec![Box::new(x1), Box::new(x2), Box::new(x3)];
                }
                for i in 0..3 {
                    let z = &*zs[i];
                    u(&mut o, z.shape() as u32);
                    d(&mut o, rad[i][0]);
                    d(&mut o, rad[i][1]);
                    b(&mut o, z.can_start_through_top());
                    b(&mut o, z.transition_constraint(test, test2));
                    b(&mut o, z.transition_constraint(test2, test));
                    b(&mut o, z.is_in_sector(test));
                    p(&mut o, z.get_reference());
                    d(&mut o, z.distance_to(test2));
                    let cl = z.clone_with_reference(test2);
                    b(&mut o, z.equals(&*cl));
                    b(&mut o, cl.equals(z));
                    b(&mut o, z.equals(&*zs[(i + 1) % 3]));
                    b(&mut o, z.equals(&*zs[(i + 2) % 3]));
                    if k != 4 {
                        let bnd = z.get_boundary();
                        boundary(&mut o, &bnd);
                    }
                    rp(&mut o, z, if rad[i][0] > 0.0 { rad[i][0] } else { 1000.0 });
                }
                u(&mut o, 0);
            }

            "ozclient" => {
                let center = a.gp();
                let radius = a.n();
                let test = a.gp();
                let prev = a.gp();
                let next = a.gp();
                let mut sector = SectorZone::new(center, radius, Angle::zero(), Angle::full_circle());
                sector.update_sector();
                let mut client = ObservationZoneClient::new(Box::new(sector));
                let prev_tp = TaskPoint::new(TaskPointType::AST, prev);
                let next_tp = TaskPoint::new(TaskPointType::AST, next);
                client.set_legs(Some(&prev_tp), Some(&next_tp));
                let cylinder = client
                    .get_observation_zone()
                    .as_any()
                    .downcast_ref::<SectorZone>()
                    .unwrap();
                u(&mut o, client.get_observation_zone().shape() as u32);
                d(&mut o, cylinder.get_radius());
                b(&mut o, client.is_in_sector(test));
                b(&mut o, client.can_start_through_top());
                b(&mut o, client.transition_constraint(test, center));
                d(&mut o, client.score_adjustment());
                let bnd = client.get_boundary();
                boundary(&mut o, &bnd);
                d(&mut o, cylinder.get_start_radial().native_value());
                d(&mut o, cylinder.get_end_radial().native_value());
            }

            "faisettings" => {
                let given_u = a.u();
                let mut s = FAITriangleSettings::default();
                s.set_defaults();
                u(&mut o, s.threshold as u32);
                u(&mut o, given_u);
                s.threshold = threshold(given_u);
                d(&mut o, s.get_threshold());
            }

            "fairules" => {
                let d1 = a.n();
                let d2 = a.n();
                let d3 = a.n();
                let threshold_u = a.u();
                let aa = a.u();
                let bb = a.u();
                let cc = a.u();
                let p1 = a.gp();
                let p2 = a.gp();
                let p3 = a.gp();
                let s = FAITriangleSettings {
                    threshold: threshold(threshold_u),
                };
                b(&mut o, FAITriangleRules::check_small_triangle(d1, d2, d3));
                b(&mut o, FAITriangleRules::check_large_triangle(d1, d2, d3));
                b(&mut o, FAITriangleRules::check_small_triangle_unsigned(aa, bb, cc));
                b(&mut o, FAITriangleRules::check_large_triangle_unsigned(aa, bb, cc));
                b(&mut o, FAITriangleRules::test_distances(d1, d2, d3, &s));
                b(&mut o, FAITriangleRules::test_distances_geo(&p1, &p2, &p3, &s));
            }

            "faiarea" => {
                let p1 = a.gp();
                let p2 = a.gp();
                let reverse = a.b();
                let threshold_u = a.u();
                let s = FAITriangleSettings {
                    threshold: threshold(threshold_u),
                };
                let mut pts = Vec::new();
                generate_fai_triangle_area(&mut pts, p1, p2, reverse, &s);
                u(&mut o, pts.len() as u32);
                for point in pts {
                    p(&mut o, point);
                }
            }

            "faivalidator" => {
                let unique = a.b();
                let size = a.u();
                let d1 = a.n();
                let d2 = a.n();
                let d3 = a.n();
                let threshold_u = a.u();
                let ids = [a.u(), a.u(), a.u(), a.u()];
                let start = GeoPoint::zero();
                let mut locs = vec![start];
                for dist in [d1, d2, d3] {
                    let next = GeoVector::new(dist, Angle::zero()).end_point(locs.last().unwrap());
                    locs.push(next);
                }
                let wps = make_waypoints(&locs, &ids, unique);
                let settings = OrderedTaskSettings {
                    fai_triangle: FAITriangleSettings {
                        threshold: threshold(threshold_u),
                    },
                    ..OrderedTaskSettings::default()
                };
                let task = TestTask {
                    wps,
                    size: size.min(4),
                    settings,
                };
                b(&mut o, FAITriangleValidator::validate(&task));
            }

            "faipointvalidator" => {
                let unique = a.b();
                let size = a.u();
                let index = a.u();
                let _ = a.n();
                let _ = a.n();
                let _ = a.n();
                let threshold_u = a.u();
                let ids = [a.u(), a.u(), a.u(), a.u()];
                let locs = [a.gp(), a.gp(), a.gp(), a.gp()];
                let candidate = a.gp();
                let cand_id = a.u();
                let right = a.b();
                let wps = make_waypoints(&locs, &ids, unique);
                // cova7: wie die C++-Referenz mit einer echten OrderedTask (OrderedTaskLike-Impl der Engine)
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                let mut task = OrderedTask::new(&tb);
                task.set_factory(TaskFactoryType::FAI_TRIANGLE);
                let mut settings = OrderedTaskSettings::default();
                settings.set_defaults();
                settings.fai_triangle.threshold = threshold(threshold_u);
                task.set_ordered_task_settings(&settings);
                {
                    let mut factory = TaskFactory::new(&mut task);
                    let sz = size as usize;
                    for i in 0..sz.min(wps.len()) {
                        let tp = if i == 0 {
                            factory.create_start(wps[i].clone())
                        } else if i + 1 == sz {
                            factory.create_finish(wps[i].clone())
                        } else {
                            factory.create_intermediate(wps[i].clone())
                        };
                        if let Some(tp) = tp {
                            factory.append(&tp, false);
                        }
                    }
                }
                task.update_geometry();
                // cova7: index >= 100 steht fuer "keine Aufgabe" (C++: Zeiger nullptr), Index = index - 100
                let validator = if index >= 100 {
                    FAITrianglePointValidator::new(None, index - 100)
                } else {
                    FAITrianglePointValidator::new(Some(&task), index)
                };
                let wp = make_waypoint(candidate, cand_id);
                b(&mut o, validator.is_fai_triangle_point(&wp, right));
            }

            "diststat" => {
                let mut s = DistanceStat::default();
                s.reset();
                b(&mut o, s.is_defined());
                s.set_distance(a.n());
                d(&mut o, s.get_distance());
                b(&mut o, s.is_defined());
            }

            "diststatcomputer" => {
                let dist = a.n();
                let time = a.n();
                let stamp = a.n();
                let mut s = DistanceStat::default();
                s.reset();
                s.set_distance(dist);
                let mut c = DistanceStatComputer::new(true);
                c.calc_speed(&mut s, time);
                c.calc_incremental_speed(&mut s, TimeStamp::new(stamp));
                d(&mut o, s.get_speed());
                d(&mut o, s.get_speed_incremental());
            }

            "incspeed" => {
                let mut c = IncrementalSpeedComputer::new(true);
                let mut s = DistanceStat::default();
                s.reset();
                for _ in 0..3 {
                    s.set_distance(a.n());
                    let stamp = TimeStamp::new(a.n());
                    c.compute(&mut s, stamp);
                    d(&mut o, s.get_speed_incremental());
                }
                c.reset(&mut s);
            }

            "incspeed2" => {
                let pos = a.b();
                let n = a.u();
                let mut c = IncrementalSpeedComputer::new(pos);
                let mut s = DistanceStat::default();
                s.reset();
                c.reset(&mut s);
                for _ in 0..n {
                    let dd = a.n();
                    let tt = a.n();
                    if dd < 0.0 {
                        s.reset();
                    } else {
                        s.set_distance(dd);
                    }
                    c.compute(&mut s, TimeStamp::new(tt));
                    d(&mut o, if s.is_defined() { s.get_speed_incremental() } else { -1.0 });
                }
                c.reset(&mut s);
            }

            "elementstat" => {
                let loc = a.gp();
                let ts = a.n();
                let alt_diff = a.n();
                let ok = a.b();
                let mut e = ElementStat::default();
                e.reset();
                e.location_remaining = loc;
                e.solution_remaining = glide_result(ok, alt_diff, alt_diff);
                e.set_times(0.0, TimeStamp::new(ts), TimeStamp::new(ts));
                d(&mut o, e.time_started.value);
                d(&mut o, e.time_elapsed);
                d(&mut o, e.time_remaining_now);
                d(&mut o, e.time_remaining_start);
                d(&mut o, e.time_planned);
                b(&mut o, e.is_achievable());
                b(&mut o, e.remaining.is_defined());
                b(&mut o, e.planned.is_defined());
            }

            "elementstatcomputer" => {
                let d0 = a.n();
                let t0 = a.n();
                let d1 = a.n();
                let t1 = a.n();
                let alt_diff = a.n();
                let ok = a.b();
                let mut e = ElementStat::default();
                e.reset();
                e.solution_remaining = glide_result(ok, alt_diff, alt_diff);
                e.travelled.set_distance(d0);
                e.time_elapsed = t0;
                let mut c = ElementStatComputer::new();
                c.reset(&mut e);
                c.calc_speeds(&mut e, TimeStamp::new(t0));
                d(&mut o, e.travelled.get_speed());
                e.travelled.set_distance(d1);
                e.time_elapsed = t1;
                c.calc_speeds(&mut e, TimeStamp::new(t1));
                d(&mut o, e.travelled.get_speed());
                d(&mut o, e.travelled.get_speed_incremental());
            }

            "startstats" => {
                let time = a.n();
                let alt = a.n();
                let speed = a.n();
                let mut s = StartStats::default();
                s.reset();
                b(&mut o, s.has_started());
                let mut ac = AircraftState::blank();
                ac.time = TimeStamp::new(time);
                ac.altitude = alt;
                ac.ground_speed = speed;
                s.set_started(&ac);
                d(&mut o, s.time.value);
                d(&mut o, s.altitude);
                d(&mut o, s.ground_speed);
                b(&mut o, s.has_started());
            }

            "taskstats" => {
                let mode = a.u();
                let automc = a.b();
                let ok_mc0 = a.b();
                let ok_rem = a.b();
                let diff_mc0 = a.n();
                let diff_rem = a.n();
                let elapsed = a.n();
                let mut s = TaskStats::default();
                s.reset();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                tb.auto_mc = automc;
                tb.auto_mc_mode = auto_mc_mode(mode);
                s.total.solution_mc0 = glide_result(ok_mc0, diff_mc0, 0.0);
                s.total.solution_remaining = glide_result(ok_rem, diff_rem, 0.0);
                s.total.time_elapsed = elapsed;
                let changed = s.calc_flight_mode(&tb);
                b(&mut o, changed);
                b(&mut o, s.flight_mode_final_glide);
                d(&mut o, s.get_estimated_total_time());
            }

            "tasksummary" => {
                let mut s = TaskSummary::default();
                s.clear();
                for _ in 0..36 {
                    s.append(TaskSummaryPoint {
                        d_planned: a.n(),
                        p: 0.0,
                        achieved: false,
                    });
                }
                let d_remaining = a.n();
                let d_planned_update = a.n();
                s.update(d_remaining, d_planned_update);
                d(&mut o, s.p_remaining);
                u(&mut o, s.active);
                u(&mut o, s.pts.len() as u32);
                for point in s.pts.iter() {
                    d(&mut o, point.p);
                }
            }

            "taskvario" => {
                let mut v = TaskVario::default();
                v.reset();
                d(&mut o, v.get_value());
            }

            "windowstats" => {
                let mut s = WindowStats::default();
                s.reset();
                b(&mut o, s.is_defined());
            }

            "commonstats" => {
                let mut s = engine_task::stats::CommonStats::default();
                s.reset();
                s.reset_task();
                b(&mut o, s.landable_reachable);
                d(&mut o, s.aat_time_remaining);
                d(&mut o, s.aat_speed_target);
                d(&mut o, s.aat_speed_max);
                d(&mut o, s.aat_speed_min);
                u(&mut o, s.task_type as u32);
                b(&mut o, s.active_has_next);
                b(&mut o, s.active_has_previous);
                b(&mut o, s.next_is_last);
                b(&mut o, s.previous_is_first);
                d(&mut o, s.v_block);
                d(&mut o, s.v_dolphin);
                d(&mut o, s.current_risk_mc);
                d(&mut o, s.height_min_working);
                d(&mut o, s.height_max_working);
                d(&mut o, s.height_fraction_working);
                d(&mut o, s.vario_scale_positive);
                d(&mut o, s.vario_scale_negative);
            }

            "taskvariocomputer" => {
                let mut v = TaskVario::default();
                v.reset();
                let mut c = TaskVarioComputer::new();
                for i in 0..3 {
                    let r = glide_result(true, a.n(), 0.0);
                    c.update(&mut v, &r);
                    d(&mut o, v.get_value());
                    if i == 2 {
                        c.reset(&mut v, &r);
                    }
                }
            }

            "windowstatscomputer" => {
                let mut times = [0.0; 5];
                let mut distances = [0.0; 5];
                for i in 0..5 {
                    times[i] = a.n();
                    distances[i] = a.n();
                }
                let valid = a.b();
                let started = a.b();
                let finished = a.b();
                let mut c = WindowStatsComputer::new();
                c.reset();
                let mut ts = TaskStats::default();
                ts.reset();
                ts.task_valid = valid;
                ts.task_finished = finished;
                if started {
                    let mut ac = AircraftState::blank();
                    ac.time = TimeStamp::new(times[0]);
                    ts.start.set_started(&ac);
                }
                let mut stats = WindowStats::default();
                stats.reset();
                for i in 0..5 {
                    ts.total.travelled.set_distance(distances[i]);
                    c.compute(TimeStamp::new(times[i]), &ts, &mut stats);
                }
                b(&mut o, stats.is_defined());
                d(&mut o, stats.duration);
                d(&mut o, stats.distance);
                d(&mut o, stats.speed);
            }

            "taskstatscomputer" => {
                let mut times = [0.0; 5];
                let mut distances = [0.0; 5];
                for i in 0..5 {
                    times[i] = a.n();
                    distances[i] = a.n();
                }
                let valid = a.b();
                let started = a.b();
                let finished = a.b();
                let mut ts = TaskStats::default();
                ts.reset();
                ts.task_valid = valid;
                ts.task_finished = finished;
                if started {
                    let mut ac = AircraftState::blank();
                    ac.time = TimeStamp::new(times[0]);
                    ts.start.set_started(&ac);
                }
                let mut c = TaskStatsComputer::new();
                c.reset(&mut ts);
                for i in 0..5 {
                    ts.total.travelled.set_distance(distances[i]);
                    c.compute_window(TimeStamp::new(times[i]), &mut ts);
                }
                d(&mut o, 0.0);
                d(&mut o, 0.0);
                b(&mut o, ts.last_hour.is_defined());
                d(&mut o, ts.last_hour.duration);
                d(&mut o, ts.last_hour.distance);
                d(&mut o, ts.last_hour.speed);
            }

            "taskpoint" => {
                let tp_type = task_point_type(a.u());
                let loc = a.gp();
                let reference = a.gp();
                let tp = TaskPoint::new(tp_type, loc);
                let remaining = tp.get_vector_remaining(&reference);
                let next = tp.get_next_leg_vector();
                u(&mut o, tp_type as u32);
                b(&mut o, tp.is_intermediate_point());
                b(&mut o, tp.has_target());
                d(&mut o, tp.get_location().latitude.native_value());
                d(&mut o, tp.get_location().longitude.native_value());
                d(&mut o, tp.get_location_remaining().latitude.native_value());
                d(&mut o, tp.get_location_remaining().longitude.native_value());
                v(&mut o, remaining);
                v(&mut o, next);
                d(&mut o, tp.distance(&reference));
                virt_all(&mut o, &tp, reference);
            }

            "taskwaypoint" => {
                let tp_type = task_point_type(a.u());
                let loc = a.gp();
                let elev = a.n();
                let has_elev = a.b();
                let id = a.u();
                let mut wp = Waypoint::new(loc);
                wp.elevation = elev;
                wp.has_elevation = has_elev;
                wp.id.set(id);
                let tp = TaskWaypoint::new(tp_type, Rc::new(wp));
                u(&mut o, tp.get_type() as u32);
                d(&mut o, tp.get_waypoint().location.latitude.native_value());
                d(&mut o, tp.get_waypoint().location.longitude.native_value());
                d(&mut o, tp.get_elevation());
                u(&mut o, tp.get_waypoint().id.get());
                b(&mut o, tp.is_intermediate_point());
                b(&mut o, tp.has_target());
                virt_all(&mut o, &tp, loc);
            }

            "sampled" => {
                let loc = a.gp();
                let scored = a.b();
                let radius = a.n();
                let center = a.gp();
                let sample = a.gp();
                let mut sp = SampledTaskPoint::new(loc, scored);
                b(&mut o, sp.is_boundary_scored());
                b(&mut o, sp.has_sampled());
                let oz = CylinderZone::new(center, radius);
                let projection = FlatProjection::new(center);
                sp.update_oz(&projection, &oz.get_boundary());
                let mut state = AircraftState::blank();
                state.location = sample;
                sp.add_inside_sample(&state, &projection);
                sp.set_search_max_total(&SearchPoint::new(sample));
                p(&mut o, sp.get_location());
                p(&mut o, sp.get_location_min());
                p(&mut o, sp.get_location_max());
                p(&mut o, sp.get_location_max_total());
                u(&mut o, sp.get_boundary_points().len() as u32);
                u(&mut o, sp.get_nominal_points().len() as u32);
                u(&mut o, sp.get_sampled_points().len() as u32);
                u(&mut o, sp.get_search_points().len() as u32);
            }

            "scored" => {
                let loc = a.gp();
                let scored = a.b();
                let now_t = a.n();
                let last_t = a.n();
                let now = a.gp();
                let last = a.gp();
                let mut tp = ScoredPoint::new_with_hooks(
                    loc,
                    scored,
                    Rc::new(AlwaysHooks),
                );
                let projection = FlatProjection::new(loc);
                let bnd = CylinderZone::new(loc, 1000.0).get_boundary();
                tp.update_oz(&projection, &bnd);
                let mut now_state = AircraftState::blank();
                now_state.time = TimeStamp::new(now_t);
                now_state.location = now;
                let mut last_state = AircraftState::blank();
                last_state.time = TimeStamp::new(last_t);
                last_state.location = last;
                tp.transition_enter(&now_state, &last_state);
                tp.transition_exit(&now_state, &last_state, &projection);
                b(&mut o, tp.has_entered());
                b(&mut o, tp.has_exited());
                p(&mut o, tp.get_scored_state().location);
                p(&mut o, tp.get_location_travelled());
                p(&mut o, ScoredTaskPoint::get_location_remaining(&tp));
                p(&mut o, tp.get_entered_state().location);
                p(&mut o, tp.get_exited_state().location);
                d(&mut o, tp.get_entered_state().time.value);
                d(&mut o, tp.get_exited_state().time.value);
            }

            "taskleg" => {
                let p0 = a.gp();
                let p1 = a.gp();
                let p2 = a.gp();
                let radius = a.n();
                let s0 = a.u();
                let s1 = a.u();
                let s2 = a.u();
                let reference = a.gp();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                let aa = leg_point(p0, radius, 1, TaskPointType::START, &tb);
                let bb = leg_point(p1, radius, 2, TaskPointType::AST, &tb);
                let cc = leg_point(p2, radius, 3, TaskPointType::FINISH, &tb);
                aa.set_neighbours(None, Some(bb.clone()));
                bb.set_neighbours(Some(aa.clone()), Some(cc.clone()));
                cc.set_neighbours(Some(bb.clone()), None);
                let projection = FlatProjection::new(p0);
                aa.update_oz_from_observation_zone(&projection);
                bb.update_oz_from_observation_zone(&projection);
                cc.update_oz_from_observation_zone(&projection);
                let active = if s1 == 1 {
                    bb.as_ref()
                } else if s2 == 1 {
                    cc.as_ref()
                } else {
                    aa.as_ref()
                };
                let _ = s0;
                aa.set_search_max_total(&SearchPoint::new(p0));
                bb.set_search_max_total(&SearchPoint::new(p1));
                cc.set_search_max_total(&SearchPoint::new(p2));
                aa.scan_active(active);
                d(&mut o, aa.scan_distance_nominal());
                d(&mut o, aa.scan_distance_planned());
                d(&mut o, aa.scan_distance_max_total());
                d(&mut o, aa.scan_distance_max());
                d(&mut o, aa.scan_distance_min());
                d(&mut o, aa.scan_distance_remaining(&reference));
                d(&mut o, aa.scan_distance_scored(&reference));
                d(&mut o, aa.scan_distance_travelled(&reference));
                v(&mut o, GeoVector::zero());
                v(&mut o, aa.get_vector_planned());
                v(&mut o, aa.get_vector_travelled());
                v(&mut o, aa.get_vector_remaining(&reference));
                virt_all(&mut o, aa.as_ref(), reference);
            }

            "orderedpoint" => {
                let loc = a.gp();
                let radius = a.n();
                let prev = a.gp();
                let next = a.gp();
                let state = a.u();
                let entered = a.b();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                let aa = leg_point(prev, radius, 1, TaskPointType::START, &tb);
                let bb = leg_point(loc, radius, 2, TaskPointType::AST, &tb);
                let cc = leg_point(next, radius, 3, TaskPointType::FINISH, &tb);
                aa.set_neighbours(None, Some(bb.clone()));
                bb.set_neighbours(Some(aa.clone()), Some(cc.clone()));
                cc.set_neighbours(Some(bb.clone()), None);
                let projection = FlatProjection::new(loc);
                aa.update_oz_from_observation_zone(&projection);
                bb.update_oz_from_observation_zone(&projection);
                cc.update_oz_from_observation_zone(&projection);
                let active = if state == 0 {
                    cc.as_ref()
                } else if state == 2 {
                    aa.as_ref()
                } else {
                    bb.as_ref()
                };
                aa.scan_active(active);
                if entered {
                    let mut now_state = AircraftState::blank();
                    now_state.time = TimeStamp::new(1.0);
                    now_state.location = loc;
                    let mut last_state = AircraftState::blank();
                    last_state.location = GeoPoint::new(
                        Angle::native(loc.longitude.native_value() + 1.0),
                        loc.latitude,
                    );
                    let _ = bb.transition_enter(&now_state, &last_state);
                }
                bb.scan_distance_planned();
                bb.scan_distance_travelled(&loc);
                u(&mut o, bb.get_active_state() as u32);
                b(&mut o, bb.is_past());
                b(&mut o, bb.is_current());
                b(&mut o, bb.is_future());
                d(&mut o, bb.get_location().latitude.native_value());
                d(&mut o, bb.get_location().longitude.native_value());
                d(&mut o, bb.elevation());
                d(&mut o, bb.score_adjustment());
                v(&mut o, bb.get_vector_planned());
                v(&mut o, bb.get_vector_travelled());
                let mut ac = AircraftState::blank();
                ac.location = loc;
                b(&mut o, bb.is_in_sector(&ac));
                b(&mut o, bb.has_entered());
            }

            "startconstraints" => {
                let max_speed = a.n();
                let max_height = a.u();
                let reference = altitude_reference(a.u());
                let fai = a.b();
                let speed = a.n();
                let alt = a.n();
                let elev = a.n();
                let margin_speed = a.n();
                let margin_height = a.u();
                let mut c = StartConstraints::default_values();
                c.max_speed = max_speed;
                c.max_height = max_height;
                c.max_height_ref = reference;
                c.fai_finish = fai;
                let mut m = TaskStartMargins {
                    max_speed_margin: 0.0,
                    max_height_margin: 0,
                };
                m.set_defaults();
                m.max_speed_margin = margin_speed;
                m.max_height_margin = margin_height;
                let mut ac = AircraftState::blank();
                ac.altitude = alt;
                b(&mut o, c.check_speed(speed, None));
                b(&mut o, c.check_speed(speed, Some(&m)));
                b(&mut o, c.check_height(&ac, elev, None));
                b(&mut o, c.check_height(&ac, elev, Some(&m)));
            }

            "finishconstraints" => {
                let min_height = a.u();
                let reference = altitude_reference(a.u());
                let alt = a.n();
                let elev = a.n();
                let mut c = FinishConstraints::default_values();
                c.min_height = min_height;
                c.min_height_ref = reference;
                let mut ac = AircraftState::blank();
                ac.altitude = alt;
                b(&mut o, c.check_height(&ac, elev));
            }

            "orderedsettings" => {
                let mut s = OrderedTaskSettings::default();
                s.set_defaults();
                d(&mut o, s.aat_min_time);
                d(&mut o, s.start_constraints.max_speed);
                u(&mut o, s.start_constraints.max_height);
                u(&mut o, s.start_constraints.max_height_ref as u32);
                b(&mut o, s.start_constraints.require_arm);
                b(&mut o, s.start_constraints.score_exit);
                b(&mut o, s.start_constraints.fai_finish);
                u(&mut o, s.finish_constraints.min_height);
                u(&mut o, s.finish_constraints.min_height_ref as u32);
                b(&mut o, s.finish_constraints.fai_finish);
                u(&mut o, s.fai_triangle.threshold as u32);
            }

            // W4B1-BEFEHLE
            "tmcrem" => {
                let incl = a.b();
                let sink = a.n();
                let t = w4_read(&mut a, &mut o);
                let mut tm = engine_task::solvers::TaskMacCreadyRemaining::new(
                    &t.pts, t.active, &t.gset, &t.gp, incl,
                );
                for s in &t.st {
                    let r = tm.glide_solution(s);
                    gr(&mut o, &r);
                    gr(&mut o, tm.get_active_solution());
                    let r2 = tm.glide_sink(s, sink);
                    gr(&mut o, &r2);
                }
            }

            // W4C-BEFEHLE (AAT-Ziele, Isolinien, Zielloeser)
            "w4c_tmcrem" => {
                let incl = a.b();
                let np = a.u() as usize;
                let mut prs: Vec<(f64, bool)> = Vec::new();
                for _ in 0..np {
                    let pv = a.n();
                    let f = a.b();
                    prs.push((pv, f));
                }
                let t = w4_read_x(&mut a, &mut o, true);
                let mut tm = engine_task::solvers::TaskMacCreadyRemaining::new(
                    &t.pts, t.active, &t.gset, &t.gp, incl,
                );
                b(&mut o, tm.has_targets());
                tm.target_save();
                for (pv, f) in &prs {
                    tm.set_range(*pv, *f);
                    t.pts[0].scan_distance_remaining(&t.pts[0].get_location());
                    b(&mut o, tm.has_targets());
                    w4c_targets(&mut o, &t);
                    if !t.st.is_empty() {
                        let r = tm.glide_solution(&t.st[0]);
                        gr(&mut o, &r);
                    }
                }
                tm.target_restore();
                w4c_targets(&mut o, &t);
                t.pts[0].scan_distance_remaining(&t.pts[0].get_location());
                if !t.st.is_empty() {
                    let r = tm.glide_solution(&t.st[0]);
                    gr(&mut o, &r);
                }
            }

            "w4c_mintarget" => {
                let trem = a.n();
                let p0 = a.n();
                let t = w4_read_x(&mut a, &mut o, true);
                if t.st.is_empty() || t.pts.len() < 3 {
                    o.push("skip".to_string());
                } else {
                    let mut mt = engine_task::solvers::TaskMinTarget::new(
                        &t.pts, t.active, &t.st[0], &t.gset, &t.gp, trem, &t.pts[0],
                    );
                    let ht = mt.has_targets();
                    b(&mut o, ht);
                    let r = mt.search(p0);
                    d(&mut o, r);
                    w4c_targets(&mut o, &t);
                    if ht {
                        let rr = mt.result().clone();
                        gr(&mut o, &rr);
                    }
                }
            }

            "w4c_opttarget" | "w4c_opttarget_lock" => {
                let p0 = a.n();
                let ci = a.u() as usize;
                let t = w4_read_x(&mut a, &mut o, true);
                if t.st.is_empty()
                    || t.pts.len() < 3
                    || ci == 0
                    || ci + 1 >= t.pts.len()
                    || t.pts[ci].get_type() != TaskPointType::AAT
                {
                    o.push("skip".to_string());
                } else {
                    if cmd_full.split(' ').next() == Some("w4c_opttarget_lock") {
                        t.pts[ci].lock_target(true);
                    }
                    let mut ot = engine_task::solvers::TaskOptTarget::new(
                        &t.pts, t.active, &t.st[0], &t.gset, &t.gp, &t.pts[ci], &t.proj,
                        &t.pts[0],
                    );
                    let iv = ot.iso_is_valid();
                    b(&mut o, iv);
                    let r = ot.search(p0);
                    d(&mut o, r);
                    w4c_targets(&mut o, &t);
                    if iv && cmd != "w4c_opttarget_lock" {
                        let rr = ot.result().clone();
                        gr(&mut o, &rr);
                    }
                }
            }

            "w4c_aat" => {
                let ci = a.u() as usize;
                let nops = a.u() as usize;
                struct Op {
                    code: u32,
                    a: f64,
                    b: f64,
                    loc: GeoPoint,
                    i: usize,
                    f: bool,
                }
                let mut ops: Vec<Op> = Vec::new();
                for _ in 0..nops {
                    let mut op = Op { code: a.u(), a: 0.0, b: 0.0, loc: GeoPoint::invalid(), i: 0, f: false };
                    match op.code {
                        0 => {
                            op.loc = a.gp();
                            op.f = a.b();
                        }
                        1 => op.f = a.b(),
                        2 => {
                            op.a = a.n();
                            op.f = a.b();
                        }
                        3 => op.a = a.n(),
                        4 => {
                            op.a = a.n();
                            op.b = a.n();
                        }
                        5 => {
                            op.i = a.u() as usize;
                            op.a = a.n();
                        }
                        6..=8 => op.i = a.u() as usize,
                        _ => {}
                    }
                    ops.push(op);
                }
                let t = w4_read_x(&mut a, &mut o, true);
                if t.st.is_empty()
                    || t.pts.len() < 3
                    || ci == 0
                    || ci + 1 >= t.pts.len()
                    || t.pts[ci].get_type() != TaskPointType::AAT
                {
                    o.push("skip".to_string());
                } else {
                    let ap = t.pts[ci].clone();
                    for op in &ops {
                        let s = &t.st[op.i % t.st.len()];
                        match op.code {
                            0 => ap.set_target(op.loc, op.f),
                            1 => ap.lock_target(op.f),
                            2 => {
                                let r = ap.set_range(op.a, op.f);
                                b(&mut o, r);
                            }
                            3 => {
                                let rr = ap.get_target_range_radial(op.a);
                                d(&mut o, rr.range);
                                d(&mut o, rr.radial.native_value());
                            }
                            4 => ap.set_target_range_radial(
                                engine_task::ordered::RangeAndRadial {
                                    range: op.a,
                                    radial: Angle::native(op.b),
                                },
                                &t.proj,
                            ),
                            5 => {
                                let r = ap.is_close_to_target(s, op.a);
                                b(&mut o, r);
                            }
                            6 => {
                                let r = ap.update_sample_near(s, &t.proj);
                                b(&mut o, r);
                            }
                            7 => {
                                let r = ap.update_sample_far(s, &t.proj);
                                b(&mut o, r);
                            }
                            _ => {
                                let j = op.i % t.pts.len();
                                if t.pts[j].get_type() == TaskPointType::AAT {
                                    let r = ap.equals(&t.pts[j]);
                                    b(&mut o, r);
                                } else {
                                    o.push("x".to_string());
                                }
                            }
                        }
                        p(&mut o, ap.get_target());
                        b(&mut o, ap.is_target_locked());
                        p(&mut o, ap.get_location_remaining());
                    }
                }
            }

            "w4c_advance" => {
                use engine_task::ordered::task_advance::{SmartTaskAdvance, TaskAdvance};
                let ra = a.b();
                let se = a.b();
                let ase = a.b();
                let nop = a.u() as usize;
                let mut ops: Vec<(u32, usize, usize, bool, bool)> = Vec::new();
                for _ in 0..nop {
                    let op = a.u();
                    let tp = a.u() as usize;
                    let st = a.u() as usize;
                    let xe = a.b();
                    let xx = a.b();
                    ops.push((op, tp, st, xe, xx));
                }
                W4_ADV[1].store(ra, std::sync::atomic::Ordering::Relaxed);
                W4_ADV[2].store(se, std::sync::atomic::Ordering::Relaxed);
                W4_ADV[3].store(ase, std::sync::atomic::Ordering::Relaxed);
                W4_ADV[0].store(true, std::sync::atomic::Ordering::Relaxed);
                let t = w4_read_x(&mut a, &mut o, true);
                W4_ADV[0].store(false, std::sync::atomic::Ordering::Relaxed);
                let mut adv = SmartTaskAdvance::new();
                for (op, tp, st, xe, xx) in ops {
                    match op {
                        1 => adv.set_armed(false),
                        2 => adv.set_armed(true),
                        3 => {
                            let r = adv.toggle_armed();
                            b(&mut o, r);
                        }
                        4 => adv.reset(),
                        _ => {}
                    }
                    if tp >= t.pts.len() || st >= t.st.len() {
                        o.push("skip".to_string());
                        continue;
                    }
                    let r = adv.check_ready_to_advance(&t.pts[tp], &t.st[st], xe, xx);
                    b(&mut o, r);
                    u(&mut o, adv.get_state() as u32);
                    b(&mut o, adv.is_armed());
                    b(&mut o, adv.need_to_arm());
                }
            }

            "w4c_isoline" => {
                let ci = a.u() as usize;
                let xa = a.n();
                let xb = a.n();
                let tf = a.n();
                let nt = a.u() as usize;
                let mut ts: Vec<f64> = Vec::new();
                for _ in 0..nt {
                    ts.push(a.n());
                }
                let t = w4_read_x(&mut a, &mut o, true);
                if t.pts.len() < 3
                    || ci == 0
                    || ci + 1 >= t.pts.len()
                    || t.pts[ci].get_type() != TaskPointType::AAT
                {
                    o.push("skip".to_string());
                } else {
                    let ap = t.pts[ci].clone();
                    let seg = engine_task::ordered::AatIsolineSegment::new(&ap, &t.proj);
                    b(&mut o, seg.is_valid());
                    d(&mut o, seg.t_up());
                    d(&mut o, seg.t_down());
                    for tv in &ts {
                        p(&mut o, seg.parametric(*tv));
                    }
                    let prev = ap.get_previous().unwrap();
                    let next = ap.get_next().unwrap();
                    let ell = geo_core::GeoEllipse::new(
                        &prev.get_location_remaining(),
                        &next.get_location_remaining(),
                        &ap.get_target_location(),
                        &t.proj,
                    );
                    let mut icf = engine_task::path_solvers::IsolineCrossingFinder::new(&ap, &ell, xa, xb);
                    let fv = math_core::ZeroFinder::f(&mut icf, tf);
                    d(&mut o, fv);
                    let sv = icf.solve();
                    d(&mut o, sv);
                }
            }

            "tmctrav" => {
                let t = w4_read(&mut a, &mut o);
                let mut tm = engine_task::solvers::TaskMacCreadyTravelled::new(
                    &t.pts, t.active, &t.gset, &t.gp,
                );
                for s in &t.st {
                    let r = tm.glide_solution(s);
                    gr(&mut o, &r);
                    gr(&mut o, tm.get_active_solution());
                }
            }

            "tmctot" => {
                let tr = a.n();
                let t = w4_read(&mut a, &mut o);
                let mut tm = engine_task::solvers::TaskMacCreadyTotal::new(
                    &t.pts, t.active, &t.gset, &t.gp,
                );
                for s in &t.st {
                    let r = tm.glide_solution(s);
                    gr(&mut o, &r);
                    gr(&mut o, tm.get_active_solution());
                    d(&mut o, tm.effective_distance(tr));
                    d(&mut o, tm.effective_leg_distance(tr));
                }
            }

            "taskbestmc" => {
                let mcmin = a.n();
                let mc0 = a.n();
                let single = a.b();
                let t = w4_read(&mut a, &mut o);
                for s in &t.st {
                    let mut b1 = if single {
                        engine_task::solvers::TaskBestMc::new_single(
                            &t.pts[t.active], s, &t.gset, &t.gp,
                        )
                    } else {
                        engine_task::solvers::TaskBestMc::new(
                            &t.pts, t.active, s, &t.gset, &t.gp, mcmin,
                        )
                    };
                    d(&mut o, b1.search(mc0));
                    let mut b2 = if single {
                        engine_task::solvers::TaskBestMc::new_single(
                            &t.pts[t.active], s, &t.gset, &t.gp,
                        )
                    } else {
                        engine_task::solvers::TaskBestMc::new(
                            &t.pts, t.active, s, &t.gset, &t.gp, mcmin,
                        )
                    };
                    let mut r = 0.0;
                    let ok = b2.search_result(mc0, &mut r);
                    b(&mut o, ok);
                    d(&mut o, r);
                }
            }

            "taskglidereq" => {
                let s0 = a.n();
                let single = a.b();
                let t = w4_read(&mut a, &mut o);
                for s in &t.st {
                    let mut g = if single {
                        engine_task::solvers::TaskGlideRequired::new_single(
                            &t.pts[t.active], s, &t.gset, &t.gp,
                        )
                    } else {
                        engine_task::solvers::TaskGlideRequired::new(
                            &t.pts, t.active, s, &t.gset, &t.gp,
                        )
                    };
                    d(&mut o, g.search(s0));
                }
            }

            "taskeffmc" => {
                let x0 = a.n();
                let t = w4_read(&mut a, &mut o);
                for s in &t.st {
                    let mut e = engine_task::solvers::TaskEffectiveMacCready::new(
                        &t.pts, t.active, s, &t.gset, &t.gp,
                    );
                    d(&mut o, e.search(x0));
                }
            }

            "taskcruiseeff" => {
                let x0 = a.n();
                let t = w4_read(&mut a, &mut o);
                for s in &t.st {
                    let mut e = engine_task::solvers::TaskCruiseEfficiency::new(
                        &t.pts, t.active, s, &t.gset, &t.gp,
                    );
                    d(&mut o, e.search(x0));
                }
            }

            "taskdijkstra" => {
                let is_min = a.b();
                let n = a.u();
                let mut bs: Vec<geo_core::SearchPointVector> = Vec::new();
                for _ in 0..n {
                    let m = a.u();
                    let mut sv = geo_core::SearchPointVector::new();
                    for _ in 0..m {
                        sv.push(SearchPoint::new(a.gp()));
                    }
                    bs.push(sv);
                }
                let hasloc = a.b();
                let lp = a.gp();
                let (ok, dj) = if is_min {
                    let mut dj = engine_task::path_solvers::TaskDijkstraMin::new();
                    dj.base.set_task_size(n);
                    for i in 0..n {
                        dj.base.set_boundary(i, &bs[i as usize]);
                    }
                    let loc = if hasloc {
                        SearchPoint::new(lp)
                    } else {
                        SearchPoint::new(GeoPoint::invalid())
                    };
                    (dj.distance_min(&loc), dj.base)
                } else {
                    let mut dj = engine_task::path_solvers::TaskDijkstraMax::new();
                    dj.base.set_task_size(n);
                    for i in 0..n {
                        dj.base.set_boundary(i, &bs[i as usize]);
                    }
                    (dj.distance_max(), dj.base)
                };
                b(&mut o, ok);
                if ok {
                    for i in 0..n {
                        u(&mut o, dj.solution_index(i));
                        p(&mut o, dj.get_solution(i).location);
                    }
                }
            }

            "ot_build" => {
                // Bearbeitungen {op idx kind lon lat rad}*nops: 0=Append 1=Insert 2=Replace 3=Remove 4=SetActive 5=Relocate
                let mut r = ot_read(&mut a);
                ot_summary(&mut o, &r.task);
                let nops = a.u();
                let mut clr = false;
                for i in 0..nops {
                    let op = a.u();
                    let idx = a.u();
                    let kind = a.u();
                    let pp = a.gp();
                    let rad = a.n();
                    let id = 100 + i;
                    let mut op14_done = false;
                    // cova13: kind-Bit 32 bei Op 0-3 = danach kein update_geometry (siehe C++-Treiber)
                    if op <= 3 && kind & 32 != 0 {
                        op14_done = true;
                    }
                    let ok = match op {
                        0..=2 => {
                            let ty = if kind & 8 != 0 {
                                TaskPointType::START
                            } else if kind & 16 != 0 {
                                TaskPointType::FINISH
                            } else if kind & 1 != 0 {
                                TaskPointType::AAT
                            } else {
                                TaskPointType::AST
                            };
                            let np = leg_point_kind(pp, rad, id, ty, &r.tb, kind);
                            np.set_ordered_task_settings(&r.settings);
                            match op {
                                0 => r.task.append(&np),
                                1 => r.task.insert(&np, idx),
                                _ => r.task.replace(&np, idx),
                            }
                        }
                        3 => r.task.remove(idx),
                        4 => {
                            r.task.set_active_task_point(idx);
                            true
                        }
                        6 | 7 => {
                            let np = leg_point_kind(pp, rad, id, TaskPointType::START, &r.tb, kind);
                            np.set_ordered_task_settings(&r.settings);
                            if op == 6 {
                                r.task.append_optional_start(&np)
                            } else {
                                r.task.replace_optional_start(&np, idx)
                            }
                        }
                        8 => r.task.remove_optional_start(idx),
                        9 => r.task.relocate_optional_start(idx, make_waypoint(pp, id)),
                        10 => {
                            r.task.rotate_optional_starts();
                            true
                        }
                        11 => {
                            r.task.clear();
                            true
                        }
                        12 => {
                            r.task.remove_all_points();
                            true
                        }
                        13 => {
                            let nk = idx % 3;
                            let nm: Vec<u8> = if nk == 0 {
                                b"x".to_vec()
                            } else if nk == 1 {
                                vec![b'a'; 70]
                            } else {
                                "\u{e4}".repeat(40).into_bytes()
                            };
                            r.task.set_name(&nm);
                            u(&mut o, r.task.get_name().len() as u32);
                            let mut sum: u32 = 0;
                            for q in r.task.get_name() {
                                sum = sum.wrapping_mul(31).wrapping_add(*q as u32);
                            }
                            u(&mut o, sum);
                            r.task.clear_name();
                            true
                        }
                        14 => {
                            // cova9: Update ohne anschliessendes update_geometry (siehe drv_engine_task.cpp op 14)
                            let mut st = AircraftState::blank();
                            st.time = TimeStamp::new(1000.0 + id as f64);
                            st.location = if kind & 1 != 0 { GeoPoint::invalid() } else { pp };
                            st.altitude = rad;
                            st.ground_speed = 30.0;
                            st.true_airspeed = 30.0;
                            st.flying = true;
                            let skip = r.task.task_size() == 0;
                            let upd = if skip { false } else { r.task.update(&st, &st, &r.gp) };
                            if !skip {
                                ot_stats(&mut o, r.task.get_stats());
                                clr = true;
                            }
                            op14_done = true;
                            upd
                        }
                        _ => r.task.relocate(idx, make_waypoint(pp, id)),
                    };
                    b(&mut o, ok);
                    if !op14_done {
                        if r.task.task_size() > 0 || op == 4 || op == 11 || op == 12 {
                            clr = false;
                        }
                        r.task.update_geometry();
                    }
                    ot_summary(&mut o, &r.task);
                    if r.task.task_size() > 0 {
                        let last = r.task.task_size() as usize - 1;
                        d(&mut o, r.task.get_task_point(0).get_location().longitude.native_value());
                        d(&mut o, r.task.get_task_point(last).get_location().latitude.native_value());
                    }
                }
                let _ = r.n;
            }

            "ot_prot" => {
                // geschuetzte AbstractTask-Funktionen (Original: Test-Unterklasse), auch bei leerer Aufgabe
                let mut r = ot_read(&mut a);
                let mode = a.u();
                if mode == 1 {
                    r.task.remove_all_points();
                }
                r.task.update_geometry();
                let st = ot_state(&mut a);
                let reference = st.location;
                d(&mut o, AbstractTask::calc_gradient(&r.task, &st));
                d(&mut o, AbstractTask::scan_total_start_time(&mut r.task).to_duration());
                d(&mut o, AbstractTask::scan_leg_start_time(&mut r.task).to_duration());
                d(&mut o, AbstractTask::scan_distance_nominal(&r.task));
                d(&mut o, AbstractTask::scan_distance_planned(&mut r.task));
                d(&mut o, AbstractTask::scan_distance_remaining(&mut r.task, &reference));
                d(&mut o, AbstractTask::scan_distance_scored(&mut r.task, &reference));
                d(&mut o, AbstractTask::scan_distance_travelled(&mut r.task, &reference));
                // UB im Original: ScanDistanceMin(full) auf leerer Aufgabe stuerzt ab -> dort nur ScanDistanceMax
                if r.task.task_size() > 0 {
                    let (mut dmin, mut dmax) = (0.0, 0.0);
                    AbstractTask::scan_distance_min_max(&mut r.task, &reference, true, &mut dmin, &mut dmax);
                    d(&mut o, dmin);
                    d(&mut o, dmax);
                } else {
                    d(&mut o, r.task.scan_distance_max());
                }
                d(&mut o, AbstractTask::scan_distance_max_total(&mut r.task));
                {
                    // w25: update_summary mit undefinierter remaining/planned (direkter Aufruf wie im C++-Treiber)
                    let dp = 1000.0 + AbstractTask::scan_distance_planned(&mut r.task);
                    let dist = [(-1.0, -1.0), (-1.0, dp), (500.0, -1.0), (500.0, dp), (-1.0, -1.0)];
                    let total = &AbstractTask::base(&r.task).stats.total;
                    let (alt_r, alt_p) = (total.remaining.get_distance(), total.planned.get_distance());
                    for (rem, pla) in dist {
                        let total = &mut AbstractTask::base_mut(&mut r.task).stats.total;
                        total.remaining.set_distance(rem);
                        total.planned.set_distance(pla);
                        let mut sum = TaskSummary::default();
                        r.task.update_summary(&mut sum);
                        d(&mut o, sum.p_remaining);
                        d(&mut o, f64::from(sum.active));
                        d(&mut o, sum.pts.len() as f64);
                        for pt in sum.pts.iter() {
                            d(&mut o, pt.d_planned);
                            b(&mut o, pt.achieved);
                            if rem >= 0.0 && pla >= 0.0 {
                                d(&mut o, pt.p);
                            }
                        }
                    }
                    let total = &mut AbstractTask::base_mut(&mut r.task).stats.total;
                    total.remaining.set_distance(alt_r);
                    total.planned.set_distance(alt_p);
                }
                if r.task.task_size() > 0 {
                    // Original: CalcBestMC auf leerer Aufgabe = assert/UB -> nur nicht leer
                    let mut best = 0.0;
                    b(&mut o, AbstractTask::calc_best_mc(&r.task, &st, &r.gp, &mut best));
                    d(&mut o, best);
                    let mut t1 = GlideResult::blank();
                    t1.reset();
                    let mut l1 = t1.clone();
                    AbstractTask::glide_solution_remaining(&mut r.task, &st, &r.gp, &mut t1, &mut l1);
                    ot_gr(&mut o, &t1);
                    ot_gr(&mut o, &l1);
                    let mut t2 = GlideResult::blank();
                    t2.reset();
                    let mut l2 = t2.clone();
                    AbstractTask::glide_solution_travelled(&mut r.task, &st, &r.gp, &mut t2, &mut l2);
                    ot_gr(&mut o, &t2);
                    ot_gr(&mut o, &l2);
                } else {
                    // w24: glide_solution_planned auf leerer Aufgabe (Original OrderedTask.cpp:965-971)
                    let mut tp = GlideResult::blank();
                    tp.reset();
                    let mut lp = tp.clone();
                    let sr = tp.clone();
                    let mut te = DistanceStat::default();
                    te.reset();
                    let mut le = DistanceStat::default();
                    le.reset();
                    te.set_distance(5.0);
                    le.set_distance(7.0);
                    AbstractTask::glide_solution_planned(&mut r.task, &st, &r.gp, &mut tp, &mut lp, &mut te, &mut le, &sr, &sr);
                    ot_gr(&mut o, &tp);
                    ot_gr(&mut o, &lp);
                    ot_ds(&mut o, &te);
                    ot_ds(&mut o, &le);
                }
            }

            "ot_flight" | "ot_flight2" => {
                let mut r = ot_read(&mut a);
                if cmd == "ot_flight2" {
                    let nopt = a.u();
                    for k in 0..nopt {
                        let pp = a.gp();
                        let rad = a.n();
                        let kind = a.u();
                        let np = leg_point_kind(pp, rad, 300 + k, TaskPointType::START, &r.tb, kind);
                        np.set_ordered_task_settings(&r.settings);
                        b(&mut o, r.task.append_optional_start(&np));
                    }
                    let mode = a.u();
                    if mode == 1 {
                        r.task.remove_all_points();
                        // Original-UB: TaskLeg::vector_planned vor dem ersten Update nicht initialisiert
                        AbstractTask::reset(&mut r.task);
                    }
                    r.task.update_geometry();
                }
                let nidle = a.u();
                let active0 = a.u();
                r.task.set_active_task_point(active0);
                let nst = a.u();
                ot_summary(&mut o, &r.task);
                let mut last = AircraftState::blank();
                for i in 0..nst {
                    let st = ot_state(&mut a);
                    if i == 0 {
                        last = st;
                    }
                    // UB im Original: Update() auf leerer OrderedTask stuerzt ab -> auslassen
                    let upd = if r.task.task_size() == 0 { false } else { r.task.update(&st, &last, &r.gp) };
                    b(&mut o, upd);
                    // UB im Original (exited_state nur per ResetTime): UpdateIdle dann auslassen
                    // UB im Original: UpdateIdle auf leerer OrderedTask (ScanDistanceMaxTotal ueber leere Liste)
                    let ub_exit = r.task.task_size() == 0
                        || (r.task.get_point(0).has_entered() && !r.task.get_point(0).has_exited());
                    for _ in 0..nidle {
                        let v = if ub_exit { false } else { r.task.update_idle(&st, &r.gp) };
                        b(&mut o, v);
                    }
                    ot_stats(&mut o, r.task.get_stats());
                    u(&mut o, r.task.get_active_task_point_index());
                    u(&mut o, r.task.get_last_intermediate_achieved()); // cova7
                    last = st;
                }
            }


            "factory" => {
                let ft = a.u();
                let mut tb = TaskBehaviour::default();
                tb.set_defaults();
                tb.task_type_default = task_factory_type(ft);
                let mut settings = OrderedTaskSettings::default();
                settings.set_defaults();
                let mut task = OrderedTask::new(&tb);
                task.set_ordered_task_settings(&settings);
                fac_state(&mut o, &mut task);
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
                            14 => {
                                if idx < f.task.task_size() {
                                    f.relocate(idx, make_waypoint(pp, id));
                                    true
                                } else {
                                    false
                                }
                            }
                            15 => f.append_optional_start_wp(make_waypoint(pp, id)),
                            20 => {
                                let np = f.create_point(pf_type(pt), make_waypoint(pp, id));
                                f.append_optional_start(&np, am)
                            }
                            16 => match f.create_intermediate_typed(pf_type(pt), make_waypoint(pp, id)) {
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
                            13 => {
                                let np = f.create_start_oz(
                                    Box::new(SymmetricSectorZone::new(pp, idx as f64 / 100.0)),
                                    make_waypoint(pp, id),
                                );
                                f.append(&np, am)
                            }
                            12 => {
                                let rr = idx as f64 / 100.0;
                                let np = f.create_point_sized(pf_type(pt), make_waypoint(pp, id), rr, rr, rr);
                                f.append(&np, am)
                            }
                            _ => f.mutate_closed_finish_per_task_type(),
                        };
                    }
                    b(&mut o, ok);
                    fac_state(&mut o, &mut task);
                }
            }

            "taskmgr" | "taskmgr2" => {
                let two = cmd == "taskmgr2";
                let mut r = ot_read(&mut a);
                let wps = Rc::new(VecWps::new());
                let mut nl = 0usize;
                if two {
                    let nw = a.u();
                    nl = nw as usize;
                    for k in 0..nw {
                        let loc = a.gp();
                        let ty = a.u();
                        let elev = a.n();
                        let mut w = Waypoint::new(loc);
                        w.waypoint_type = match ty & 31 {
                            0 => engine_task::waypoint::WaypointType::NORMAL,
                            1 => engine_task::waypoint::WaypointType::AIRFIELD,
                            2 => engine_task::waypoint::WaypointType::OUTLANDING,
                            _ => engine_task::waypoint::WaypointType::MOUNTAIN_TOP,
                        };
                        w.elevation = elev;
                        w.has_elevation = true;
                        w.name = if ty & 64 != 0 { Vec::new() } else { format!("w{}", k + 1).into_bytes() };
                        wps.add(w);
                    }
                    wps.home.set(a.u());
                    wps.finish();
                }
                let mut tests: Vec<Rc<ThrTest>> = Vec::new();
                let mut tm = TaskManager::new(&r.tb, wps.clone() as Rc<dyn WaypointSource>);
                let ev = Rc::new(RefCell::new(EvLog { v: Vec::new() }));
                tm.set_task_events(ev.clone());
                tm.set_glide_polar(&r.gp);
                tm.reset();
                let c0 = tm.commit(&r.task);
                b(&mut o, c0);
                tm.get_ordered_task_mut().update_geometry();
                // Teilstrecken-Vektor neuer Strecken ist im Original uninitialisiert (UB): einmal scannen
                AbstractTask::scan_distance_planned(tm.get_ordered_task_mut());
                tm_state(&mut o, &tm, &ev);
                let nops = a.u();
                let mut last = AircraftState::blank();
                let mut have_last = false;
                for i in 0..nops {
                    let kind = a.u();
                    u(&mut o, kind);
                    if kind == 0 {
                        let nst = a.u();
                        let nidle = a.u();
                        // vor dem ersten Update ist der Teilstrecken-Vektor neuer Strecken im Original uninitialisiert (UB): einmal scannen
                        if !have_last {
                            AbstractTask::scan_distance_planned(tm.get_ordered_task_mut());
                        }
                        for _ in 0..nst {
                            let st = ot_state(&mut a);
                            if !have_last {
                                last = st;
                                have_last = true;
                            }
                            let upd = tm.update(&st, &last);
                            b(&mut o, upd);
                            let ot = tm.get_ordered_task();
                            let ub_exit = ot.task_size() == 0
                                || (ot.get_point(0).has_entered() && !ot.get_point(0).has_exited());
                            for _ in 0..nidle {
                                let v = if ub_exit || !st.location.is_valid() { false } else { tm.update_idle(&st) };
                                b(&mut o, v);
                            }
                            last = st;
                            tm_state(&mut o, &tm, &ev);
                        }
                        continue;
                    } else if kind == 1 {
                        tm.abort();
                    } else if kind == 2 {
                        tm.resume();
                    } else if kind == 3 {
                        let pp = a.gp();
                        let id = a.u();
                        let ok = tm.do_goto(make_waypoint(pp, id));
                        b(&mut o, ok);
                    } else if kind == 4 {
                        let idx = a.u();
                        tm.set_active_task_point(idx);
                    } else if kind == 5 {
                        let off = a.i();
                        tm.increment_active_task_point(off);
                    } else if kind == 6 {
                        tm.reset();
                    } else if kind == 7 {
                        let pp = a.gp();
                        let rad = a.n();
                        let k2 = a.u();
                        let mut cl = tm.clone_ordered(&r.tb);
                        let sz = cl.task_size();
                        let ty = if k2 & 8 != 0 {
                            TaskPointType::START
                        } else if k2 & 16 != 0 {
                            TaskPointType::FINISH
                        } else if k2 & 1 != 0 {
                            TaskPointType::AAT
                        } else {
                            TaskPointType::AST
                        };
                        let np = leg_point_kind(pp, rad, 300 + i, ty, &r.tb, k2);
                        np.set_ordered_task_settings(&r.settings);
                        let ok = cl.append(&np);
                        cl.update_geometry();
                        b(&mut o, ok);
                        u(&mut o, sz);
                        let cm = tm.commit(&cl);
                        b(&mut o, cm);
                    } else if kind == 8 {
                        let ft = a.u();
                        tm.set_factory(task_factory_type(ft));
                    } else if kind == 9 {
                        let idx = a.u();
                        let mut cl = tm.clone_ordered(&r.tb);
                        let ok = cl.remove(idx);
                        cl.update_geometry();
                        b(&mut o, ok);
                        let cm = tm.commit(&cl);
                        b(&mut o, cm);
                    } else if kind == 10 {
                        tm.reset_task();
                    } else if kind == 11 {
                        let mc = a.n();
                        r.gp.set_mc(mc);
                        tm.set_glide_polar(&r.gp);
                    } else if kind == 12 {
                        let id = a.u();
                        let w = wps.v.borrow().iter().take(nl).find(|w| w.id.get() == id).cloned(); // C++ `wl`: nur die Anfangsmenge
                        match w {
                            Some(w) => {
                                let ok = tm.do_goto(w);
                                b(&mut o, ok);
                            }
                            None => b(&mut o, false),
                        }
                    } else if kind == 13 {
                        let pp = a.gp();
                        let alt = a.n();
                        tm.takeoff_autotask(&pp, alt);
                    } else if kind == 14 {
                        let idx = a.u();
                        let pp = a.gp();
                        let ov = a.b();
                        let ok = tm.set_target(idx, pp, ov);
                        b(&mut o, ok);
                    } else if kind == 15 {
                        let idx = a.u();
                        let range = a.n();
                        let rad = a.n();
                        let ok = tm.set_target_rar(idx, engine_task::ordered::aat_point::RangeAndRadial { range, radial: Angle::native(rad) });
                        b(&mut o, ok);
                    } else if kind == 16 {
                        let idx = a.u();
                        let lk = a.b();
                        let ok = tm.target_lock(idx, lk);
                        b(&mut o, ok);
                    } else if kind == 17 {
                        let thr = a.n();
                        if thr > 1.0e9 {
                            tm.set_intersection_test(None);
                        } else {
                            let t = Rc::new(ThrTest { thr });
                            tests.push(t.clone());
                            tm.set_intersection_test(Some(t));
                        }
                    } else if kind == 18 {
                        tm.get_ordered_task_mut().check_duplicate_waypoints(&*wps);
                        let ot = tm.get_ordered_task();
                        for i in 0..ot.task_size() {
                            u(&mut o, ot.get_task_point(i as usize).get_waypoint_ptr().id.get());
                        }
                        u(&mut o, wps.v.borrow().len() as u32);
                    } else if kind == 19 {
                        let st = ot_state(&mut a);
                        let fb = a.n();
                        let ok = tm.update_auto_mc(&st, fb);
                        b(&mut o, ok);
                        d(&mut o, tm.get_glide_polar().get_mc());
                    } else if kind == 20 {
                        let mut tb2 = r.tb.clone();
                        tb2.auto_mc_mode = match a.u() % 3 {
                            0 => AutoMCMode::FINALGLIDE,
                            1 => AutoMCMode::CLIMBAVERAGE,
                            _ => AutoMCMode::BOTH,
                        };
                        tb2.safety_mc = a.n();
                        tb2.route_planner.reach_polar_mode = if a.u() & 1 == 0 { RoutePolar::TASK } else { RoutePolar::SAFETY };
                        tb2.auto_mc = a.u() & 1 != 0;
                        tb2.abort_task_mode = abort_task_mode(a.u() % 3);
                        tm.set_task_behaviour(&tb2);
                        r.tb = tb2;
                    } else if kind == 21 {
                        r.settings.start_constraints.max_speed = a.n();
                        r.settings.aat_min_time = a.u() as f64;
                        r.settings.start_constraints.max_height_ref = if a.u() & 1 != 0 {
                            AltitudeReference::AGL
                        } else {
                            AltitudeReference::MSL
                        };
                        let pm = a.u() % 3;
                        r.settings.start_constraints.pev_open = if pm == 1 { 4102444800 } else { 0 };
                        r.settings.start_constraints.pev_closed = if pm == 2 { 1 } else { 0 };
                        tm.set_ordered_task_settings(&r.settings);
                    } else if kind == 26 {
                        let m = a.u();
                        tm.set_mode(task_type(m));
                        u(&mut o, tm.get_mode() as u32);
                    } else if kind == 28 {
                        let mut tb2 = r.tb.clone();
                        tb2.goto_nonlandable = a.u() & 1 != 0;
                        tm.set_task_behaviour(&tb2);
                        r.tb = tb2;
                    } else if kind == 30 {
                        use engine_task::ordered::task_advance::TaskAdvance;
                        let armed = a.u() & 1 != 0;
                        let ta = tm.set_task_advance();
                        ta.set_armed(armed);
                        b(&mut o, ta.is_armed());
                        u(&mut o, ta.get_state() as u32);
                    } else if kind == 31 {
                        let st = ot_state(&mut a);
                        let rf = a.gp();
                        let ordered_inv = tm.get_active_task() != engine_task::task_manager::ActiveTask::None && !st.location.is_valid();
                        match tm.active_mut() {
                            _ if ordered_inv => u(&mut o, 7778), // Original: assert(aircraft.location.IsValid())
                            Some(at) => {
                                let mut best = 0.0;
                                b(&mut o, at.calc_best_mc(&st, &r.gp, &mut best));
                                d(&mut o, best);
                                d(&mut o, at.calc_required_glide(&st, &r.gp));
                                d(&mut o, at.scan_distance_nominal());
                                d(&mut o, at.scan_distance_planned());
                                d(&mut o, at.scan_distance_remaining(&rf));
                                d(&mut o, at.scan_distance_scored(&rf));
                                d(&mut o, at.scan_distance_travelled(&rf));
                            }
                            None => u(&mut o, 7777),
                        }
                    } else if kind == 32 {
                        let off = a.u() as i32 - 1;
                        let gt = tm.get_goto_task();
                        u(&mut o, gt.task_size());
                        b(&mut o, gt.is_valid_task_point(off));
                        b(&mut o, gt.is_valid_task_point(0));
                    } else if kind == 33 {
                        // w21: reines AbortTask, ueber die UnorderedTask-Glue (u_*) wie die C++-Basisklasse
                        use engine_task::unordered::{AbortTask, UnorderedTask};
                        let nst = a.u();
                        let mode = a.u();
                        let mut at = AbortTask::new(&r.tb, wps.clone() as Rc<dyn WaypointSource>);
                        at.set_active(mode & 1 != 0);
                        UnorderedTask::u_reset(&mut at);
                        for _k in 0..nst {
                            let st = ot_state(&mut a);
                            if !st.location.is_valid() {
                                u(&mut o, 7779);
                                continue;
                            }
                            b(&mut o, UnorderedTask::u_update_sample(&mut at, &st, &r.gp, mode & 2 != 0));
                            u(&mut o, at.task_size());
                            u(&mut o, at.get_active_index());
                            b(&mut o, at.has_reachable_landable());
                            for q in 0..at.task_size() as usize {
                                u(&mut o, at.get_alternate(q).get_waypoint_ptr().id.get());
                                ot_gr(&mut o, at.get_alternate_solution(q));
                            }
                            let ap = UnorderedTask::u_active(&at);
                            b(&mut o, ap.is_some());
                            if let Some(ap) = ap {
                                u(&mut o, ap.get_waypoint_ptr().id.get());
                            }
                        }
                        UnorderedTask::u_reset(&mut at);
                        u(&mut o, at.task_size());
                        b(&mut o, at.has_reachable_landable());
                        b(&mut o, at.get_active_task_point().is_some());
                    } else if kind == 29 {
                        let mut tb2 = r.tb.clone();
                        tb2.optimise_targets_margin = a.u() as f64;
                        tm.set_task_behaviour(&tb2);
                        r.tb = tb2;
                    } else if kind == 27 {
                        tm.set_glide_polar(&engine_glide::glide_solvers::glide_polar::GlidePolar::invalid());
                    } else if kind == 25 {
                        let pp = a.gp();
                        let rad = a.n();
                        let k2 = a.u();
                        let sub = a.u();
                        let idx = a.u();
                        let mut cl = tm.clone_ordered(&r.tb);
                        let np = leg_point_kind(pp, rad, 300 + i, TaskPointType::START, &r.tb, k2 | 8);
                        np.set_ordered_task_settings(&r.settings);
                        let ok = if sub == 0 {
                            cl.append_optional_start(&np)
                        } else if sub == 1 {
                            cl.replace_optional_start(&np, idx)
                        } else if sub == 4 {
                            let mut ok = cl.append_optional_start(&np);
                            let np2 = leg_point_kind(pp, rad, 300 + i, TaskPointType::START, &r.tb, k2 | 8);
                            np2.set_ordered_task_settings(&r.settings);
                            let cnt = cl.get_optional_start_point_count();
                            if cnt > 0 {
                                ok = cl.replace_optional_start(&np2, cnt - 1) && ok;
                            }
                            ok
                        } else if sub == 2 {
                            cl.remove_optional_start(idx)
                        } else {
                            cl.rotate_optional_starts();
                            true
                        };
                        cl.update_geometry();
                        b(&mut o, ok);
                        let cm = tm.commit(&cl);
                        b(&mut o, cm);
                    } else if kind == 24 {
                        let mut cl = tm.clone_ordered(&r.tb);
                        while cl.task_size() > 0 {
                            cl.remove(0);
                        }
                        let ok = tm.commit(&cl);
                        b(&mut o, ok);
                    } else if kind == 23 {
                        let idx = a.u();
                        let mag = a.n();
                        let mut go = true;
                        if tm.get_mode() == engine_task::task_type::TaskType::ORDERED && idx < tm.get_ordered_task().task_size() {
                            let tp = tm.get_ordered_task().get_task_point(idx as usize).clone();
                            let (sh, mut sz) = tp.with_oz(|oz| (oz.shape(), get_oz_size(oz)));
                            if sh == engine_task::observation_zones::observation_zone::Shape::LINE {
                                sz /= 2.0;
                            }
                            go = sz > 0.0 && tp.with_oz(|oz| rp_ok(oz, sz, mag));
                        } else {
                            go = match tm.get_active_task() {
                                engine_task::task_manager::ActiveTask::None => true, // cova7: C++ `active_task &&` ist dort wohldefiniert (Invalid)
                                engine_task::task_manager::ActiveTask::Ordered => tm.get_ordered_task().get_active_task_point().is_some(),
                                engine_task::task_manager::ActiveTask::Abort => tm.get_abort_task().abort().get_active_task_point().is_some(),
                                engine_task::task_manager::ActiveTask::Goto => tm.get_goto_task().get_active_task_point().is_some(),
                            };
                        }
                        if go {
                            let g = tm.random_point_in_task(idx, mag);
                            d(&mut o, g.longitude.native_value());
                            d(&mut o, g.latitude.native_value());
                        } else {
                            u(&mut o, 7777);
                        }
                    } else if kind == 22 {
                        let idx = a.u();
                        let _ = (tm.get_goto_task(), tm.get_abort_task(), tm.get_task_behaviour());
                        b(&mut o, tm.is_mode(engine_task::task_type::TaskType::NONE));
                        b(&mut o, tm.is_mode(engine_task::task_type::TaskType::ORDERED));
                        b(&mut o, tm.is_mode(engine_task::task_type::TaskType::ABORT));
                        b(&mut o, tm.is_mode(engine_task::task_type::TaskType::GOTO));
                        b(&mut o, tm.get_active_task() != engine_task::task_manager::ActiveTask::None);
                        d(&mut o, tm.get_glide_polar().get_mc());
                        d(&mut o, tm.get_safety_polar().get_mc());
                        d(&mut o, tm.get_reach_polar().get_mc());
                        u(&mut o, tm.get_factory_type() as u32);
                        if tm.get_ordered_task().task_size() > 0 {
                            let lt = tm.get_location_target(idx);
                            d(&mut o, lt.longitude.native_value());
                            d(&mut o, lt.latitude.native_value());
                            b(&mut o, tm.target_is_locked(idx));
                        }
                    }
                    if tm.get_ordered_task().task_size() > 0 {
                        tm.get_ordered_task_mut().update_geometry();
                    }
                    tm_state(&mut o, &tm, &ev);
                }
            }

            _ => {
                o.push("UNKNOWN".into());
            }
        }

        if matches!(
            cmd,
            "w4c_tmcrem" | "w4c_mintarget" | "w4c_opttarget" | "w4c_opttarget_lock" | "w4c_aat" | "w4c_isoline" | "w4c_advance" | "tmcrem" | "tmctrav" | "tmctot" | "taskbestmc" | "taskglidereq" | "taskeffmc" | "taskcruiseeff"
        ) {
            /* C++-Treiber schliesst jede Zahl mit Leerzeichen ab */
            o.push(String::new());
        }
        println!("{} {}", cmd_full, o.join(" "));
    }
}
