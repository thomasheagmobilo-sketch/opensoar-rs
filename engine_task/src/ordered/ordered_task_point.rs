// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use engine_glide::glide_solvers::TaskPointLike;
pub use engine_glide::task_solution::OrderedTaskPointLike;
use engine_glide::AircraftState;
use geo_core::flat::{FlatBoundingBox, FlatProjection};
use geo_core::{GeoBounds, GeoPoint, GeoVector, SearchPoint, SearchPointVector};

use crate::observation_zones::{Boundary, ObservationZonePoint};
use crate::points::{
    LegPoint, ScoredTaskPoint, ScoredTaskPointHooks, TaskLeg, TaskPointExt, TaskPointType,
    TaskWaypoint,
};
use crate::task_behaviour::{TaskBehaviour, TaskStartMargins};
use super::{FinishConstraints, OrderedTaskSettings, StartConstraints};
use basis_core::RoughTime;
use geo_core::AltitudeReference;
use crate::waypoint::WaypointPtr;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ActiveState {
    BEFORE_ACTIVE = 0,
    CURRENT_ACTIVE = 1,
    AFTER_ACTIVE = 2,
}

struct OzHooks {
    owner: Weak<OrderedTaskPoint>,
}

impl OzHooks {
    /// Der Besitzer lebt, solange seine Zone benutzt wird (C++: roher Zeiger).
    fn with_owner<R>(&self, f: impl FnOnce(&OrderedTaskPoint) -> R) -> R {
        let owner = self.owner.upgrade().expect("Besitzer der Zone lebt");
        f(&owner)
    }
}

/// Zustand eines StartPoint (C++ `StartPoint`: constraints, margins).
pub struct StartState {
    pub(crate) constraints: RefCell<StartConstraints>,
    pub(crate) margins: Cell<TaskStartMargins>,
}

/// Zustand eines FinishPoint (C++ `FinishPoint`: constraints, fai_finish_height).
pub struct FinishState {
    pub(crate) constraints: RefCell<FinishConstraints>,
    pub(crate) fai_finish_height: Cell<f64>,
}

/// Zustand eines AATPoint (C++ `AATPoint`: target_location, target_locked).
pub struct AatState {
    pub(crate) target_location: Cell<GeoPoint>,
    pub(crate) target_locked: Cell<bool>,
}

impl ScoredTaskPointHooks for OzHooks {
    fn check_enter_transition(&self, now: &AircraftState, last: &AircraftState) -> bool {
        self.with_owner(|o| o.check_enter_transition(now, last))
    }

    fn check_exit_transition(&self, now: &AircraftState, last: &AircraftState) -> bool {
        self.with_owner(|o| o.check_exit_transition(now, last))
    }

    /// `FinishPoint::EntryPrecondition`: Vorgaenger muss betreten sein; sonst immer wahr.
    fn entry_precondition(&self) -> bool {
        self.with_owner(|o| {
            if o.task_point_type == TaskPointType::FINISH {
                o.get_previous().is_some_and(|p| p.has_entered())
            } else {
                true
            }
        })
    }

    /// `StartPoint::ScoreLastExit` (sonst false).
    fn score_last_exit(&self) -> bool {
        self.with_owner(|o| o.task_point_type == TaskPointType::START)
    }

    /// `FinishPoint::ScoreFirstEntry` (sonst false).
    fn score_first_entry(&self) -> bool {
        self.with_owner(|o| o.task_point_type == TaskPointType::FINISH)
    }
}

pub struct OrderedTaskPoint {
    pub(crate) task_point_type: TaskPointType,
    pub(crate) waypoint: TaskWaypoint,
    pub(crate) scored: RefCell<ScoredTaskPoint>,
    pub(crate) leg: TaskLeg,
    pub(crate) oz: RefCell<Box<dyn ObservationZonePoint>>,
    pub(crate) active_state: Cell<ActiveState>,
    /// Schwach: Vorgaenger und Nachfolger wuerden sich sonst gegenseitig festhalten
    /// (Rc-Zyklus, C++: rohe Zeiger). Die Aufgabe haelt alle Punkte stark.
    pub(crate) tp_previous: RefCell<Option<Weak<OrderedTaskPoint>>>,
    pub(crate) tp_next: RefCell<Option<Rc<OrderedTaskPoint>>>,
    pub(crate) flat_bb: RefCell<FlatBoundingBox>,
    pub(crate) safety_height: Cell<f64>,
    pub(crate) score_exit: Cell<bool>,
    pub(crate) aat: Option<AatState>,
    pub(crate) start: Option<StartState>,
    pub(crate) finish: Option<FinishState>,
}

