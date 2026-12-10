// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{Angle, square, cathetus};
use crate::{GeoPoint, wgs84, fai_sphere};

#[allow(clippy::approx_constant)] // bitgleich zu C++: Literal muss exakt bleiben
#[allow(dead_code)] // Teil der 1:1-Uebersetzung, ungenutzt in Rust
const M_2PI: f64 = 6.28318530718;

fn earth_asin(a: f64) -> Angle {
    Angle::asin(a)
}

fn earth_distance(a: f64) -> Angle {
    if a <= 0.0 {
        return Angle::zero();
    }
    Angle::acos(1.0 - 2.0 * a)
}

fn calc_u_square(cos_sq_alpha: f64) -> f64 {
    let equator_radius_sq = wgs84::EQUATOR_RADIUS * wgs84::EQUATOR_RADIUS;
    let pole_radius_sq = wgs84::POLE_RADIUS * wgs84::POLE_RADIUS;
    let factor = (equator_radius_sq - pole_radius_sq) / pole_radius_sq;
    cos_sq_alpha * factor
}

fn calc_a(u_sq: f64) -> f64 {
    let a_16k = 16384.0 + u_sq * (4096.0 + u_sq * (-768.0 + u_sq * (320.0 - 175.0 * u_sq)));
    a_16k / 16384.0
}

fn calc_b(u_sq: f64) -> f64 {
    let b_1k = u_sq * (256.0 + u_sq * (-128.0 + u_sq * (74.0 - 47.0 * u_sq)));
    b_1k / 1024.0
}

fn calc_c(cos_sq_alpha: f64) -> f64 {
    wgs84::FLATTENING / 16.0 * cos_sq_alpha * (4.0 + wgs84::FLATTENING * (4.0 - 3.0 * cos_sq_alpha))
}

fn intermediate_point_angle(loc1: &GeoPoint, loc2: &GeoPoint, dthis: Angle, dtotal: Angle) -> GeoPoint {
    // Original: assert(loc1.is_valid(), loc2.is_valid()); im Android-Release (NDEBUG) aus, es rechnet weiter (w31)

    if loc1.longitude == loc2.longitude && loc1.latitude == loc2.latitude {
        return *loc1;
    }

    if !dtotal.is_positive() {
        return *loc1;
    }

    let a = (dtotal - dthis).sin();
    let b = dthis.sin();

    let (sin_loc1_lat, cos_loc1_lat) = loc1.latitude.sin_cos();
    let (sin_loc2_lat, cos_loc2_lat) = loc2.latitude.sin_cos();
    let (sin_loc1_lon, cos_loc1_lon) = loc1.longitude.sin_cos();
    let (sin_loc2_lon, cos_loc2_lon) = loc2.longitude.sin_cos();

    let a_cos_loc1_lat = a * cos_loc1_lat;
    let b_cos_loc2_lat = b * cos_loc2_lat;

    let x = a_cos_loc1_lat * cos_loc1_lon + b_cos_loc2_lat * cos_loc2_lon;
    let y = a_cos_loc1_lat * sin_loc1_lon + b_cos_loc2_lat * sin_loc2_lon;
    let z = a * sin_loc1_lat + b * sin_loc2_lat;

    let mut loc3 = GeoPoint {
        latitude: Angle::from_xy(x.hypot(y), z),
        longitude: Angle::from_xy(x, y),
    };
    loc3.normalize();
    loc3
}

pub fn intermediate_point(loc1: &GeoPoint, loc2: &GeoPoint, dthis: f64) -> GeoPoint {
    let dtotal = distance(loc1, loc2);
    if dthis >= dtotal {
        return *loc2;
    }
    intermediate_point_angle(
        loc1,
        loc2,
        fai_sphere::earth_distance_to_angle(dthis),
        fai_sphere::earth_distance_to_angle(dtotal),
    )
}

pub fn middle(a: &GeoPoint, b: &GeoPoint) -> GeoPoint {
    let dist = distance(a, b);
    intermediate_point(a, b, dist / 2.0)
}

