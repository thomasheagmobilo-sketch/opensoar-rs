// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::{GeoPoint, GeoVector};
use math_core::Angle;

#[derive(Clone, Debug, Default)]
pub struct Boundary {
    pub points: Vec<GeoPoint>,
}

impl Boundary {
    pub fn new() -> Self {
        Self { points: Vec::new() }
    }

    pub fn push_front(&mut self, point: GeoPoint) {
        self.points.insert(0, point);
    }

    #[allow(clippy::assign_op_pattern)] // bitgleich zu C++: Ausdruck wie Original
    pub fn generate_arc_excluding(
        &mut self,
        center: GeoPoint,
        radius: f64,
        start_radial: Angle,
        end_radial: Angle,
    ) {
        let steps: u32 = 20;
        let delta = Angle::full_circle() / steps as f64;
        let start = start_radial.as_bearing();
        let mut end = end_radial.as_bearing();
        if end <= start + Angle::full_circle() / 512.0 {
            end = end + Angle::full_circle();
        }

        let mut bearing = start + delta;
        while bearing < end {
            let point = GeoVector::new(radius, bearing).end_point(&center);
            self.push_front(point);
            bearing += delta;
        }
    }

    #[allow(clippy::len_without_is_empty)] // API 1:1 zu C++
    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, GeoPoint> {
        self.points.iter()
    }

}