impl OrderedTaskPoint {
    pub fn new(
        task_point_type: TaskPointType,
        oz: Box<dyn ObservationZonePoint>,
        waypoint: WaypointPtr,
        behaviour: &TaskBehaviour,
        is_scored: bool,
    ) -> Rc<Self> {
        Self::build(
            task_point_type,
            oz,
            waypoint,
            is_scored,
            behaviour.safety_height_arrival,
            behaviour.start_margins,
        )
    }

    fn build(
        task_point_type: TaskPointType,
        oz: Box<dyn ObservationZonePoint>,
        waypoint: WaypointPtr,
        is_scored: bool,
        safety_height: f64,
        margins: TaskStartMargins,
    ) -> Rc<Self> {
        let location = waypoint.location;
        let waypoint = TaskWaypoint::new(task_point_type, waypoint);
        let aat = (task_point_type == TaskPointType::AAT).then(|| AatState {
            target_location: Cell::new(location),
            target_locked: Cell::new(false),
        });
        let result = Rc::new_cyclic(|weak| {
            let hooks = OzHooks {
                owner: weak.clone(),
            };
            let scored = ScoredTaskPoint::new_with_hooks(location, is_scored, Rc::new(hooks));
            Self {
                task_point_type,
                waypoint,
                scored: RefCell::new(scored),
                leg: TaskLeg::new_unbound(),
                oz: RefCell::new(oz),
                active_state: Cell::new(ActiveState::BEFORE_ACTIVE),
                tp_previous: RefCell::new(None),
                tp_next: RefCell::new(None),
                flat_bb: RefCell::new(FlatBoundingBox::default()),
                safety_height: Cell::new(safety_height),
                score_exit: Cell::new(false),
                aat,
                start: (task_point_type == TaskPointType::START).then(|| StartState {
                    constraints: RefCell::new(StartConstraints::default_values()),
                    margins: Cell::new(margins),
                }),
                finish: (task_point_type == TaskPointType::FINISH).then(|| FinishState {
                    constraints: RefCell::new(FinishConstraints::default_values()),
                    fai_finish_height: Cell::new(0.0),
                }),
            }
        });
        let ziel: Weak<OrderedTaskPoint> = Rc::downgrade(&result);
        result.leg.bind(ziel);
        result
    }

    /// `UnorderedTaskPoint::UnorderedTaskPoint` (Punkt ohne Beobachtungszone und Nachbarn;
    /// Hoehe = Wegpunkthoehe + Sicherheitshoehe, Vektor aus der Bezugsposition).
    pub fn new_unordered(waypoint: WaypointPtr, behaviour: &TaskBehaviour) -> Rc<Self> {
        let oz = Box::new(crate::observation_zones::CylinderZone::new(
            waypoint.location,
            0.0,
        ));
        Self::build(
            TaskPointType::UNORDERED,
            oz,
            waypoint,
            false,
            behaviour.safety_height_arrival,
            behaviour.start_margins,
        )
    }

    /// `OrderedTaskPoint::GetWaypointPtr`.
    pub fn get_waypoint_ptr(&self) -> WaypointPtr {
        self.waypoint.get_waypoint_ptr()
    }

