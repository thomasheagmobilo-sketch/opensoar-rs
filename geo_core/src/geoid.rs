// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::GeoPoint;

pub mod egm96 {
    use math_core::{Angle, iround};

    use super::GeoPoint;

    const EGM96SIZE: i32 = 16200;
    const EGM96S_DEM: &[u8; 16200] = include_bytes!("../data/egm96s.dem");

    pub fn lookup_separation(pt: &GeoPoint) -> f64 {
        let ilat = iround((Angle::quarter_circle() - pt.latitude).half().degrees_value());
        let ilon = iround(pt.longitude.as_bearing().half().degrees_value());

        let offset = ilat * 180 + ilon;
        if offset >= EGM96SIZE {
            return 0.0;
        }
        if offset < 0 {
            return 0.0;
        }

        (EGM96S_DEM[offset as usize] as i32 - 127) as f64
    }
}
