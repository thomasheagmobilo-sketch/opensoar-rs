// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::{GeoBounds, GeoPoint};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoQuadrilateral {
    pub top_left: GeoPoint,
    pub top_right: GeoPoint,
    pub bottom_left: GeoPoint,
    pub bottom_right: GeoPoint,
}

impl GeoQuadrilateral {
    pub const fn undefined() -> Self {
        Self {
            top_left: GeoPoint::invalid(),
            top_right: GeoPoint::invalid(),
            bottom_left: GeoPoint::invalid(),
            bottom_right: GeoPoint::invalid(),
        }
    }

    pub fn is_defined(&self) -> bool {
        self.top_left.is_valid()
    }

    pub fn check(&self) -> bool {
        self.top_left.check() && self.top_right.check() &&
            self.bottom_left.check() && self.bottom_right.check()
    }

    pub fn get_bounds(&self) -> GeoBounds {
        let mut min_longitude = self.top_left.longitude;
        let mut max_longitude = self.top_left.longitude;
        for pt in [self.top_right, self.bottom_left, self.bottom_right] {
            if pt.longitude < min_longitude {
                min_longitude = pt.longitude;
            } else if max_longitude < pt.longitude {
                max_longitude = pt.longitude;
            }
        }

        let mut min_latitude = self.top_left.latitude;
        let mut max_latitude = self.top_left.latitude;
        for pt in [self.top_right, self.bottom_left, self.bottom_right] {
            if pt.latitude < min_latitude {
                min_latitude = pt.latitude;
            } else if max_latitude < pt.latitude {
                max_latitude = pt.latitude;
            }
        }

        GeoBounds::from_nw_se(
            GeoPoint::new(min_longitude, max_latitude),
            GeoPoint::new(max_longitude, min_latitude),
        )
    }
}