pub fn distance_bearing(loc1: &GeoPoint, loc2: &GeoPoint, distance_out: Option<&mut f64>, bearing_out: Option<&mut Angle>) {
    let lon21 = loc2.longitude - loc1.longitude;

    let u1 = ((1.0 - wgs84::FLATTENING) * loc1.latitude.tan()).atan();
    let u2 = ((1.0 - wgs84::FLATTENING) * loc2.latitude.tan()).atan();

    let sinu1 = u1.sin();
    let cosu1 = u1.cos();
    let sinu2 = u2.sin();
    let cosu2 = u2.cos();

    let mut lambda = lon21.radians_value();
    let mut lambda_p = Angle::full_circle().radians_value();

    let mut iter_limit = 20;
    let mut cos_sq_alpha = 0.0;
    let mut sin_sigma = 0.0;
    let mut cos_sigma = 0.0;
    let mut cos_2_sigma_m = 0.0;
    let mut sigma = 0.0;

    while (lambda - lambda_p).abs() > 1e-7 && iter_limit > 0 {
        iter_limit -= 1;
        let sin_lambda = lambda.sin();
        let cos_lambda = lambda.cos();

        sin_sigma = (cosu2 * sin_lambda).hypot(cosu1 * sinu2 - sinu1 * cosu2 * cos_lambda);

        if sin_sigma == 0.0 {
            if let Some(d) = distance_out { *d = 0.0; }
            if let Some(b) = bearing_out { *b = Angle::zero(); }
            return;
        }

        cos_sigma = sinu1 * sinu2 + cosu1 * cosu2 * cos_lambda;
        sigma = sin_sigma.atan2(cos_sigma);

        let inner_alpha = cosu1 * cosu2 * sin_lambda / sin_sigma;
        cos_sq_alpha = 1.0 - square(inner_alpha);

        if loc1.latitude.radians_value().abs() < 1e-7 && loc2.latitude.radians_value().abs() < 1e-7 {
            cos_2_sigma_m = -1.0;
            lambda_p = lambda;
            lambda = lon21.radians_value() + wgs84::FLATTENING * inner_alpha * sigma;
        } else {
            cos_2_sigma_m = cos_sigma - 2.0 * sinu1 * sinu2 / cos_sq_alpha;
            let c = wgs84::FLATTENING / 16.0 * cos_sq_alpha * (4.0 + wgs84::FLATTENING * (4.0 - 3.0 * cos_sq_alpha));
            lambda_p = lambda;
            lambda = lon21.radians_value() + (1.0 - c) * wgs84::FLATTENING * inner_alpha *
                (sigma + c * sin_sigma * (cos_2_sigma_m + c * cos_sigma * (-1.0 + 2.0 * square(cos_2_sigma_m))));
        }
    }

    if iter_limit == 0 {
        return;
    }

    if let Some(d) = distance_out {
        let u_sq = calc_u_square(cos_sq_alpha);
        let a = calc_a(u_sq);
        let b = calc_b(u_sq);

        let delta_sigma = b * sin_sigma * (
            cos_2_sigma_m +
            b / 4.0 * (cos_sigma * (-1.0 + 2.0 * square(cos_2_sigma_m)) -
                     b / 6.0 * cos_2_sigma_m *
                     (-3.0 + 4.0 * square(sin_sigma)) *
                     (-3.0 + 4.0 * square(cos_2_sigma_m)))
        );

        *d = wgs84::POLE_RADIUS * a * (sigma - delta_sigma);
    }

    if let Some(b) = bearing_out {
        *b = Angle::radians((cosu2 * lambda.sin()).atan2(cosu1 * sinu2 - sinu1 * cosu2 * lambda.cos())).as_bearing();
    }
}

pub fn distance(loc1: &GeoPoint, loc2: &GeoPoint) -> f64 {
    let mut d = 0.0;
    distance_bearing(loc1, loc2, Some(&mut d), None);
    d
}

pub fn bearing(loc1: &GeoPoint, loc2: &GeoPoint) -> Angle {
    let mut b = Angle::zero();
    distance_bearing(loc1, loc2, None, Some(&mut b));
    b
}

pub fn projected_distance(loc1: &GeoPoint, loc2: &GeoPoint, loc3: &GeoPoint) -> f64 {
    let (dist_ad, crs_ad) = {
        let mut d = Angle::zero();
        let mut b = Angle::zero();
        crate::simplified_math::distance_bearing_s_angle(loc1, loc3, Some(&mut d), Some(&mut b));
        (d, b)
    };
    if !dist_ad.is_positive() {
        return 0.0;
    }

    let (dist_ab, crs_ab) = {
        let mut d = Angle::zero();
        let mut b = Angle::zero();
        crate::simplified_math::distance_bearing_s_angle(loc1, loc2, Some(&mut d), Some(&mut b));
        (d, b)
    };
    if !dist_ab.is_positive() {
        return 0.0;
    }

    let sindist_ad = dist_ad.sin();
    let cross_track_distance = earth_asin(sindist_ad * (crs_ad - crs_ab).sin());
    let (sin_xtd, cos_xtd) = cross_track_distance.sin_cos();

    let along_track_distance = earth_asin(cathetus(sindist_ad, sin_xtd) / cos_xtd);
    let projected = intermediate_point_angle(loc1, loc2, along_track_distance, dist_ab);

    distance(loc1, &projected)
}

