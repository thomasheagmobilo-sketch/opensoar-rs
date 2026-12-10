// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Task/ProtectedTaskManager.{hpp,cpp} als einfache besitzende Hülle ohne Guard/Thread:
//! jede Operation ruft synchron den `TaskManager` auf. `TaskSave`/`TaskSaveDefault` sind im Original nur
//! deklariert (keine Definition) und fehlen hier ebenso; `GetTerrainBase` ebenso (nur Deklaration).

use std::cell::RefCell;
use std::rc::Rc;

use basis_core::RoughTimeSpan;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::ordered::settings::OrderedTaskSettings;
use engine_task::ordered::task_advance::{AdvanceState, TaskAdvance};
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::task_manager::{ActiveTask, TaskManager};
use engine_task::unordered::abort_intersection_test::AbortIntersectionTest;
use engine_task::waypoint::WaypointPtr;
use geo_core::AGeoPoint;

use engine_route::reach_result::Validity;

use crate::protected_route_planner::{ProtectedRoutePlanner, ReachState};

/// `ReachIntersectionTest`: fragt die Reach-Felder des Routenplaners.
pub struct ReachIntersectionTest {
    route: RefCell<Option<Rc<RefCell<ReachState>>>>,
}

impl ReachIntersectionTest {
    pub fn new() -> Self {
        Self { route: RefCell::new(None) }
    }

    pub fn set_route(&self, route: Option<Rc<RefCell<ReachState>>>) {
        *self.route.borrow_mut() = route;
    }
}

impl Default for ReachIntersectionTest {
    fn default() -> Self {
        Self::new()
    }
}

impl AbortIntersectionTest for ReachIntersectionTest {
    fn intersects(&self, destination: &AGeoPoint) -> bool {
        let route = self.route.borrow();
        let Some(route) = route.as_ref() else { return false };
        let Some(result) = route.borrow().find_positive_arrival(destination) else { return false };
        // we use find_positive_arrival here instead of is_inside, because may use
        // arrival height for sorting later
        result.terrain_valid == Validity::UNREACHABLE
            || (result.terrain_valid == Validity::VALID && (result.terrain as f64) < destination.altitude)
    }
}

pub struct ProtectedTaskManager {
    task_manager: TaskManager,
    task_behaviour: TaskBehaviour,
    intersection_test: Rc<ReachIntersectionTest>,
}

impl ProtectedTaskManager {
    pub fn new(task_manager: TaskManager, tb: &TaskBehaviour) -> Self {
        Self { task_manager, task_behaviour: tb.clone(), intersection_test: Rc::new(ReachIntersectionTest::new()) }
    }

    /// Lesezugriff (`Lease`).
    pub fn lease(&self) -> &TaskManager {
        &self.task_manager
    }

    /// Schreibzugriff (`ExclusiveLease`).
    pub fn exclusive_lease(&mut self) -> &mut TaskManager {
        &mut self.task_manager
    }

    pub fn set_glide_polar(&mut self, glide_polar: &GlidePolar) {
        self.task_manager.set_glide_polar(glide_polar);
    }

    pub fn set_start_time_span(&mut self, open_time_span: &RoughTimeSpan) {
        let mut otb: OrderedTaskSettings = self.task_manager.get_ordered_task().get_ordered_task_settings().clone();
        otb.start_constraints.open_time_span = *open_time_span;
        self.task_manager.set_ordered_task_settings(&otb);
    }

    pub fn set_pev_start_times(&mut self, start: i64, begin: i64, end: i64) {
        let mut otb: OrderedTaskSettings = self.task_manager.get_ordered_task().get_ordered_task_settings().clone();
        otb.start_constraints.pev_start = start;
        otb.start_constraints.pev_open = begin;
        otb.start_constraints.pev_closed = end;
        self.task_manager.set_ordered_task_settings(&otb);
    }

    pub fn get_ordered_task_settings(&self) -> OrderedTaskSettings {
        self.task_manager.get_ordered_task().get_ordered_task_settings().clone()
    }

    pub fn get_active_waypoint(&self) -> Option<WaypointPtr> {
        let tp = match self.task_manager.get_active_task() {
            ActiveTask::None => return None,
            ActiveTask::Ordered => self.task_manager.get_ordered_task().get_active_task_point(),
            ActiveTask::Abort => self.task_manager.get_abort_task().abort().get_active_task_point(),
            ActiveTask::Goto => self.task_manager.get_goto_task().get_active_task_point(),
        };
        tp.map(|p| p.get_waypoint_ptr())
    }

    pub fn target_lock(&mut self, index: u32, do_lock: bool) -> bool {
        self.task_manager.target_lock(index, do_lock)
    }

    pub fn increment_active_task_point(&mut self, offset: i32) {
        self.task_manager.increment_active_task_point(offset);
    }

    pub fn increment_active_task_point_arm(&mut self, offset: i32) {
        let state = self.task_manager.set_task_advance().get_state();
        let mut advance = false;
        match state {
            AdvanceState::MANUAL | AdvanceState::AUTO => {
                self.task_manager.increment_active_task_point(offset);
                advance = true;
            }
            AdvanceState::START_DISARMED | AdvanceState::TURN_DISARMED => {
                if offset > 0 {
                    self.task_manager.set_task_advance().set_armed(true);
                } else {
                    self.task_manager.increment_active_task_point(offset);
                    advance = true;
                }
            }
            AdvanceState::START_ARMED | AdvanceState::TURN_ARMED => {
                if offset > 0 {
                    self.task_manager.increment_active_task_point(offset);
                    advance = true;
                } else {
                    self.task_manager.set_task_advance().set_armed(false);
                }
            }
        }
        // forget that we have visited that waypoint already
        if advance
            && let Some(nextwp) = self.task_manager.get_ordered_task().get_active_task_point().filter(|n| n.has_entered())
        {
            nextwp.reset();
        }
    }

    pub fn do_goto(&mut self, wp: WaypointPtr) -> bool {
        self.task_manager.do_goto(wp)
    }

    pub fn task_clone(&self) -> OrderedTask {
        self.task_manager.clone_ordered(&self.task_behaviour)
    }

    pub fn task_commit(&mut self, that: &OrderedTask) -> bool {
        self.task_manager.commit(that)
    }

    pub fn reset(&mut self) {
        self.task_manager.reset();
    }

    pub fn reset_task(&mut self) {
        self.task_manager.reset_task();
    }

    /// `SetRoutePlanner(route)`; `None` = nullptr (Test meldet dann immer "schneidet nicht").
    pub fn set_route_planner(&mut self, route: Option<&ProtectedRoutePlanner<'_>>) {
        self.intersection_test.set_route(route.map(|r| r.reach_state()));
        let t: Rc<dyn AbortIntersectionTest> = self.intersection_test.clone();
        self.task_manager.set_intersection_test(Some(t));
    }
}

impl Drop for ProtectedTaskManager {
    fn drop(&mut self) {
        self.task_manager.set_intersection_test(None); // de-register
    }
}