    /// `OrderedTaskPoint::Clone` (neuer Punkt mit gleicher Art, kopierter Zone).
    pub fn clone_point(
        &self,
        tb: &TaskBehaviour,
        settings: &OrderedTaskSettings,
        waypoint: Option<WaypointPtr>,
    ) -> Rc<OrderedTaskPoint> {
        let waypoint = waypoint.unwrap_or_else(|| self.get_waypoint_ptr());
        let oz = self.oz.borrow().clone_with_reference(waypoint.location);
        match self.task_point_type {
            TaskPointType::START => {
                let p = OrderedTaskPoint::new(TaskPointType::START, oz, waypoint, tb, false);
                p.set_start_constraints(&settings.start_constraints);
                p
            }
            TaskPointType::AST => {
                let p = OrderedTaskPoint::new(
                    TaskPointType::AST,
                    oz,
                    waypoint,
                    tb,
                    self.is_boundary_scored(),
                );
                p.set_score_exit(self.get_score_exit());
                p
            }
            TaskPointType::AAT => OrderedTaskPoint::new(TaskPointType::AAT, oz, waypoint, tb, true),
            TaskPointType::FINISH => {
                let p = OrderedTaskPoint::new(
                    TaskPointType::FINISH,
                    oz,
                    waypoint,
                    tb,
                    self.is_boundary_scored(),
                );
                p.set_finish_constraints(&settings.finish_constraints);
                p
            }
            TaskPointType::UNORDERED => unreachable!("OrderedTaskPoint darf nicht UNORDERED sein"),
        }
    }

    /// `OrderedTaskPoint::SetOrderedTaskSettings` (Start/Ziel uebernehmen ihre Bedingungen).
    pub fn set_ordered_task_settings(&self, settings: &OrderedTaskSettings) {
        match self.task_point_type {
            TaskPointType::START => self.set_start_constraints(&settings.start_constraints),
            TaskPointType::FINISH => self.set_finish_constraints(&settings.finish_constraints),
            _ => {}
        }
    }

    /// `StartPoint::find_best_start`.
    pub fn find_best_start(
        &self,
        state: &AircraftState,
        next: &OrderedTaskPoint,
        projection: &FlatProjection,
    ) {
        let boundary = self.oz.borrow().get_boundary();
        let next_location = next.get_location_remaining();
        let mut it = boundary.iter();
        let first = *it.next().unwrap();
        let mut best_location = first;
        let mut best_distance = geo_core::double_distance(&state.location, &first, &next_location);
        for point in it {
            let distance = geo_core::double_distance(&state.location, point, &next_location);
            if distance < best_distance {
                best_location = *point;
                best_distance = distance;
            }
        }
        self.set_search_min(&SearchPoint::new_projected(best_location, projection));
    }

    pub fn get_type(&self) -> TaskPointType {
        self.task_point_type
    }

    pub fn is_predecessor_allowed(&self) -> bool {
        self.task_point_type != TaskPointType::START
    }

    pub fn is_successor_allowed(&self) -> bool {
        self.task_point_type != TaskPointType::FINISH
    }

    pub fn set_neighbours(
        &self,
        previous: Option<Rc<OrderedTaskPoint>>,
        next: Option<Rc<OrderedTaskPoint>>,
    ) {
        *self.tp_previous.borrow_mut() = previous.as_ref().map(Rc::downgrade);
        *self.tp_next.borrow_mut() = next;
        self.update_geometry();
    }

    pub fn get_previous(&self) -> Option<Rc<OrderedTaskPoint>> {
        self.tp_previous.borrow().as_ref().and_then(Weak::upgrade)
    }

    pub fn get_next(&self) -> Option<Rc<OrderedTaskPoint>> {
        self.tp_next.borrow().clone()
    }

    pub fn get_active_state(&self) -> ActiveState {
        self.active_state.get()
    }

    pub fn is_past(&self) -> bool {
        self.active_state.get() == ActiveState::BEFORE_ACTIVE
    }

    pub fn is_current(&self) -> bool {
        self.active_state.get() == ActiveState::CURRENT_ACTIVE
    }

    pub fn is_future(&self) -> bool {
        self.active_state.get() == ActiveState::AFTER_ACTIVE
    }

