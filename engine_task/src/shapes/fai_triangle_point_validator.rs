// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::fai_triangle_rules::FAITriangleRules;
use super::fai_triangle_settings::FAITriangleSettings;
use super::fai_triangle_task::OrderedTaskLike;
use crate::waypoint::Waypoint;
use geo_core::GeoPoint;
use math_core::Angle;

const MIN_FAI_LEG: f64 = 2000.0;
const MIN_FAI_ANGLE: Angle = Angle::degrees(31.5);
const MAX_FAI_ANGLE: Angle = Angle::degrees(114.0);

pub struct FAITrianglePointValidator<'a> {
    task: Option<&'a dyn OrderedTaskLike>,
    t_index: u32,
    t_size: u32,
    leg1: f64,
    leg2: f64,
    leg3: f64,
    fai_triangle_point_invalid: bool,
}

impl<'a> FAITrianglePointValidator<'a> {
    pub fn new(task: Option<&'a dyn OrderedTaskLike>, index: u32) -> Self {
        let mut t_size = 0;
        let mut leg1 = 0.0;
        let mut leg2 = 0.0;
        let mut leg3 = 0.0;

        if let Some(task) = task {
            t_size = task.task_size();
            leg1 = if t_size > 1 { task.planned_distance(1) } else { 0.0 };
            leg2 = if t_size > 2 { task.planned_distance(2) } else { 0.0 };
            leg3 = if t_size > 3 { task.planned_distance(3) } else { 0.0 };
        }

        let fai_triangle_point_invalid = t_size > 4 || index > 3;

        Self {
            task,
            t_index: index,
            t_size,
            leg1,
            leg2,
            leg3,
            fai_triangle_point_invalid,
        }
    }

    fn test_fai_triangle(d1: f64, d2: f64, d3: f64, settings: &FAITriangleSettings) -> bool {
        if d1 < MIN_FAI_LEG || d2 < MIN_FAI_LEG || d3 < MIN_FAI_LEG {
            return false;
        }

        FAITriangleRules::test_distances(d1, d2, d3, settings)
    }

    fn is_fai_angle(p0: GeoPoint, p1: GeoPoint, p2: GeoPoint, right: bool) -> bool {
        let a01 = p0.bearing(&p1);
        let a21 = p2.bearing(&p1);
        let diff = (a01 - a21).as_delta();

        if right {
            diff > MIN_FAI_ANGLE && diff < MAX_FAI_ANGLE
        } else {
            diff < -MIN_FAI_ANGLE && diff > -MAX_FAI_ANGLE
        }
    }

    pub fn is_fai_triangle_point(&self, wp: &Waypoint, right: bool) -> bool {
        if self.fai_triangle_point_invalid {
            return false;
        }

        if self.t_size == 0 {
            return true;
        }

        let Some(task) = self.task else {
            return false;
        };

        let settings = &task.settings().fai_triangle;
        let p = wp.location;

        if self.t_index == 0 {
            match self.t_size {
                1 => return true,
                2 => return p.distance(&task.point_location(1)) > MIN_FAI_LEG,
                _ => {}
            }

            if !Self::is_fai_angle(p, task.point_location(1), task.point_location(2), right) {
                return false;
            }

            if self.t_size == 3 {
                return Self::test_fai_triangle(
                    p.distance(&task.point_location(1)),
                    self.leg2,
                    task.point_location(2).distance(&p),
                    settings,
                );
            } else if self.t_size == 4 {
                return wp.id.get() == task.waypoint_id(3)
                    && Self::test_fai_triangle(
                        p.distance(&task.point_location(1)),
                        self.leg2,
                        self.leg3,
                        settings,
                    );
            }
        }

        if self.t_index == 1 {
            if self.t_size <= 2 {
                return p.distance(&task.point_location(0)) > MIN_FAI_LEG;
            }

            if !Self::is_fai_angle(task.point_location(0), p, task.point_location(2), right) {
                return false;
            }

            if self.t_size == 3 {
                return Self::test_fai_triangle(
                    p.distance(&task.point_location(0)),
                    p.distance(&task.point_location(2)),
                    task.point_location(2).distance(&task.point_location(0)),
                    settings,
                );
            } else if self.t_size == 4 {
                return Self::test_fai_triangle(
                    p.distance(&task.point_location(0)),
                    p.distance(&task.point_location(2)),
                    self.leg3,
                    settings,
                );
            }
        }

        if self.t_index == 2 {
            if !Self::is_fai_angle(task.point_location(0), task.point_location(1), p, right) {
                return false;
            }

            if self.t_size < 4 {
                return Self::test_fai_triangle(
                    self.leg1,
                    p.distance(&task.point_location(1)),
                    p.distance(&task.point_location(0)),
                    settings,
                );
            } else {
                return task.waypoint_id(0) == task.waypoint_id(3)
                    && Self::test_fai_triangle(
                        self.leg1,
                        p.distance(&task.point_location(1)),
                        p.distance(&task.point_location(0)),
                        settings,
                    );
            }
        }

        // t_index == 3 (C++ :157); t_index > 3 liefert schon oben fai_triangle_point_invalid
        wp.id.get() == task.waypoint_id(0)
            && Self::test_fai_triangle(
                self.leg1,
                self.leg2,
                p.distance(&task.point_location(2)),
                settings,
            )
    }
}
