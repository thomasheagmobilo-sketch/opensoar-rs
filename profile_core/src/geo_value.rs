// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/GeoValue.cpp

use crate::cstr::at;
use crate::number_parser::parse_double;
use crate::numeric_value::format_f;
use crate::profile_map::ProfileMap;
use geo_core::GeoPoint;
use math_core::Angle;

impl ProfileMap {
    /// GetGeoPoint: "<lon> <lat>"
    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn get_geo_point(&self, key: &[u8]) -> Option<GeoPoint> {
        let p = self.get(key)?;
        let (longitude, e) = parse_double(p);
        if e == 0 || at(p, e) != b' ' || longitude < -180.0 || longitude > 180.0 {
            return None;
        }
        let p2 = &p[e + 1..];
        let (latitude, e2) = parse_double(p2);
        if e2 == 0 || at(p2, e2) != 0 || latitude < -90.0 || latitude > 90.0 {
            return None;
        }
        Some(GeoPoint::new(Angle::degrees(longitude), Angle::degrees(latitude)))
    }

    /// SetGeoPoint: "%f %f" (Längen- und Breitengrad in Grad)
    pub fn set_geo_point(&mut self, key: &[u8], value: &GeoPoint) {
        let mut buffer = format_f(value.longitude.degrees_value());
        buffer.push(b' ');
        buffer.extend_from_slice(&format_f(value.latitude.degrees_value()));
        self.set(key, &buffer);
    }
}
