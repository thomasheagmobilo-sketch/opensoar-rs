// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `OrderedTask` (Engine/Task/Ordered/OrderedTask.cpp/.hpp).
//!
//! C++-Vererbung `AbstractTask` -> `OrderedTask` wird als Trait `AbstractTask`
//! mit Basiszustand (`AbstractTaskBase`) nachgebildet. Start- und Zielzeiger
//! (`taskpoint_start/finish`) sind `Rc`-Verweise auf Eintraege von `task_points`.

use super::ordered_task_point::OrderedTaskPoint;
use super::task_advance::{SmartTaskAdvance, TaskAdvance};
use super::task_factory::{self, TaskFactoryConstraints};
use super::validation_error::{is_error, TaskValidationErrorSet};
use super::{OrderedTaskSettings, TaskFactoryType};
use crate::abstract_task::{AbstractTask, AbstractTaskBase};
use crate::observation_zones::{CylinderZone, Shape};
use crate::path_solvers::{TaskDijkstra, TaskDijkstraMax, TaskDijkstraMin};
use crate::points::TaskPointType;
use crate::shapes::fai_triangle_task::{FAITriangleValidator, OrderedTaskLike};
use crate::solvers::{
    TaskBestMc, TaskCruiseEfficiency, TaskEffectiveMacCready, TaskGlideRequired,
    TaskMacCreadyRemaining, TaskMacCreadyTotal, TaskMacCreadyTravelled, TaskMinTarget,
    TaskOptTarget,
};
use crate::stats::{DistanceStat, TaskSummary, TaskSummaryPoint};
use crate::task_behaviour::TaskBehaviour;
use crate::task_type::TaskType;
use crate::waypoint::WaypointPtr;
use crate::waypoint_source::WaypointSource;
use basis_core::TimeStamp;
use engine_glide::{AircraftState, GlidePolar, GlideResult};
use geo_core::flat::{FlatBoundingBox, TaskProjection};
use geo_core::{GeoBounds, GeoPoint, GeoVector, SearchPoint};
use std::rc::Rc;

/// `std::fdim` fuer double.
fn fdim(x: f64, y: f64) -> f64 {
    // NaN-Eingaben liefern wie bei std::fdim NaN (x - y ist dann NaN).
    if x <= y { 0.0 } else { x - y }
}

/// `GetCylinderRadiusOrMinusOne`.
fn cylinder_radius_or_minus_one(p: &OrderedTaskPoint) -> f64 {
    let oz = p.oz.borrow();
    if oz.shape() == Shape::CYLINDER {
        oz.as_any()
            .downcast_ref::<CylinderZone>()
            .expect("Shape::CYLINDER ist immer eine CylinderZone")
            .get_radius()
    } else {
        -1.0
    }
}

/// `OrderedTask`.
pub struct OrderedTask {
    base: AbstractTaskBase,
    task_points: Vec<Rc<OrderedTaskPoint>>,
    optional_start_points: Vec<Rc<OrderedTaskPoint>>,
    taskpoint_start: Option<Rc<OrderedTaskPoint>>,
    taskpoint_finish: Option<Rc<OrderedTaskPoint>>,
    task_projection: TaskProjection,
    last_min_location: GeoPoint,
    factory_mode: TaskFactoryType,
    ordered_settings: OrderedTaskSettings,
    task_advance: SmartTaskAdvance,
    dijkstra_min: Option<Box<TaskDijkstraMin>>,
    dijkstra_max: Option<Box<TaskDijkstraMax>>,
    dijkstra_max_total: Option<Box<TaskDijkstraMax>>,
    name: Vec<u8>,
}

impl OrderedTask {
    pub fn new(tb: &TaskBehaviour) -> Self {
        let factory_mode = tb.task_type_default;
        let mut ordered_settings = tb.ordered_defaults.clone();
        task_factory::update_ordered_task_settings(factory_mode, &mut ordered_settings);
        Self {
            base: AbstractTaskBase::new(TaskType::ORDERED, tb),
            task_points: Vec::new(),
            optional_start_points: Vec::new(),
            taskpoint_start: None,
            taskpoint_finish: None,
            task_projection: TaskProjection::default(),
            last_min_location: GeoPoint::invalid(),
            factory_mode,
            ordered_settings,
            task_advance: SmartTaskAdvance::new(),
            dijkstra_min: None,
            dijkstra_max: None,
            dijkstra_max_total: None,
            name: Vec::new(),
        }
    }

    // ---- Zugriffe (OrderedTask.hpp) ----

    pub fn get_factory_constraints(&self) -> TaskFactoryConstraints {
        task_factory::constraints_for(self.factory_mode)
    }

    pub fn get_factory_type(&self) -> TaskFactoryType {
        self.factory_mode
    }

    pub fn get_active_index(&self) -> u32 {
        self.base.active_task_point
    }

    pub fn get_task_point(&self, index: usize) -> &Rc<OrderedTaskPoint> {
        &self.task_points[index]
    }

    pub fn has_start(&self) -> bool {
        self.taskpoint_start.is_some()
    }

    pub fn has_finish(&self) -> bool {
        self.taskpoint_finish.is_some()
    }

    pub fn has_optional_starts(&self) -> bool {
        !self.optional_start_points.is_empty()
    }

    pub fn get_task_projection(&self) -> &TaskProjection {
        &self.task_projection
    }

    pub fn get_ordered_task_settings(&self) -> &OrderedTaskSettings {
        &self.ordered_settings
    }

    pub fn is_empty(&self) -> bool {
        self.task_points.is_empty()
    }

    pub fn get_points(&self) -> &[Rc<OrderedTaskPoint>] {
        &self.task_points
    }

    pub fn get_point(&self, i: usize) -> &Rc<OrderedTaskPoint> {
        &self.task_points[i]
    }

    pub fn get_optional_start_points(&self) -> &[Rc<OrderedTaskPoint>] {
        &self.optional_start_points
    }

    pub fn get_optional_start_point_count(&self) -> u32 {
        self.optional_start_points.len() as u32
    }

    pub fn get_optional_start_point(&self, i: usize) -> &Rc<OrderedTaskPoint> {
        &self.optional_start_points[i]
    }

    pub fn get_name(&self) -> &[u8] {
        &self.name
    }

    /// `StaticString<64>`: hoechstens 63 Bytes (bytegenau wie `CopyString`).
    pub fn set_name(&mut self, name: &[u8]) {
        self.name = name[..name.len().min(63)].to_vec();
    }