    pub fn scan_active(&self, atp: &OrderedTaskPoint) -> bool {
        if std::ptr::eq(atp, self) {
            self.active_state.set(ActiveState::CURRENT_ACTIVE);
        } else {
            let previous = self.get_previous();
            let state = previous.map_or(ActiveState::BEFORE_ACTIVE, |previous| {
                let state = previous.get_active_state();
                if state == ActiveState::CURRENT_ACTIVE || state == ActiveState::AFTER_ACTIVE {
                    ActiveState::AFTER_ACTIVE
                } else {
                    ActiveState::BEFORE_ACTIVE
                }
            });
            self.active_state.set(state);
        }

        self.scored.borrow().set_past(self.is_past());

        let next = self.tp_next.borrow().clone();
        match next {
            Some(next) => next.scan_active(atp),
            None => !self.is_past(),
        }
    }

    pub fn get_location(&self) -> GeoPoint {
        self.waypoint.get_location()
    }

    pub fn get_location_remaining(&self) -> GeoPoint {
        if self.task_point_type == TaskPointType::UNORDERED {
            // TaskPoint::GetLocationRemaining: reiner Referenzort
            return self.get_location();
        }
        if let Some(aat) = &self.aat {
            // AATPoint::GetLocationRemaining
            if !self.is_past() {
                return aat.target_location.get();
            }
            if self.has_sampled() {
                return self.get_location_max();
            }
            return self.get_location_min();
        }
        self.scored.borrow().get_location_remaining()
    }

    pub fn get_location_scored(&self) -> GeoPoint {
        self.scored.borrow().get_location_scored()
    }

    pub fn get_location_travelled(&self) -> GeoPoint {
        self.scored.borrow().get_location_travelled()
    }

    pub fn get_location_min(&self) -> GeoPoint {
        self.scored.borrow().get_location_min()
    }

    pub fn get_location_max(&self) -> GeoPoint {
        self.scored.borrow().get_location_max()
    }

    pub fn get_location_max_total(&self) -> GeoPoint {
        self.scored.borrow().get_location_max_total()
    }

    pub fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector {
        if self.task_point_type == TaskPointType::UNORDERED {
            // UnorderedTaskPoint::GetVectorRemaining
            if !reference.is_valid() {
                return GeoVector::invalid();
            }
            return reference.distance_bearing(&self.waypoint.get_location_remaining());
        }
        self.leg.get_vector_remaining()
    }

    pub fn get_vector_planned(&self) -> GeoVector {
        self.leg.get_vector_planned()
    }

    pub fn get_vector_travelled(&self) -> GeoVector {
        self.leg.get_vector_travelled()
    }

    pub fn get_next_leg_vector(&self) -> GeoVector {
        match self.tp_next.borrow().clone() {
            Some(next) => next.get_vector_planned(),
            None => GeoVector::invalid(),
        }
    }

    pub fn elevation(&self) -> f64 {
        if let Some(fin) = &self.finish {
            // FinishPoint::GetElevation
            let nominal = self.waypoint.get_base_elevation() + self.safety_height.get();
            let c = fin.constraints.borrow();
            return if c.fai_finish {
                nominal.max(fin.fai_finish_height.get())
            } else {
                nominal.max(
                    c.min_height as f64
                        + if c.min_height_ref == AltitudeReference::AGL {
                            self.waypoint.get_base_elevation()
                        } else {
                            0.0
                        },
                )
            };
        }
        self.waypoint.get_base_elevation() + self.safety_height.get()
    }

    pub fn score_adjustment(&self) -> f64 {
        if self.aat.is_some() {
            return 0.0;
        }
        self.oz.borrow().score_adjustment()
    }

    pub fn has_entered(&self) -> bool {
        self.scored.borrow().has_entered()
    }

    pub fn has_exited(&self) -> bool {
        self.scored.borrow().has_exited()
    }

    pub fn get_entered_state(&self) -> AircraftState {
        *self.scored.borrow().get_entered_state()
    }

    pub fn get_exited_state(&self) -> AircraftState {
        *self.scored.borrow().get_exited_state()
    }

    pub fn get_scored_state(&self) -> AircraftState {
        *self.scored.borrow().get_scored_state()
    }

    pub fn reset(&self) {
        self.scored.borrow_mut().reset();
        // FinishPoint::Reset
        if let Some(fin) = &self.finish {
            fin.fai_finish_height.set(0.0);
        }
    }

