// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::FlatGeoPoint;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct AFlatGeoPoint {
    pub point: FlatGeoPoint,
    pub altitude: i32,
}

impl AFlatGeoPoint {
    pub const fn new(x: i32, y: i32, altitude: i32) -> Self {
        Self { point: FlatGeoPoint::new(x, y), altitude }
    }

    pub const fn from_point(p: FlatGeoPoint, altitude: i32) -> Self {
        Self { point: p, altitude }
    }

    pub fn round_location(&mut self) {
        self.point.x = self.point.x >> 2 << 2;
        self.point.y = self.point.y >> 2 << 2;
    }

    pub fn sort(&self, sp: &AFlatGeoPoint) -> bool {
        if !self.point.sort(&sp.point) {
            false
        } else if self.point == sp.point {
            self.altitude > sp.altitude
        } else {
            true
        }
    }
}