    pub fn clear_name(&mut self) {
        self.name.clear();
    }

    pub fn task_size(&self) -> u32 {
        self.task_points.len() as u32
    }

    pub fn get_stats(&self) -> &crate::stats::TaskStats {
        &self.base.stats
    }

    pub fn get_task_advance(&self) -> &SmartTaskAdvance {
        &self.task_advance
    }

    /// `OrderedTask::SetTaskAdvance` (k9: Ueberwachung/TaskAdvanceMonitor)
    pub fn set_task_advance(&mut self) -> &mut SmartTaskAdvance {
        &mut self.task_advance
    }

    pub fn get_task_behaviour(&self) -> &TaskBehaviour {
        &self.base.task_behaviour
    }

    pub fn is_full(&self) -> bool {
        self.task_size() >= self.get_factory_constraints().max_points
    }

    pub fn has_targets(&self) -> bool {
        self.task_points.iter().any(|tp| tp.has_target())
    }

    // ---- Verhalten ----

    /// `OrderedTask::SetTaskBehaviour`.
    pub fn set_task_behaviour(&mut self, tb: &TaskBehaviour) {
        self.base.set_task_behaviour(tb);
        for i in &self.task_points {
            i.set_task_behaviour(tb);
        }
        for i in &self.optional_start_points {
            i.set_task_behaviour(tb);
        }
    }

    fn update_observation_zones(points: &[Rc<OrderedTaskPoint>], projection: &TaskProjection) {
        for i in points {
            i.update_oz_from_observation_zone(&projection.projection);
        }
    }

    /// `OrderedTask::UpdateStatsGeometry`.
    pub fn update_stats_geometry(&mut self) {
        self.scan_start_finish();

        if self.task_points.is_empty() {
            self.base.stats.bounds.set_invalid();
        } else {
            let first = &self.task_points[0];
            let mut bounds = GeoBounds::from_point(first.get_location());
            for tp in &self.task_points {
                tp.scan_bounds(&mut bounds);
            }
            for tp in &self.optional_start_points {
                tp.scan_bounds(&mut bounds);
            }
            self.base.stats.bounds = bounds;
        }

        let task_valid = !is_error(self.check_task());
        self.base.stats.task_valid = task_valid;
        self.base.stats.has_targets = task_valid && self.has_targets();
        self.base.stats.is_mat = self.get_factory_type() == TaskFactoryType::MAT;
        self.base.stats.has_optional_starts = task_valid && self.has_optional_starts();
    }

    /// `OrderedTask::UpdateGeometry`.
    pub fn update_geometry(&mut self) {
        self.update_stats_geometry();

        if self.task_points.is_empty() {
            return;
        }

        let first = self.task_points[0].clone();
        first.scan_active(&self.task_points[self.base.active_task_point as usize]);

        self.task_projection = TaskProjection::new(self.base.stats.bounds);

        Self::update_observation_zones(&self.task_points, &self.task_projection);
        Self::update_observation_zones(&self.optional_start_points, &self.task_projection);

        for tp in &self.task_points {
            tp.update_bounding_box(&self.task_projection.projection);
        }
        for tp in &self.optional_start_points {
            tp.update_bounding_box(&self.task_projection.projection);
        }

        if !self.task_points[0].has_entered() {
            self.update_stats_distances(&GeoPoint::invalid(), true);
        }

        self.base.force_full_update = true;
    }

    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    fn run_dijkstra_min(&mut self, location: &GeoPoint) -> bool {
        let task_size = self.task_size();
        if task_size < 2 || task_size > TaskDijkstra::MAX_STAGES {
            return false;
        }

        let mut dijkstra = match self.dijkstra_min.take() {
            Some(d) => d,
            None => Box::new(TaskDijkstraMin::new()),
        };

        let active_index = self.get_active_index();
        dijkstra.base.set_task_size(task_size - active_index);
        for i in active_index..task_size {
            let boundary = self.task_points[i as usize].get_search_points();
            dijkstra.base.set_boundary(i - active_index, &boundary);
        }

        let ac = SearchPoint::new_projected(*location, &self.task_projection.projection);
        let ok = dijkstra.distance_min(&ac);
        if ok {
            for i in active_index..task_size {
                let sol = dijkstra.base.get_solution(i - active_index);
                self.set_point_search_min(i as usize, &sol);
            }
        }
        self.dijkstra_min = Some(dijkstra);
        ok
    }

    fn distance_is_significant(&self, location: &GeoPoint, location_last: &GeoPoint) -> bool {
        let a1 = SearchPoint::new_projected(*location, &self.task_projection.projection);
        let a2 = SearchPoint::new_projected(*location_last, &self.task_projection.projection);
        // dist_threshold = 1
        a1.flat_square_distance_to(&a2) > 1
    }