    pub fn update_geometry(&self) {
        let previous = self.get_previous().map(|tp| tp.get_location());
        let next = self.tp_next.borrow().clone().map(|tp| tp.get_location());
        self.oz.borrow_mut().set_legs(previous, next);
    }

    /// Lesezugriff auf die Beobachtungszone (Pruefbefehle).
    pub fn with_oz<R>(&self, f: impl FnOnce(&dyn ObservationZonePoint) -> R) -> R {
        f(&**self.oz.borrow())
    }

    pub fn update_oz(&self, projection: &FlatProjection, boundary: &Boundary) {
        self.update_geometry();
        self.scored.borrow_mut().sampled.update_oz(projection, boundary);
    }

    pub fn update_oz_from_observation_zone(&self, projection: &FlatProjection) {
        let boundary = self.oz.borrow().get_boundary();
        self.update_oz(projection, &boundary);
    }

    pub fn get_search_points(&self) -> SearchPointVector {
        if self.is_future() {
            return self.scored.borrow().sampled.get_boundary_points().clone();
        }
        self.scored.borrow().sampled.get_search_points().clone()
    }

    pub fn has_sampled(&self) -> bool {
        self.scored.borrow().has_sampled()
    }

    pub fn get_boundary_points(&self) -> geo_core::SearchPointVector {
        self.scored.borrow().get_boundary_points().clone()
    }

    pub fn get_nominal_points(&self) -> geo_core::SearchPointVector {
        self.scored.borrow().get_nominal_points().clone()
    }

    pub fn is_boundary_scored(&self) -> bool {
        self.scored.borrow().is_boundary_scored()
    }

    pub fn interpolate_location_min_max(&self, p: f64) -> GeoPoint {
        self.scored
            .borrow()
            .sampled
            .interpolate_location_min_max(p)
    }

    pub fn set_search_max_total(&self, point: &SearchPoint) {
        self.scored.borrow_mut().sampled.set_search_max_total(point);
    }

    pub fn set_search_max(&self, point: &SearchPoint) {
        self.scored.borrow_mut().sampled.set_search_max(point);
    }

    pub fn set_search_min(&self, point: &SearchPoint) {
        self.scored.borrow_mut().sampled.set_search_min(point);
    }

    /// `OrderedTaskPoint::IsInSector` (nur Observation Zone, ohne Hoehenpruefung).
    pub fn is_in_sector_oz(&self, state: &AircraftState) -> bool {
        self.oz.borrow().is_in_sector(state.location)
    }

    /// `IsInSector` (virtuell): `StartPoint`/`FinishPoint` pruefen zusaetzlich die Hoehe.
    pub fn is_in_sector(&self, state: &AircraftState) -> bool {
        if let Some(st) = &self.start {
            // StartPoint::IsInSector (Raender ohne margins)
            return self.is_in_sector_oz(state)
                && st
                    .constraints
                    .borrow()
                    .check_height(state, self.waypoint.get_base_elevation(), None);
        }
        if self.finish.is_some() {
            return self.is_in_sector_oz(state) && self.in_height_limit(state);
        }
        self.is_in_sector_oz(state)
    }

    /// `FinishPoint::InInHeightLimit`.
    fn in_height_limit(&self, state: &AircraftState) -> bool {
        let fin = self.finish.as_ref().expect("kein FinishPoint");
        let c = fin.constraints.borrow();
        if !c.check_height(state, self.waypoint.get_base_elevation()) {
            return false;
        }
        if c.fai_finish {
            return state.altitude > fin.fai_finish_height.get();
        }
        true
    }

    /// `OrderedTaskPoint::CheckEnterTransition` bzw. `FinishPoint::CheckEnterTransition`.
    pub fn check_enter_transition(&self, now: &AircraftState, last: &AircraftState) -> bool {
        if self.finish.is_some() {
            let now_in_height = self.in_height_limit(now);
            let last_in_height = self.in_height_limit(last);
            if !(now_in_height && last_in_height) {
                return false;
            }
        }
        self.is_in_sector(now)
            && !self.is_in_sector(last)
            && self
                .oz
                .borrow()
                .transition_constraint(now.location, last.location)
    }

