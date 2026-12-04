// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::points::TaskWaypoint;

pub trait TaskEvents {
    fn enter_transition(&mut self, _tp: &TaskWaypoint);
    fn exit_transition(&mut self, _tp: &TaskWaypoint);
    fn active_advanced(&mut self, _tp: &TaskWaypoint, _i: i32);
    fn request_arm(&mut self, _tp: &TaskWaypoint);
    fn task_start(&mut self);
    fn task_finish(&mut self);
}