    /// `OrderedTask::ScanDistanceMin`.
    fn scan_distance_min(&mut self, location: &GeoPoint, full: bool) -> f64 {
        let mut full = full;
        if !full
            && location.is_valid()
            && self.last_min_location.is_valid()
            && self.distance_is_significant(location, &self.last_min_location)
        {
            let active = self.get_active_task_point();
            if let Some(active) = active {
                let target = active.get_waypoint_ptr().location;
                let last_distance = self.last_min_location.distance(&target) as u32;
                let cur_distance = location.distance(&target) as u32;

                if last_distance < 2000
                    || cur_distance < 2000
                    || last_distance.wrapping_mul(20) >= cur_distance.wrapping_mul(21)
                    || cur_distance.wrapping_mul(20) >= last_distance.wrapping_mul(21)
                {
                    full = true;
                }
            }
        }

        if full {
            self.run_dijkstra_min(location);
            self.last_min_location = *location;
        }

        self.task_points[0].scan_distance_min()
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    #[allow(clippy::needless_late_init)] // Ablauf wie C++
    fn run_dijkstra_max(
        task_points: &[Rc<OrderedTaskPoint>],
        projection: &TaskProjection,
        active_index: u32,
        dijkstra: &mut TaskDijkstraMax,
        results: &mut [SearchPoint],
        ignore_sampled_points: bool,
    ) -> bool {
        let task_size = task_points.len() as u32;
        if task_size < 2 || task_size > TaskDijkstra::MAX_STAGES {
            return false;
        }

        dijkstra.base.set_task_size(task_size);

        for i in 0..task_size {
            let boundary = if i == active_index || ignore_sampled_points {
                task_points[i as usize].get_boundary_points()
            } else {
                task_points[i as usize].get_search_points()
            };
            dijkstra.base.set_boundary(i, &boundary);
        }

        let start_radius;
        let finish_radius;
        let start = &task_points[0];
        start_radius = cylinder_radius_or_minus_one(start);
        if start_radius > 0.0 {
            dijkstra.base.set_boundary(0, &start.get_nominal_points());
        }

        let finish = &task_points[task_points.len() - 1];
        finish_radius = cylinder_radius_or_minus_one(finish);
        if finish_radius > 0.0 {
            dijkstra
                .base
                .set_boundary(task_size - 1, &finish.get_nominal_points());
        }

        if !dijkstra.distance_max() {
            return false;
        }

        for i in 0..results.len() as u32 {
            results[i as usize] = dijkstra.base.get_solution(i);

            if i == 0 && start_radius > 0.0 {
                let current = task_points[0].get_location();
                let neighbour = dijkstra.base.get_solution(i + 1).location;
                let gp = current.intermediate_point(&neighbour, start_radius);
                results[i as usize] = SearchPoint::new_projected(gp, &projection.projection);
            }

            if i == task_size - 1 && finish_radius > 0.0 {
                let current = task_points[task_points.len() - 1].get_location();
                let neighbour = dijkstra.base.get_solution(i - 1).location;
                let gp = current.intermediate_point(&neighbour, finish_radius);
                results[i as usize] = SearchPoint::new_projected(gp, &projection.projection);
            }
        }

        true
    }

    fn filler_search_points(&self, n: usize) -> Vec<SearchPoint> {
        vec![
            SearchPoint::new_projected(GeoPoint::zero(), &self.task_projection.projection);
            n
        ]
    }

    /// `OrderedTask::ScanDistanceMax`.
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    pub fn scan_distance_max(&mut self) -> f64 {
        if self.task_points.is_empty() {
            return 0.0;
        }

        let task_size = self.task_size();

        let mut dijkstra = match self.dijkstra_max.take() {
            Some(d) => d,
            None => Box::new(TaskDijkstraMax::new()),
        };

        let mut max_distance_points = self.filler_search_points(task_size as usize);
        let updated = Self::run_dijkstra_max(
            &self.task_points,
            &self.task_projection,
            self.get_active_index(),
            &mut dijkstra,
            &mut max_distance_points,
            false,
        );
        self.dijkstra_max = Some(dijkstra);

        if updated {
            for i in 0..max_distance_points.len() {
                self.set_point_search_max(i, &max_distance_points[i]);
                if i as u32 <= self.get_active_index() {
                    self.set_tp_search_achieved(i, &max_distance_points[i]);
                }
            }
        }

        self.task_points[0].scan_distance_max()
    }

    /// `OrderedTask::ScanDistanceMaxTotal`.
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn scan_distance_max_total_impl(&mut self) -> f64 {
        if self.task_points.is_empty() {
            return 0.0;
        }

        let task_size = self.task_size();

        let mut dijkstra = match self.dijkstra_max_total.take() {
            Some(d) => d,
            None => Box::new(TaskDijkstraMax::new()),
        };

        let mut max_distance_points = self.filler_search_points(task_size as usize);
        let updated = Self::run_dijkstra_max(
            &self.task_points,
            &self.task_projection,
            self.get_active_index(),
            &mut dijkstra,
            &mut max_distance_points,
            true,
        );
        self.dijkstra_max_total = Some(dijkstra);

        if updated {
            for i in 0..max_distance_points.len() {
                self.set_point_search_max_total(i, &max_distance_points[i]);
            }
        }

        self.task_points[0].scan_distance_max_total()
    }

    /// `OrderedTask::GetLastIntermediateAchieved`.
    pub fn get_last_intermediate_achieved(&self) -> u32 {
        if self.task_size() < 2 {
            return 0;
        }

        for i in 1..(self.task_size() - 1) {
            if !self.task_points[i as usize].has_entered() {
                return i - 1;
            }
        }

        self.task_size() - 2
    }

    fn check_transition_optional_start(
        &mut self,
        state: &AircraftState,
        state_last: &AircraftState,
        bb_now: &FlatBoundingBox,
        bb_last: &FlatBoundingBox,
        transition_enter: &mut bool,
        transition_exit: &mut bool,
    ) -> bool {
        let mut full_update = false;

        for i in 0..self.optional_start_points.len() {
            let point = self.optional_start_points[i].clone();
            full_update |= self.check_transition_point(
                &point,
                state,
                state_last,
                bb_now,
                bb_last,
                transition_enter,
                transition_exit,
                true,
            );

            if *transition_enter || *transition_exit {
                self.select_optional_start(i as u32);
                return full_update;
            }
        }

        full_update
    }

    #[allow(clippy::too_many_arguments)]
    fn check_transition_point(
        &mut self,
        point: &Rc<OrderedTaskPoint>,
        state: &AircraftState,
        state_last: &AircraftState,
        bb_now: &FlatBoundingBox,
        bb_last: &FlatBoundingBox,
        transition_enter: &mut bool,
        transition_exit: &mut bool,
        is_start: bool,
    ) -> bool {
        let nearby = point.bounding_box_overlaps(bb_now) || point.bounding_box_overlaps(bb_last);

        if nearby && point.transition_enter(state, state_last) {
            *transition_enter = true;
            if let Some(ev) = &self.base.task_events {
                ev.borrow_mut().enter_transition(&point.waypoint);
            }
        }

        if nearby && point.transition_exit(state, state_last, &self.task_projection.projection) {
            *transition_exit = true;
            if let Some(ev) = &self.base.task_events {
                ev.borrow_mut().exit_transition(&point.waypoint);
            }
        }

        if is_start {
            self.update_start_transition(state, point);
        }

        if nearby {
            point.update_sample_near(state, &self.task_projection.projection)
        } else {
            point.update_sample_far(state, &self.task_projection.projection)
        }
    }

    fn update_start_transition(&mut self, state: &AircraftState, start: &Rc<OrderedTaskPoint>) {
        if self.base.active_task_point == 0 {
            let tp_start = self
                .taskpoint_start
                .clone()
                .expect("UpdateStartTransition ohne Startpunkt");
            tp_start.find_best_start(state, &self.task_points[1], &self.task_projection.projection);
        } else if !start.has_exited() && !start.is_in_sector(state) {
            start.reset();
        }
    }

    // ---- Punktliste ----

    /// `OrderedTask::SetNeighbours`.
    fn set_neighbours(&mut self, position: usize) {
        let mut prev: Option<Rc<OrderedTaskPoint>> = None;
        let mut next: Option<Rc<OrderedTaskPoint>> = None;

        if position >= self.task_points.len() {
            return;
        }

        if position > 0 {
            prev = Some(self.task_points[position - 1].clone());
        }
        if position + 1 < self.task_points.len() {
            next = Some(self.task_points[position + 1].clone());
        }

        self.task_points[position].set_neighbours(prev.clone(), next.clone());

        if position == 0 {
            for tp in &self.optional_start_points {
                tp.set_neighbours(prev.clone(), next.clone());
            }
        }
    }

    /// `OrderedTask::GetAATTaskPoint`.
    pub fn get_aat_task_point(&self, tp_index: usize) -> Option<&Rc<OrderedTaskPoint>> {
        if tp_index >= self.task_points.len() {
            return None;
        }
        if self.task_points[tp_index].get_type() == TaskPointType::AAT {
            Some(&self.task_points[tp_index])
        } else {
            None
        }
    }

    /// `OrderedTask::ScanStartFinish`.
    fn scan_start_finish(&mut self) -> bool {
        if self.task_points.is_empty() {
            self.taskpoint_start = None;
            self.taskpoint_finish = None;
            return false;
        }

        self.taskpoint_start = if self.task_points[0].get_type() == TaskPointType::START {
            Some(self.task_points[0].clone())
        } else {
            None
        };

        let last = self.task_points.len() - 1;
        self.taskpoint_finish =
            if self.task_points.len() > 1 && self.task_points[last].get_type() == TaskPointType::FINISH
            {
                Some(self.task_points[last].clone())
            } else {
                None
            };

        self.has_start() && self.has_finish()
    }

    /// `OrderedTask::Remove`.
    pub fn remove(&mut self, position: u32) -> bool {
        let position = position as usize;
        if position >= self.task_points.len() {
            return false;
        }

        let active = self.base.active_task_point as usize;
        if active > position || (active > 0 && active == self.task_points.len() - 1) {
            self.base.active_task_point -= 1;
        }

        self.task_points.remove(position);

        if position < self.task_points.len() {
            self.set_neighbours(position);
        }
        if position != 0 {
            self.set_neighbours(position - 1);
        }

        true
    }

    /// `OrderedTask::RemoveOptionalStart`.
    pub fn remove_optional_start(&mut self, position: u32) -> bool {
        let position = position as usize;
        if position >= self.optional_start_points.len() {
            return false;
        }

        self.optional_start_points.remove(position);

        if self.task_points.len() > 1 {
            self.set_neighbours(0);
        }

        true
    }

    fn clone_of(&self, p: &OrderedTaskPoint) -> Rc<OrderedTaskPoint> {
        p.clone_point(&self.base.task_behaviour, &self.ordered_settings, None)
    }

    /// `OrderedTask::Append`.
    pub fn append(&mut self, new_tp: &OrderedTaskPoint) -> bool {
        if !self.task_points.is_empty()
            && (!new_tp.is_predecessor_allowed()
                || !self.task_points[self.task_points.len() - 1].is_successor_allowed())
        {
            return false;
        }

        let i = self.task_points.len();
        let c = self.clone_of(new_tp);
        self.task_points.push(c);

        if i > 0 {
            self.set_neighbours(i - 1);
        } else {
            self.last_min_location = new_tp.get_location();
        }
        self.set_neighbours(i);

        true
    }

    /// `OrderedTask::AppendOptionalStart`.
    pub fn append_optional_start(&mut self, new_tp: &OrderedTaskPoint) -> bool {
        let c = self.clone_of(new_tp);
        self.optional_start_points.push(c);
        if self.task_points.len() > 1 {
            self.set_neighbours(0);
        }
        true
    }

    /// `OrderedTask::Insert`.
    pub fn insert(&mut self, new_tp: &OrderedTaskPoint, position: u32) -> bool {
        let position = position as usize;
        if position >= self.task_points.len() {
            return self.append(new_tp);
        }

        if (position > 0 && !new_tp.is_predecessor_allowed())
            || !new_tp.is_successor_allowed()
            || (position > 0 && !self.task_points[position - 1].is_successor_allowed())
            || !self.task_points[position].is_predecessor_allowed()
        {
            return false;
        }

        if self.base.active_task_point as usize >= position {
            self.base.active_task_point += 1;
        }

        let c = self.clone_of(new_tp);
        self.task_points.insert(position, c);

        if position != 0 {
            self.set_neighbours(position - 1);
        }
        self.set_neighbours(position);
        self.set_neighbours(position + 1);

        true
    }

    /// `OrderedTask::Replace`.
    pub fn replace(&mut self, new_tp: &OrderedTaskPoint, position: u32) -> bool {
        let position = position as usize;
        if position >= self.task_points.len() {
            return false;
        }

        if self.task_points[position].equals(new_tp) {
            return true;
        }

        if (position > 0 && !new_tp.is_predecessor_allowed())
            || (position + 1 < self.task_points.len() && !new_tp.is_successor_allowed())
        {
            return false;
        }

        self.task_points[position] = self.clone_of(new_tp);

        if position != 0 {
            self.set_neighbours(position - 1);
        }
        self.set_neighbours(position);
        if position + 1 < self.task_points.len() {
            self.set_neighbours(position + 1);
        }

        true
    }

    /// `OrderedTask::ReplaceOptionalStart`.
    pub fn replace_optional_start(&mut self, new_tp: &OrderedTaskPoint, position: u32) -> bool {
        let position = position as usize;
        if position >= self.optional_start_points.len() {
            return false;
        }

        if self.optional_start_points[position].equals(new_tp) {
            return true;
        }

        self.optional_start_points[position] = self.clone_of(new_tp);
        self.set_neighbours(0);
        true
    }

    /// `OrderedTask::SetActiveTaskPoint`.
    pub fn set_active_task_point(&mut self, index: u32) {
        if index as usize >= self.task_points.len() || index == self.base.active_task_point {
            return;
        }

        self.task_advance.set_armed(false);
        self.base.active_task_point = index;
        self.base.force_full_update = true;
    }

    /// `OrderedTask::GetActiveTaskPoint`.
    pub fn get_active_task_point(&self) -> Option<&Rc<OrderedTaskPoint>> {
        self.task_points.get(self.base.active_task_point as usize)
    }

    /// `OrderedTask::IsValidTaskPoint`.
    pub fn is_valid_task_point(&self, index_offset: i32) -> bool {
        let index = self.base.active_task_point.wrapping_add(index_offset as u32);
        (index as usize) < self.task_points.len()
    }

    fn allow_incremental_boundary_stats(&self, aircraft: &AircraftState) -> bool {
        let active = self.base.active_task_point as usize;
        if active == 0 {
            return false;
        }

        if self.task_points[active].is_boundary_scored() {
            return true;
        }

        let in_sector = self.task_points[active].is_in_sector(aircraft)
            || self.task_points[active - 1].is_in_sector(aircraft);
        !in_sector
    }

    /// `OrderedTask::CalcMinTarget`.
    fn calc_min_target(
        &self,
        aircraft: &AircraftState,
        glide_polar: &GlidePolar,
        t_target: f64,
    ) -> f64 {
        if self.base.stats.has_targets {
            let t_rem = fdim(t_target, self.base.stats.total.time_elapsed);
            let mut bmt = TaskMinTarget::new(
                &self.task_points,
                self.base.active_task_point as usize,
                aircraft,
                &self.base.task_behaviour.glide,
                glide_polar,
                t_rem,
                self.taskpoint_start
                    .as_ref()
                    .expect("CalcMinTarget ohne Startpunkt"),
            );
            return bmt.search(0.0);
        }

        0.0
    }

    /// `OrderedTask::SetPointSearchMin` usw.
    pub fn set_point_search_min(&self, tp: usize, sol: &SearchPoint) {
        self.task_points[tp].set_search_min(sol);
    }

    fn set_tp_search_achieved(&self, tp: usize, sol: &SearchPoint) {
        if self.task_points[tp].has_sampled() {
            self.set_point_search_min(tp, sol);
        }
    }

    pub fn set_point_search_max(&self, tp: usize, sol: &SearchPoint) {
        self.task_points[tp].set_search_max(sol);
    }

    pub fn set_point_search_max_total(&self, tp: usize, sol: &SearchPoint) {
        self.task_points[tp].set_search_max_total(sol);
    }

    pub fn get_point_search_points(&self, tp: usize) -> geo_core::SearchPointVector {
        self.task_points[tp].get_search_points()
    }

    // ---- Verwaltung ----

    /// `OrderedTask::Clone`.
    pub fn clone_task(&self, tb: &TaskBehaviour) -> OrderedTask {
        let mut new_task = OrderedTask::new(tb);
        new_task.set_factory(self.factory_mode);
        new_task.ordered_settings = self.ordered_settings.clone();

        for tp in &self.task_points {
            new_task.append(tp);
        }
        for tp in &self.optional_start_points {
            new_task.append_optional_start(tp);
        }

        new_task.base.active_task_point = self.base.active_task_point;
        new_task.update_geometry();
        new_task.set_name(self.get_name());
        new_task
    }

    fn check_duplicate_waypoints_points(
        &mut self,
        waypoints: &dyn WaypointSource,
        is_task: bool,
    ) {
        let n = if is_task {
            self.task_points.len()
        } else {
            self.optional_start_points.len()
        };
        for i in 0..n {
            let cur = if is_task {
                self.task_points[i].clone()
            } else {
                self.optional_start_points[i].clone()
            };
            let wp = waypoints.check_exists_or_append(cur.get_waypoint_ptr());
            let new_tp = cur.clone_point(&self.base.task_behaviour, &self.ordered_settings, Some(wp));
            if is_task {
                self.replace(&new_tp, i as u32);
            } else {
                self.replace_optional_start(&new_tp, i as u32);
            }
        }
    }

    /// `OrderedTask::CheckDuplicateWaypoints`.
    pub fn check_duplicate_waypoints(&mut self, waypoints: &dyn WaypointSource) {
        self.check_duplicate_waypoints_points(waypoints, true);
        self.check_duplicate_waypoints_points(waypoints, false);
    }

    /// `OrderedTask::Commit`.
    pub fn commit(&mut self, that: &OrderedTask) -> bool {
        let mut modified = false;

        self.set_name(that.get_name());
        self.set_factory(that.factory_mode);
        self.set_ordered_task_settings(&that.ordered_settings);

        while self.task_size() > that.task_size() {
            self.remove(self.task_size() - 1);
            modified = true;
        }

        for i in 0..that.task_size() {
            if i >= self.task_size() {
                self.append(&that.task_points[i as usize]);
                modified = true;
            } else if !self.task_points[i as usize].equals(&that.task_points[i as usize]) {
                self.replace(&that.task_points[i as usize], i);
                modified = true;
            }
        }

        while self.optional_start_points.len() > that.optional_start_points.len() {
            self.remove_optional_start(self.optional_start_points.len() as u32 - 1);
            modified = true;
        }

        for i in 0..that.optional_start_points.len() {
            if i >= self.optional_start_points.len() {
                self.append_optional_start(&that.optional_start_points[i]);
                modified = true;
            } else if !self.optional_start_points[i].equals(&that.optional_start_points[i]) {
                self.replace_optional_start(&that.optional_start_points[i], i as u32);
                modified = true;
            }
        }

        if modified {
            self.update_geometry();
        }

        modified
    }

    /// `OrderedTask::RelocateOptionalStart`.
    pub fn relocate_optional_start(&mut self, position: u32, waypoint: WaypointPtr) -> bool {
        let position = position as usize;
        if position >= self.optional_start_points.len() {
            return false;
        }

        let c = self.optional_start_points[position].clone_point(
            &self.base.task_behaviour,
            &self.ordered_settings,
            Some(waypoint),
        );
        self.optional_start_points[position] = c;
        true
    }

    /// `OrderedTask::Relocate`.
    pub fn relocate(&mut self, position: u32, waypoint: WaypointPtr) -> bool {
        if position >= self.task_size() {
            return false;
        }

        let new_tp = self.task_points[position as usize].clone_point(
            &self.base.task_behaviour,
            &self.ordered_settings,
            Some(waypoint),
        );
        self.replace(&new_tp, position)
    }

    /// `OrderedTask::SetFactory`.
    pub fn set_factory(&mut self, the_factory: TaskFactoryType) {
        if self.factory_mode == the_factory {
            return;
        }

        if the_factory != TaskFactoryType::MIXED {
            AbstractTask::reset(self);
        }

        self.factory_mode = the_factory;
        task_factory::update_ordered_task_settings(self.factory_mode, &mut self.ordered_settings);
        self.propagate_ordered_task_settings();
    }

    /// `OrderedTask::SetOrderedTaskSettings`.
    pub fn set_ordered_task_settings(&mut self, ob: &OrderedTaskSettings) {
        self.ordered_settings = ob.clone();
        self.propagate_ordered_task_settings();
    }

    fn propagate_ordered_task_settings(&mut self) {
        for tp in &self.task_points {
            tp.set_ordered_task_settings(&self.ordered_settings);
        }
        for tp in &self.optional_start_points {
            tp.set_ordered_task_settings(&self.ordered_settings);
        }
    }

    /// `OrderedTask::GetFactoryTypes`.
    pub fn get_factory_types(&self, _all: bool) -> Vec<TaskFactoryType> {
        vec![
            TaskFactoryType::RACING,
            TaskFactoryType::AAT,
            TaskFactoryType::MAT,
            TaskFactoryType::FAI_GENERAL,
        ]
    }

    /// `OrderedTask::RemoveAllPoints`.
    pub fn remove_all_points(&mut self) {
        self.task_points.clear();
        self.optional_start_points.clear();
        self.base.active_task_point = 0;
        self.taskpoint_start = None;
        self.taskpoint_finish = None;
        self.base.force_full_update = true;
    }

    /// `OrderedTask::Clear`.
    pub fn clear(&mut self) {
        self.remove_all_points();
        self.clear_name();
        AbstractTask::reset(self);
        self.ordered_settings = self.base.task_behaviour.ordered_defaults.clone();
        task_factory::update_ordered_task_settings(self.factory_mode, &mut self.ordered_settings);
    }

    /// `OrderedTask::RotateOptionalStarts`.
    pub fn rotate_optional_starts(&mut self) {
        if self.is_empty() || self.optional_start_points.is_empty() {
            return;
        }
        self.select_optional_start(0);
    }

    /// `OrderedTask::SelectOptionalStart`.
    pub fn select_optional_start(&mut self, pos: u32) {
        let pos = pos as usize;

        let front = self.task_points[0].clone();
        self.optional_start_points.push(front);
        self.task_points[0] = self.optional_start_points[pos].clone();
        self.optional_start_points.remove(pos);

        self.set_neighbours(0);
        if self.task_points.len() > 1 {
            self.set_neighbours(1);
        }

        self.update_geometry();
    }

    /// `OrderedTask::UpdateSummary`.
    #[allow(clippy::field_reassign_with_default)] // Ablauf wie C++
    pub fn update_summary(&self, ordered_summary: &mut TaskSummary) {
        ordered_summary.clear();
        ordered_summary.active = self.base.active_task_point;

        let mut first = true;
        for tpp in &self.task_points {
            let tp: &OrderedTaskPoint = tpp;
            let mut tsp = TaskSummaryPoint::default();
            tsp.d_planned = tp.get_vector_planned().distance;
            if first {
                first = false;
                tsp.achieved = tp.has_exited();
            } else {
                tsp.achieved = tp.has_sampled();
            }
            ordered_summary.append(tsp);
        }

        if self.base.stats.total.remaining.is_defined() && self.base.stats.total.planned.is_defined()
        {
            ordered_summary.update(
                self.base.stats.total.remaining.get_distance(),
                self.base.stats.total.planned.get_distance(),
            );
        }
    }

    /// `OrderedTask::UpdateIdle`.
    pub fn update_idle_ordered(&mut self, state: &AircraftState, glide_polar: &GlidePolar) -> bool {
        let mut retval = self.update_idle_base(state, glide_polar);

        if self.has_start()
            && self.base.task_behaviour.optimise_targets_range
            && self.ordered_settings.aat_min_time > 0.0
        {
            // OrderedTask.cpp:633: aat_min_time + optimise_targets_margin ist
            // duration<unsigned> und laeuft bei Ueberlauf um.
            let t = (self.ordered_settings.aat_min_time as u32)
                .wrapping_add(self.base.task_behaviour.optimise_targets_margin as u32)
                as f64;
            self.calc_min_target(state, glide_polar, t);

            let active = self.base.active_task_point as usize;
            if self.base.task_behaviour.optimise_targets_bearing
                && self.task_points[active].get_type() == TaskPointType::AAT
                // Abweichung vom Original: ein Gebiet ohne Vorgaenger oder Nachfolger (Datei ohne Ziel)
                // fuehrt dort in AATIsoline zum Segfault; hier wird das Ziel nicht optimiert.
                && self.task_points[active].get_previous().is_some()
                && self.task_points[active].get_next().is_some()
            {
                let ap = self.task_points[active].clone();
                let mut tot = TaskOptTarget::new(
                    &self.task_points,
                    active,
                    state,
                    &self.base.task_behaviour.glide,
                    glide_polar,
                    &ap,
                    &self.task_projection.projection,
                    self.taskpoint_start.as_ref().expect("kein Startpunkt"),
                );
                tot.search(0.5);
            }

            retval = true;
        }

        retval
    }
}

impl OrderedTaskLike for OrderedTask {
    fn factory_is_unique(&self) -> bool {
        task_factory::is_unique(&self.task_points)
    }