    /// `OrderedTaskPoint::CheckExitTransition` bzw. `StartPoint::CheckExitTransition`.
    pub fn check_exit_transition(&self, now: &AircraftState, last: &AircraftState) -> bool {
        let Some(st) = &self.start else {
            return self.check_enter_transition(last, now);
        };
        let c = st.constraints.borrow();
        if !c.open_time_span.has_begun(RoughTime::from_stamp(last.time)) {
            // Startfenster war beim Verlassen noch nicht offen
            return false;
        }
        if c.open_time_span.has_ended(RoughTime::from_stamp(now.time)) {
            return false;
        }
        let unix_now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        if c.pev_open > unix_now {
            return false;
        }
        if c.pev_closed > 0 && c.pev_closed < unix_now {
            return false;
        }
        let margins = st.margins.get();
        if !c.check_speed(now.ground_speed, Some(&margins))
            || !c.check_speed(last.ground_speed, Some(&margins))
        {
            return false;
        }
        let elev = self.waypoint.get_base_elevation();
        let now_in_height = c.check_height(now, elev, None);
        let last_in_height = c.check_height(last, elev, None);
        if now_in_height && last_in_height {
            return self.check_enter_transition(last, now);
        }
        if !self
            .oz
            .borrow()
            .transition_constraint(now.location, last.location)
        {
            return false;
        }
        !now_in_height
            && last_in_height
            && self.is_in_sector_oz(last)
            && self.oz.borrow().can_start_through_top()
    }

    /// `StartPoint::SetOrderedTaskSettings`.
    pub fn set_start_constraints(&self, c: &StartConstraints) {
        *self.start.as_ref().expect("kein StartPoint").constraints.borrow_mut() = c.clone();
    }

    /// `FinishPoint::SetOrderedTaskSettings`.
    pub fn set_finish_constraints(&self, c: &FinishConstraints) {
        *self.finish.as_ref().expect("kein FinishPoint").constraints.borrow_mut() = *c;
    }

    /// `FinishPoint::SetFaiFinishHeight`.
    pub fn set_fai_finish_height(&self, height: f64) {
        self.finish
            .as_ref()
            .expect("kein FinishPoint")
            .fai_finish_height
            .set(if 0.0 < height { height } else { 0.0 });
    }

    pub fn transition_enter(&self, now: &AircraftState, last: &AircraftState) -> bool {
        self.scored.borrow_mut().transition_enter(now, last)
    }

    pub fn transition_exit(
        &self,
        now: &AircraftState,
        last: &AircraftState,
        projection: &FlatProjection,
    ) -> bool {
        self.scored.borrow_mut().transition_exit(now, last, projection)
    }

    pub fn update_sample_near(
        &self,
        state: &AircraftState,
        projection: &FlatProjection,
    ) -> bool {
        let mut retval = if self.is_in_sector(state) {
            self.scored
                .borrow_mut()
                .sampled
                .add_inside_sample(state, projection)
        } else {
            false
        };
        if self.aat.is_some() {
            // AATPoint::UpdateSampleNear: retval |= CheckTarget(state, false)
            retval |= self.check_target(state, false);
        }
        retval
    }

    pub fn update_sample_far(&self, state: &AircraftState, _projection: &FlatProjection) -> bool {
        // OrderedTaskPoint::UpdateSampleFar liefert false; AATPoint ergänzt CheckTarget.
        if self.aat.is_some() {
            return self.check_target(state, true);
        }
        false
    }

    /// `StartPoint::GetScoreExit` (aus den Startbedingungen).
    pub fn start_score_exit(&self) -> bool {
        self.start
            .as_ref()
            .expect("kein StartPoint")
            .constraints
            .borrow()
            .score_exit
    }

    /// `StartPoint::DoesRequireArm`.
    pub fn start_does_require_arm(&self) -> bool {
        self.start
            .as_ref()
            .expect("kein StartPoint")
            .constraints
            .borrow()
            .require_arm
    }

    pub fn get_score_exit(&self) -> bool {
        self.score_exit.get()
    }

