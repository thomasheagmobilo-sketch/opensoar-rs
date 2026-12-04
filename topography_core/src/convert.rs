// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/Convert.hpp
use crate::mapprimitive::RectObj;
use geo_core::geo_bounds::GeoBounds;
use geo_core::GeoPoint;
use math_core::Angle;

/// ImportRect
pub fn import_rect(r: &RectObj) -> GeoBounds {
    GeoBounds::from_nw_se(
        GeoPoint::new(Angle::degrees(r.minx), Angle::degrees(r.maxy)),
        GeoPoint::new(Angle::degrees(r.maxx), Angle::degrees(r.miny)),
    )
}

/// ConvertRect
pub fn convert_rect(br: &GeoBounds) -> RectObj {
    RectObj {
        minx: br.get_west().degrees_value(),
        maxx: br.get_east().degrees_value(),
        miny: br.get_south().degrees_value(),
        maxy: br.get_north().degrees_value(),
    }
}