    fn task_size(&self) -> u32 {
        self.task_points.len() as u32
    }

    fn planned_distance(&self, index: u32) -> f64 {
        self.task_points[index as usize].get_vector_planned().distance
    }

    fn point_location(&self, index: u32) -> GeoPoint {
        self.task_points[index as usize].get_location()
    }

    fn waypoint_id(&self, index: u32) -> u32 {
        self.task_points[index as usize].get_waypoint_ptr().id.get()
    }

    fn settings(&self) -> &OrderedTaskSettings {
        &self.ordered_settings
    }
}

impl AbstractTask for OrderedTask {
    fn base(&self) -> &AbstractTaskBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut AbstractTaskBase {
        &mut self.base
    }

    fn task_started(&self, soft: bool) -> bool {
        if let Some(start) = &self.taskpoint_start {
            if start.has_exited() {
                return true;
            }
            if soft && self.base.active_task_point > 0 {
                return true;
            }
        }
        false
    }

    /// `OrderedTask::CheckTask` (`GetFactory().Validate()`).
    fn check_task(&self) -> TaskValidationErrorSet {
        task_factory::validate(
            self.factory_mode,
            &self.task_points,
            self.has_start(),
            self.has_finish(),
            &|| FAITriangleValidator::validate(self),
        )
    }

