// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{Angle, square, cathetus};
use crate::{GeoPoint, fai_sphere};

fn earth_distance(a: f64) -> Angle {
    if a <= 0.0 {
        return Angle::zero();
    }
    Angle::acos(1.0 - 2.0 * a)
}

pub fn distance_bearing_s_angle(loc1: &GeoPoint, loc2: &GeoPoint, distance_out: Option<&mut Angle>, bearing_out: Option<&mut Angle>) {
    // Original: assert(loc1.is_valid(), loc2.is_valid()); im Android-Release (NDEBUG) aus, es rechnet weiter (w31)

    let (sin_lat1, cos_lat1) = loc1.latitude.sin_cos();
    let (sin_lat2, cos_lat2) = loc2.latitude.sin_cos();

    let dlon = loc2.longitude - loc1.longitude;

    if let Some(d) = distance_out {
        let s1 = (loc2.latitude - loc1.latitude).accurate_half_sin();
        let s2 = dlon.accurate_half_sin();
        let a = square(s1) + cos_lat1 * cos_lat2 * square(s2);

        let distance2 = earth_distance(a);
        // Original: assert(!distance2.is_negative()); im Android-Release (NDEBUG) aus, es rechnet weiter (w31)
        *d = distance2;
    }

    if let Some(b) = bearing_out {
        let (sin_dlon, cos_dlon) = dlon.sin_cos();
        let y = sin_dlon * cos_lat2;
        let x = cos_lat1 * sin_lat2 - sin_lat1 * cos_lat2 * cos_dlon;

        *b = if x == 0.0 && y == 0.0 {
            Angle::zero()
        } else {
            Angle::from_xy(x, y).as_bearing()
        };
    }
}

pub fn distance_bearing_s_double(loc1: &GeoPoint, loc2: &GeoPoint) -> (f64, Option<Angle>) {
    let mut distance_angle = Angle::zero();
    let mut bearing = Angle::zero();
    distance_bearing_s_angle(loc1, loc2, Some(&mut distance_angle), Some(&mut bearing));
    let distance = fai_sphere::angle_to_earth_distance(distance_angle);
    (distance, Some(bearing))
}

pub fn find_latitude_longitude_s(loc: &GeoPoint, bearing: Angle, distance: f64) -> GeoPoint {
    // Original: assert(loc.is_valid(), distance >= 0.0); im Android-Release (NDEBUG) aus, es rechnet weiter (w31)

    if distance <= 0.0 {
        return *loc;
    }

    let distance_angle = fai_sphere::earth_distance_to_angle(distance);
    let (sin_distance, cos_distance) = distance_angle.sin_cos();
    let (sin_bearing, cos_bearing) = bearing.sin_cos();
    let (sin_latitude, cos_latitude) = loc.latitude.sin_cos();

    let mut loc_out = GeoPoint::zero();
    loc_out.latitude = Angle::asin(sin_latitude * cos_distance + cos_latitude * sin_distance * cos_bearing);
    loc_out.longitude = loc.longitude + Angle::from_xy(
        cos_distance - sin_latitude * loc_out.latitude.sin(),
        sin_bearing * sin_distance * cos_latitude
    );
    loc_out.normalize();
    loc_out
}

pub fn projected_distance_s(loc1: &GeoPoint, loc2: &GeoPoint, loc3: &GeoPoint) -> f64 {
    let mut dist_ad = Angle::zero();
    let mut crs_ad = Angle::zero();
    distance_bearing_s_angle(loc1, loc3, Some(&mut dist_ad), Some(&mut crs_ad));
    if !dist_ad.is_positive() {
        return 0.0;
    }

    let mut dist_ab = Angle::zero();
    let mut crs_ab = Angle::zero();
    distance_bearing_s_angle(loc1, loc2, Some(&mut dist_ab), Some(&mut crs_ab));
    if !dist_ab.is_positive() {
        return 0.0;
    }

    let sindist_ad = dist_ad.sin();
    let cross_track_distance = Angle::asin(sindist_ad * (crs_ad - crs_ab).sin());
    let (sin_xtd, cos_xtd) = cross_track_distance.sin_cos();

    let along_track_distance = Angle::asin(cathetus(sindist_ad, sin_xtd) / cos_xtd);
    fai_sphere::angle_to_earth_distance(along_track_distance)
}
