// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::fai_triangle_rules::FAITriangleRules;
use crate::ordered::settings::OrderedTaskSettings;
use geo_core::GeoPoint;

pub trait OrderedTaskLike {
    fn factory_is_unique(&self) -> bool;
    fn task_size(&self) -> u32;
    fn planned_distance(&self, index: u32) -> f64;
    fn point_location(&self, index: u32) -> GeoPoint;
    fn waypoint_id(&self, index: u32) -> u32;
    fn settings(&self) -> &OrderedTaskSettings;
}

pub struct FAITriangleValidator;

impl FAITriangleValidator {
    pub fn validate(task: &dyn OrderedTaskLike) -> bool {
        if !task.factory_is_unique() {
            return false;
        }

        if task.task_size() != 4 {
            return false;
        }

        let d1 = task.planned_distance(1);
        let d2 = task.planned_distance(2);
        let d3 = task.planned_distance(3);

        FAITriangleRules::test_distances(d1, d2, d3, &task.settings().fai_triangle)
    }
}