    fn active_point_info(
        &self,
        location: &GeoPoint,
    ) -> Option<(GeoPoint, GeoVector, GeoVector, f64)> {
        self.get_active_task_point().map(|tp| {
            (
                tp.get_location_remaining(),
                tp.get_vector_remaining(location),
                tp.get_next_leg_vector(),
                tp.elevation(),
            )
        })
    }

    fn update_sample(
        &mut self,
        state: &AircraftState,
        _glide_polar: &GlidePolar,
        _full_update: bool,
    ) -> bool {

        let active = self.base.active_task_point as usize;
        self.base.stats.inside_oz =
            active < self.task_points.len() && self.task_points[active].is_in_sector(state);
        true
    }

    fn check_transitions(&mut self, state: &AircraftState, state_last: &AircraftState) -> bool {
        let start = match &self.taskpoint_start {
            Some(s) => s.clone(),
            None => return false,
        };

        start.scan_active(&self.task_points[self.base.active_task_point as usize]);

        if !state.flying {
            return false;
        }

        let n_task = self.task_points.len() as i32;
        if n_task == 0 {
            return false;
        }

        let bb_last = FlatBoundingBox::from_center(
            self.task_projection.projection.project_integer(&state_last.location),
            1,
        );
        let bb_now = FlatBoundingBox::from_center(
            self.task_projection.projection.project_integer(&state.location),
            1,
        );

        let last_started_time = self.base.stats.start.get_started_time();
        let last_finished = self.base.stats.task_finished;

        let t_min = std::cmp::max(0, self.base.active_task_point as i32 - 1);
        let t_max = std::cmp::min(n_task - 1, self.base.active_task_point as i32);

        let mut full_update = false;

        let mut i = t_min;
        while i <= t_max {
            let mut transition_enter = false;
            let mut transition_exit = false;

            if i == 0 {
                full_update |= self.check_transition_optional_start(
                    state,
                    state_last,
                    &bb_now,
                    &bb_last,
                    &mut transition_enter,
                    &mut transition_exit,
                );
            }

            let point = self.task_points[i as usize].clone();
            full_update |= self.check_transition_point(
                &point,
                state,
                state_last,
                &bb_now,
                &bb_last,
                &mut transition_enter,
                &mut transition_exit,
                i == 0,
            );

            if i == self.base.active_task_point as i32 {
                let last_request_armed = self.task_advance.need_to_arm();

                let point = self.task_points[i as usize].clone();
                if self.task_advance.check_ready_to_advance(
                    &point,
                    state,
                    transition_enter,
                    transition_exit,
                ) {
                    self.task_advance.set_armed(false);

                    if i + 1 < n_task {
                        i += 1;

                        self.set_active_task_point(i as u32);
                        // OrderedTask.cpp:512: Mitglied taskpoint_start (nach SelectOptionalStart neu gesetzt)
                        self.taskpoint_start
                            .as_ref()
                            .expect("Startpunkt")
                            .scan_active(&self.task_points[self.base.active_task_point as usize]);

                        if let Some(ev) = &self.base.task_events {
                            ev.borrow_mut()
                                .active_advanced(&self.task_points[i as usize].waypoint, i);
                        }

                        full_update = true;
                    }
                } else if !last_request_armed && self.task_advance.need_to_arm()
                    && let Some(ev) = &self.base.task_events {
                        ev.borrow_mut().request_arm(&self.task_points[i as usize].waypoint);
                    }
            }

            i += 1;
        }

        self.base.stats.need_to_arm = self.task_advance.need_to_arm();

        // OrderedTask.cpp:529: Mitglied taskpoint_start, nicht der Zeiger vom Funktionsanfang
        let start = self.taskpoint_start.clone().expect("Startpunkt");
        start.scan_active(&self.task_points[self.base.active_task_point as usize]);

        self.base.stats.task_finished = self
            .taskpoint_finish
            .as_ref()
            .is_some_and(|f| f.has_entered());

        if self.task_started(false) {
            let start_state = start.get_exited_state();
            self.base.stats.start.set_started(&start_state);

            if let Some(fin) = &self.taskpoint_finish {
                fin.set_fai_finish_height(start_state.altitude - 1000.0);
            }
        }

        if let Some(ev) = &self.base.task_events {
            if self.base.stats.start.get_started_time() > last_started_time {
                ev.borrow_mut().task_start();
            }
            if self.base.stats.task_finished && !last_finished {
                ev.borrow_mut().task_finish();
            }
        }

        full_update
    }