    pub fn set_score_exit(&self, score_exit: bool) {
        self.score_exit.set(score_exit);
    }

    pub fn set_task_behaviour(&self, tb: &TaskBehaviour) {
        self.safety_height.set(tb.safety_height_arrival);
        if let Some(st) = &self.start {
            st.margins.set(tb.start_margins);
        }
    }

    /// `OrderedTaskPoint::DoubleLegDistance` (C++: assert(tp_previous), assert(tp_next)).
    pub fn double_leg_distance(&self, reference: &GeoPoint) -> f64 {
        let previous = self.get_previous().expect("kein Vorgaenger");
        let next = self.tp_next.borrow().clone().expect("kein Nachfolger");
        geo_core::double_distance(
            &previous.get_location_remaining(),
            reference,
            &next.get_location_remaining(),
        )
    }

    pub fn equals(&self, other: &OrderedTaskPoint) -> bool {
        let base = self.waypoint.waypoint.id == other.waypoint.waypoint.id
            && self.task_point_type == other.task_point_type
            && self.oz.borrow().equals(&**other.oz.borrow())
            && other.oz.borrow().equals(&**self.oz.borrow());
        match (&self.aat, &other.aat) {
            // AATPoint::Equals
            (Some(a), Some(b)) => {
                base && a.target_locked.get() == b.target_locked.get()
                    && a.target_location.get() == b.target_location.get()
            }
            _ => match self.task_point_type {
                // ASTPoint::Equals
                TaskPointType::AST => base && other.get_score_exit() == self.get_score_exit(),
                _ => base,
            },
        }
    }

    pub fn scan_bounds(&self, bounds: &mut GeoBounds) {
        bounds.extend(self.get_location());
        for point in self.oz.borrow().get_boundary().iter() {
            bounds.extend(*point);
        }
    }

    pub fn update_bounding_box(&self, projection: &FlatProjection) {
        let location = self.waypoint.get_location();
        let flat = projection.project_integer(&location);
        let mut bb = FlatBoundingBox::new(flat, flat);
        for point in self.oz.borrow().get_boundary().iter() {
            bb.expand(projection.project_integer(point));
        }
        bb.expand_by_one();
        *self.flat_bb.borrow_mut() = bb;
    }

    pub fn bounding_box_overlaps(&self, bb: &FlatBoundingBox) -> bool {
        self.flat_bb.borrow().overlaps(bb)
    }

    pub fn scan_distance_nominal(&self) -> f64 {
        self.leg.scan_distance_nominal()
    }

    pub fn scan_distance_planned(&self) -> f64 {
        self.leg.scan_distance_planned()
    }

    pub fn scan_distance_max_total(&self) -> f64 {
        self.leg.scan_distance_max_total()
    }

    pub fn scan_distance_max(&self) -> f64 {
        self.leg.scan_distance_max()
    }

    pub fn scan_distance_min(&self) -> f64 {
        self.leg.scan_distance_min()
    }

    pub fn scan_distance_remaining(&self, reference: &GeoPoint) -> f64 {
        self.leg.scan_distance_remaining(reference)
    }

    pub fn scan_distance_scored(&self, reference: &GeoPoint) -> f64 {
        self.leg.scan_distance_scored(reference)
    }

    pub fn scan_distance_travelled(&self, reference: &GeoPoint) -> f64 {
        self.leg.scan_distance_travelled(reference)
    }
}

impl LegPoint for OrderedTaskPoint {
    fn get_location(&self) -> GeoPoint {
        OrderedTaskPoint::get_location(self)
    }

    fn get_location_remaining(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_remaining(self)
    }

    fn get_location_min(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_min(self)
    }

    fn get_location_max(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_max(self)
    }

    fn get_location_max_total(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_max_total(self)
    }

    fn get_location_scored(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_scored(self)
    }

    fn get_location_travelled(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_travelled(self)
    }

    fn score_adjustment(&self) -> f64 {
        OrderedTaskPoint::score_adjustment(self)
    }

    fn has_entered(&self) -> bool {
        OrderedTaskPoint::has_entered(self)
    }

