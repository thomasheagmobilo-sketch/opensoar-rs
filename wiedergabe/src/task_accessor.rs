// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `Replay/TaskAccessor.hpp`

use engine_glide::GlidePolar;
use engine_task::task_manager::TaskManager;
use engine_task::ordered::OrderedTaskPoint;
use engine_task::points::TaskPointExt;
use engine_task::stats::ElementStat;
use engine_task::task_manager::ActiveTask;
use geo_core::GeoPoint;
use std::rc::Rc;

pub struct TaskAccessor<'a> {
    task_manager: &'a mut TaskManager,
    floor_alt: f64,
}

impl<'a> TaskAccessor<'a> {
    pub fn new(task_manager: &'a mut TaskManager, floor_alt: f64) -> Self {
        Self { task_manager, floor_alt }
    }

    /// `task->TaskSize()` der aktiven Aufgabe; `None` = keine aktive Aufgabe (nullptr).
    fn active_size(&self) -> Option<u32> {
        match self.task_manager.get_active_task() {
            ActiveTask::None => None,
            ActiveTask::Ordered => Some(self.task_manager.get_ordered_task().task_size()),
            ActiveTask::Abort => Some(self.task_manager.get_abort_task().abort().task_size()),
            ActiveTask::Goto => Some(self.task_manager.get_goto_task().task_size()),
        }
    }

    /// `task->GetActiveTaskPoint()` der aktiven Aufgabe.
    fn active_point(&self) -> Option<&Rc<OrderedTaskPoint>> {
        match self.task_manager.get_active_task() {
            ActiveTask::None => None,
            ActiveTask::Ordered => self.task_manager.get_ordered_task().get_active_task_point(),
            ActiveTask::Abort => self.task_manager.get_abort_task().abort().get_active_task_point(),
            ActiveTask::Goto => self.task_manager.get_goto_task().get_active_task_point(),
        }
    }

    pub fn is_ordered(&self) -> bool {
        self.task_manager.get_active_task() == ActiveTask::Ordered
    }

    pub fn is_empty(&self) -> bool {
        match self.active_size() {
            None => true,
            Some(n) => n == 0,
        }
    }

    pub fn is_finished(&self) -> bool {
        self.task_manager.get_ordered_task().get_stats().task_finished
    }

    pub fn is_started(&self) -> bool {
        self.task_manager.get_ordered_task().get_stats().start.has_started()
    }

    pub fn get_random_oz_point(&self, index: u32, noise: f64) -> GeoPoint {
        self.task_manager.random_point_in_task(index, noise)
    }

    pub fn size(&self) -> u32 {
        self.active_size().unwrap_or(0)
    }

    pub fn has_entered(&self, index: u32) -> bool {
        if !self.is_ordered() {
            return true;
        }
        let o_task = self.task_manager.get_ordered_task();
        // IsValidIndex(i): i < task_points.size()
        (index as usize) < o_task.get_points().len() && o_task.get_task_point(index as usize).has_entered()
    }

    pub fn get_leg_stats(&self) -> &ElementStat {
        &self.task_manager.get_stats().current_leg
    }

    pub fn get_target_height(&self) -> f64 {
        if let Some(point) = self.active_point() {
            let elevation = TaskPointExt::get_elevation(point.as_ref());
            // std::max(floor_alt, elevation): erster Wert gewinnt bei Gleichheit
            return if self.floor_alt < elevation { elevation } else { self.floor_alt };
        }
        self.floor_alt
    }

    pub fn get_remaining_altitude_difference(&self) -> f64 {
        self.task_manager.get_stats().total.solution_remaining.altitude_difference
    }

    pub fn get_glide_polar(&self) -> &GlidePolar {
        self.task_manager.get_glide_polar()
    }

    pub fn set_active_task_point(&mut self, index: u32) {
        self.task_manager.set_active_task_point(index);
    }

    pub fn get_active_task_point_index(&self) -> u32 {
        self.task_manager.get_active_task_point_index()
    }
}