    fn calc_best_mc(
        &self,
        state_now: &AircraftState,
        glide_polar: &GlidePolar,
        best: &mut f64,
    ) -> bool {
        let mut bmc = TaskBestMc::new(
            &self.task_points,
            self.base.active_task_point as usize,
            state_now,
            &self.base.task_behaviour.glide,
            glide_polar,
            0.0,
        );
        bmc.search_result(glide_polar.get_mc(), best)
    }

    fn calc_required_glide(&self, state_now: &AircraftState, glide_polar: &GlidePolar) -> f64 {
        let mut bgr = TaskGlideRequired::new(
            &self.task_points,
            self.base.active_task_point as usize,
            state_now,
            &self.base.task_behaviour.glide,
            glide_polar,
        );
        bgr.search(0.0)
    }

    fn calc_cruise_efficiency(
        &self,
        aircraft: &AircraftState,
        glide_polar: &GlidePolar,
        val: &mut f64,
    ) -> bool {
        if self.allow_incremental_boundary_stats(aircraft) {
            let mut bce = TaskCruiseEfficiency::new(
                &self.task_points,
                self.base.active_task_point as usize,
                aircraft,
                &self.base.task_behaviour.glide,
                glide_polar,
            );
            *val = bce.search(1.0);
            true
        } else {
            *val = 1.0;
            false
        }
    }