pub fn double_distance(loc1: &GeoPoint, loc2: &GeoPoint, loc3: &GeoPoint) -> f64 {
    // Original: assert(loc1.is_valid(), loc2.is_valid(), loc3.is_valid()); im Android-Release (NDEBUG) aus, es rechnet weiter (w31)

    let cos_loc1_lat = loc1.latitude.cos();
    let cos_loc2_lat = loc2.latitude.cos();
    let cos_loc3_lat = loc3.latitude.cos();

    let s21 = (loc2.latitude - loc1.latitude).accurate_half_sin();
    let sl21 = (loc2.longitude - loc1.longitude).accurate_half_sin();
    let s32 = (loc3.latitude - loc2.latitude).accurate_half_sin();
    let sl32 = (loc3.longitude - loc2.longitude).accurate_half_sin();

    let a12 = square(s21) + cos_loc1_lat * cos_loc2_lat * square(sl21);
    let a23 = square(s32) + cos_loc2_lat * cos_loc3_lat * square(sl32);

    fai_sphere::REARTH * (earth_distance(a12) + earth_distance(a23)).radians_value()
}

#[allow(unused_assignments)] // Zuweisungsfolge wie C++ (Treiber/Port 1:1)
pub fn find_latitude_longitude(loc: &GeoPoint, bearing: Angle, distance: f64) -> GeoPoint {
    // Math.cpp:287 `assert(loc.IsValid())`, `assert(distance >= 0)`: im Android-Release (NDEBUG) laeuft das Original
    // weiter, z. B. mit `latitude="999"` aus einer Aufgabendatei (w31).

    if distance <= 0.0 {
        return *loc;
    }

    let lon1 = loc.longitude.radians_value();
    let lat1 = loc.latitude.radians_value();

    let (sin_alpha1, cos_alpha1) = bearing.sin_cos();

    let tan_u1 = (1.0 - wgs84::FLATTENING) * lat1.tan();
    let cos_u1 = 1.0 / (1.0_f64.hypot(tan_u1));
    let sin_u1 = tan_u1 * cos_u1;

    let sigma1 = tan_u1.atan2(cos_alpha1);

    let sin_alpha = cos_u1 * sin_alpha1;
    let cos_sq_alpha = 1.0 - square(sin_alpha);

    let u_sq = calc_u_square(cos_sq_alpha);
    let a = calc_a(u_sq);
    let b = calc_b(u_sq);

    let mut sigma = distance / (wgs84::POLE_RADIUS * a);
    let mut sigma_p;

    let mut sin_sigma;
    let mut cos_sigma;
    let mut cos_2_sigma_m = 0.0;
    let mut steps = 0;

    loop {
        cos_2_sigma_m = (2.0 * sigma1 + sigma).cos();
        sin_sigma = sigma.sin();
        cos_sigma = sigma.cos();

        let delta_sigma = b * sin_sigma *
            (cos_2_sigma_m + b / 4.0 *
             (cos_sigma * (-1.0 + 2.0 * square(cos_2_sigma_m)) -
              b / 6.0 * cos_2_sigma_m * (-3.0 + 4.0 * square(sin_sigma)) * (-3.0 + 4.0 * square(cos_2_sigma_m))));

        sigma_p = sigma;
        sigma = distance / (wgs84::POLE_RADIUS * a) + delta_sigma;

        // C++: while (fabs(sigma - sigmaP) > 1e-7); bei NaN ist der Vergleich falsch -> Schleife endet
        // Abweichung vom Original (w32): Ab etwa 1e16 m liegt zwischen zwei Gleitkommazahlen mehr als 1e-7, die
        // Näherung kann dann zwischen Nachbarwerten pendeln (Beispiel 6,79e16 m) und das Original endet nie.
        // Wo sie endet, braucht sie höchstens eine Handvoll Schritte.
        steps += 1;
        if (sigma - sigma_p).abs() > 1e-7 && steps < 100 {
            continue;
        }
        break;
    }

    let tmp = sin_u1 * sin_sigma - cos_u1 * cos_sigma * cos_alpha1;
    let lat2 = (sin_u1 * cos_sigma + cos_u1 * sin_sigma * cos_alpha1).atan2((1.0 - wgs84::FLATTENING) * sin_alpha.hypot(tmp));

    let lambda = (sin_sigma * sin_alpha1).atan2(cos_u1 * cos_sigma - sin_u1 * sin_sigma * cos_alpha1);

    let c = calc_c(cos_sq_alpha);

    let l = lambda - (1.0 - c) * wgs84::FLATTENING * sin_alpha *
        (sigma + c * sin_sigma * (cos_2_sigma_m + c * cos_sigma * (-1.0 + 2.0 * square(cos_2_sigma_m))));

    let mut loc_out = GeoPoint {
        longitude: Angle::radians(lon1 + l),
        latitude: Angle::radians(lat2),
    };
    loc_out.normalize();
    loc_out
}
