// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::points::TaskWaypoint;
use crate::task_type::TaskType;
use engine_glide::{AircraftState, GlidePolar};

pub trait TaskInterface {
    fn get_type(&self) -> TaskType;
    fn task_size(&self) -> u32;
    fn set_active_task_point(&mut self, new_index: u32);
    fn get_active_task_point(&self) -> Option<&TaskWaypoint>;
    fn is_valid_task_point(&self, index_offset: i32) -> bool;
    fn update(
        &mut self,
        state_now: &AircraftState,
        state_last: &AircraftState,
        glide_polar: &GlidePolar,
    ) -> bool;
    fn update_idle(&mut self, state_now: &AircraftState, glide_polar: &GlidePolar) -> bool;
}