    fn calc_effective_mc(
        &self,
        aircraft: &AircraftState,
        glide_polar: &GlidePolar,
        val: &mut f64,
    ) -> bool {
        if self.allow_incremental_boundary_stats(aircraft) {
            let mut bce = TaskEffectiveMacCready::new(
                &self.task_points,
                self.base.active_task_point as usize,
                aircraft,
                &self.base.task_behaviour.glide,
                glide_polar,
            );
            *val = bce.search(glide_polar.get_mc());
            true
        } else {
            *val = glide_polar.get_mc();
            false
        }
    }

    fn calc_gradient(&self, state: &AircraftState) -> f64 {
        if self.task_points.is_empty() {
            return 0.0;
        }

        let mut distance = 0.0;
        for tp in &self.task_points {
            distance += tp.get_vector_remaining(&state.location).distance;
        }

        if distance <= 0.0 {
            return 0.0;
        }

        (state.altitude - self.task_points[self.task_points.len() - 1].elevation()) / distance
    }

    fn scan_total_start_time(&mut self) -> TimeStamp {
        if self.task_points.is_empty() {
            return TimeStamp::undefined();
        }
        self.task_points[0].get_scored_state().time
    }

    fn scan_leg_start_time(&mut self) -> TimeStamp {
        if self.base.active_task_point > 0 {
            return self.task_points[self.base.active_task_point as usize - 1]
                .get_scored_state()
                .time;
        }
        TimeStamp::undefined()
    }