    fn get_active_state(&self) -> ActiveState {
        OrderedTaskPoint::get_active_state(self)
    }

    fn previous(&self) -> Option<Rc<dyn LegPoint>> {
        self.get_previous()
            .map(|previous| previous as Rc<dyn LegPoint>)
    }

    fn next(&self) -> Option<Rc<dyn LegPoint>> {
        self.tp_next
            .borrow()
            .clone()
            .map(|next| next as Rc<dyn LegPoint>)
    }

    fn scan_distance_nominal(&self) -> f64 {
        OrderedTaskPoint::scan_distance_nominal(self)
    }

    fn scan_distance_planned(&self) -> f64 {
        OrderedTaskPoint::scan_distance_planned(self)
    }

    fn scan_distance_max_total(&self) -> f64 {
        OrderedTaskPoint::scan_distance_max_total(self)
    }

    fn scan_distance_max(&self) -> f64 {
        OrderedTaskPoint::scan_distance_max(self)
    }

    fn scan_distance_min(&self) -> f64 {
        OrderedTaskPoint::scan_distance_min(self)
    }

    fn scan_distance_remaining(&self, reference: &GeoPoint) -> f64 {
        OrderedTaskPoint::scan_distance_remaining(self, reference)
    }

    fn scan_distance_scored(&self, reference: &GeoPoint) -> f64 {
        OrderedTaskPoint::scan_distance_scored(self, reference)
    }

    fn scan_distance_travelled(&self, reference: &GeoPoint) -> f64 {
        OrderedTaskPoint::scan_distance_travelled(self, reference)
    }
}

impl TaskPointExt for OrderedTaskPoint {
    fn get_type(&self) -> TaskPointType {
        self.task_point_type
    }

    fn get_location(&self) -> GeoPoint {
        OrderedTaskPoint::get_location(self)
    }

    fn get_location_remaining(&self) -> GeoPoint {
        OrderedTaskPoint::get_location_remaining(self)
    }

    fn get_vector_remaining(&self, reference: &GeoPoint) -> GeoVector {
        OrderedTaskPoint::get_vector_remaining(self, reference)
    }

    fn get_next_leg_vector(&self) -> GeoVector {
        OrderedTaskPoint::get_next_leg_vector(self)
    }

    fn get_elevation(&self) -> f64 {
        OrderedTaskPoint::elevation(self)
    }
}

impl TaskPointLike for OrderedTaskPoint {
    fn vector_remaining(&self, location: GeoPoint) -> GeoVector {
        OrderedTaskPoint::get_vector_remaining(self, &location)
    }

    fn elevation(&self) -> f64 {
        OrderedTaskPoint::elevation(self)
    }
}

impl OrderedTaskPointLike for OrderedTaskPoint {
    fn vector_planned(&self) -> GeoVector {
        OrderedTaskPoint::get_vector_planned(self)
    }

    fn vector_travelled(&self) -> GeoVector {
        OrderedTaskPoint::get_vector_travelled(self)
    }
}

#[cfg(test)]
mod tests_w27 {
    use super::*;
    use crate::observation_zones::CylinderZone;
    use crate::waypoint::Waypoint;

    /// FinishPoint::Reset() setzt neben dem Wertungszustand auch fai_finish_height auf 0;
    /// sonst behält das Ziel nach einem Rücksetzen die Mindesthöhe des alten Starts.
    #[test]
    fn reset_loescht_fai_zielhoehe() {
        let loc = GeoPoint::invalid();
        let mut wp = Waypoint::new(loc);
        wp.elevation = 400.0;
        wp.has_elevation = true;
        let behaviour = TaskBehaviour::default();
        let p = OrderedTaskPoint::new(
            TaskPointType::FINISH,
            Box::new(CylinderZone::new(loc, 500.0)),
            std::rc::Rc::new(wp),
            &behaviour,
            true,
        );
        let ohne = p.elevation();
        p.finish.as_ref().unwrap().constraints.borrow_mut().fai_finish = true;
        p.set_fai_finish_height(1500.0);
        assert_eq!(p.elevation(), 1500.0);
        p.reset();
        assert_eq!(p.elevation(), ohne);
    }
}