    fn scan_distance_nominal(&self) -> f64 {
        if self.task_points.is_empty() {
            return 0.0;
        }

        let start = &self.task_points[0];
        let mut d = start.scan_distance_nominal();
        let mut radius = cylinder_radius_or_minus_one(start);
        if radius > 0.0 && radius < d {
            d -= radius;
        }

        let finish = &self.task_points[self.task_points.len() - 1];
        radius = cylinder_radius_or_minus_one(finish);
        if radius > 0.0 && radius < d {
            d -= radius;
        }

        d
    }

    fn scan_distance_planned(&mut self) -> f64 {
        if self.task_points.is_empty() {
            0.0
        } else {
            self.task_points[0].scan_distance_planned()
        }
    }

    fn scan_distance_remaining(&mut self, location: &GeoPoint) -> f64 {
        if self.task_points.is_empty() {
            0.0
        } else {
            self.task_points[0].scan_distance_remaining(location)
        }
    }

    fn scan_distance_scored(&mut self, location: &GeoPoint) -> f64 {
        if self.task_points.is_empty() {
            0.0
        } else {
            self.task_points[0].scan_distance_scored(location)
        }
    }

    fn scan_distance_travelled(&mut self, location: &GeoPoint) -> f64 {
        if self.task_points.is_empty() {
            0.0
        } else {
            self.task_points[0].scan_distance_travelled(location)
        }
    }

    fn scan_distance_min_max(
        &mut self,
        location: &GeoPoint,
        force: bool,
        dmin: &mut f64,
        dmax: &mut f64,
    ) {
        if force {
            *dmax = self.scan_distance_max();
        }
        *dmin = self.scan_distance_min(location, force);
    }

    fn scan_distance_max_total(&mut self) -> f64 {
        self.scan_distance_max_total_impl()
    }

    fn glide_solution_remaining(
        &mut self,
        aircraft: &AircraftState,
        polar: &GlidePolar,
        total: &mut GlideResult,
        leg: &mut GlideResult,
    ) {
        if !aircraft.location.is_valid() || self.task_points.is_empty() {
            total.reset();
            leg.reset();
            return;
        }

        let mut tm = TaskMacCreadyRemaining::new(
            &self.task_points,
            self.base.active_task_point as usize,
            &self.base.task_behaviour.glide,
            polar,
            true,
        );
        *total = tm.glide_solution(aircraft);
        *leg = tm.get_active_solution().clone();
    }

    fn glide_solution_travelled(
        &mut self,
        aircraft: &AircraftState,
        glide_polar: &GlidePolar,
        total: &mut GlideResult,
        leg: &mut GlideResult,
    ) {
        if !aircraft.location.is_valid() || self.task_points.is_empty() {
            total.reset();
            leg.reset();
            return;
        }

        let mut tm = TaskMacCreadyTravelled::new(
            &self.task_points,
            self.base.active_task_point as usize,
            &self.base.task_behaviour.glide,
            glide_polar,
        );
        *total = tm.glide_solution(aircraft);
        *leg = tm.get_active_solution().clone();
    }

    fn glide_solution_planned(
        &mut self,
        aircraft: &AircraftState,
        glide_polar: &GlidePolar,
        total: &mut GlideResult,
        leg: &mut GlideResult,
        total_remaining_effective: &mut DistanceStat,
        leg_remaining_effective: &mut DistanceStat,
        solution_remaining_total: &GlideResult,
        solution_remaining_leg: &GlideResult,
    ) {
        if self.task_points.is_empty() {
            total.reset();
            leg.reset();
            total_remaining_effective.reset();
            leg_remaining_effective.reset();
            return;
        }

        let mut tm = TaskMacCreadyTotal::new(
            &self.task_points,
            self.base.active_task_point as usize,
            &self.base.task_behaviour.glide,
            glide_polar,
        );
        *total = tm.glide_solution(aircraft);
        *leg = tm.get_active_solution().clone();

        if solution_remaining_total.is_ok() {
            total_remaining_effective
                .set_distance(tm.effective_distance(solution_remaining_total.time_elapsed));
        } else {
            total_remaining_effective.reset();
        }

        if solution_remaining_leg.is_ok() {
            leg_remaining_effective
                .set_distance(tm.effective_leg_distance(solution_remaining_leg.time_elapsed));
        } else {
            leg_remaining_effective.reset();
        }
    }

    fn is_scored(&self) -> bool {
        self.get_factory_constraints().task_scored
    }

    /// `OrderedTask::Reset`.
    fn reset(&mut self) {
        for i in &self.task_points {
            i.reset();
        }
        for i in &self.optional_start_points {
            i.reset();
        }

        self.base.reset();

        self.base.stats.task_finished = false;
        self.base.stats.start.reset();
        self.task_advance.reset();

        self.set_active_task_point(0);

        self.update_stats_geometry();
    }

    fn update_idle(&mut self, state: &AircraftState, glide_polar: &GlidePolar) -> bool {
        self.update_idle_ordered(state, glide_polar)
    }
}
