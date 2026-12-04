// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::fai_triangle_rules::{LARGE_MAX_LEG, LARGE_MIN_LEG, SMALL_MAX_LEG, SMALL_MIN_LEG};
use super::fai_triangle_settings::FAITriangleSettings;
use geo_core::{find_latitude_longitude, GeoPoint, GeoVector};
use math_core::{square, Angle};

pub const FAI_TRIANGLE_SECTOR_MAX: u32 = 8 * 3 * 10;

const STEPS: u32 = FAI_TRIANGLE_SECTOR_MAX / 3 / 8;

fn max(a: f64, b: f64) -> f64 {
    if a < b { b } else { a }
}

fn min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

fn calc_alpha(dist_a: f64, dist_b: f64, dist_c: f64) -> Angle {
    let cos_alpha = (square(dist_b) + square(dist_c) - square(dist_a))
        / (2.0 * dist_c * dist_b);
    Angle::acos(cos_alpha)
}

fn calc_angle(angle: Angle, dist_a: f64, dist_b: f64, dist_c: f64, reverse: bool) -> Angle {
    let alpha = calc_alpha(dist_a, dist_b, dist_c);
    if reverse {
        angle + alpha
    } else {
        angle - alpha
    }
}

fn calc_geo_point(origin: GeoPoint, angle: Angle, dist_a: f64, dist_b: f64, dist_c: f64, reverse: bool) -> GeoPoint {
    find_latitude_longitude(&origin, calc_angle(angle, dist_a, dist_b, dist_c, reverse), dist_b)
}

fn generate_fai_triangle_right(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                               dist_min: f64, dist_max: f64, reverse: bool,
                               large_threshold: f64) {
    let delta_distance = (dist_max - dist_min) / STEPS as f64;
    let mut total_distance = dist_min;
    for _ in 0..STEPS {
        if total_distance >= large_threshold {
            break;
        }

        let dist_a = SMALL_MIN_LEG * total_distance;
        let dist_b = total_distance - dist_a - leg_c.distance;
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        total_distance += delta_distance;
    }
}

fn generate_fai_triangle_top(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                             dist_max: f64, reverse: bool) {
    let delta_distance = dist_max * (1.0 - 3.0 * SMALL_MIN_LEG) / STEPS as f64;
    let mut dist_a = leg_c.distance;
    let mut dist_b = dist_max - dist_a - leg_c.distance;
    for _ in 0..STEPS {
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        dist_a += delta_distance;
        dist_b -= delta_distance;
    }
}

fn generate_fai_triangle_left(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                              dist_min: f64, dist_max: f64, reverse: bool,
                              large_threshold: f64) {
    let delta_distance = (dist_max - dist_min) / STEPS as f64;
    let mut total_distance = dist_max;
    for _ in 0..STEPS {
        if total_distance < large_threshold {
            let dist_b = SMALL_MIN_LEG * total_distance;
            let dist_a = total_distance - dist_b - leg_c.distance;
            dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        }
        total_distance -= delta_distance;
    }
}

fn generate_fai_triangle_large_bottom(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                      reverse: bool) {
    let total = leg_c.distance / LARGE_MAX_LEG;
    let mut dist_b = total * LARGE_MIN_LEG;
    let mut dist_a = total - leg_c.distance - dist_b;
    let delta_distance = (dist_a - dist_b) / STEPS as f64;
    for _ in 0..STEPS {
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        dist_a -= delta_distance;
        dist_b += delta_distance;
    }
}

fn generate_fai_triangle_large_bottom_right(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                            reverse: bool, large_threshold: f64) {
    let max_leg = large_threshold * LARGE_MAX_LEG;
    let min_leg = large_threshold - max_leg - leg_c.distance;

    let min_a = large_threshold * LARGE_MIN_LEG;
    let a_start = large_threshold * SMALL_MIN_LEG;
    let a_end = max(min_leg, min_a);
    if a_start <= a_end {
        return;
    }

    let mut dist_a = a_start;
    let mut dist_b = large_threshold - leg_c.distance - dist_a;
    let delta_distance = (a_start - a_end) / STEPS as f64;
    for _ in 0..STEPS {
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        dist_a -= delta_distance;
        dist_b += delta_distance;
    }
}

fn generate_fai_triangle_large_right1(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                      dist_min: f64, dist_max: f64, reverse: bool,
                                      large_threshold: f64) {
    let delta_distance = (dist_max - large_threshold) / STEPS as f64;
    let mut total_distance = max(dist_min, large_threshold);
    for _ in 0..STEPS {
        let dist_a = total_distance * LARGE_MIN_LEG;
        let dist_b = total_distance - dist_a - leg_c.distance;
        if dist_b > total_distance * LARGE_MAX_LEG {
            break;
        }

        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        total_distance += delta_distance;
    }
}

fn generate_fai_triangle_large_right2(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                      dist_min: f64, dist_max: f64, reverse: bool,
                                      large_threshold: f64) {
    let min_total_for_a = leg_c.distance / (1.0 - LARGE_MAX_LEG - LARGE_MIN_LEG);
    let delta_distance = (dist_max - dist_min) / STEPS as f64;
    let mut total_distance = max(max(dist_min, large_threshold), min_total_for_a);
    for _ in 0..STEPS {
        if total_distance >= dist_max {
            break;
        }

        let dist_b = total_distance * LARGE_MAX_LEG;
        let dist_a = total_distance - dist_b - leg_c.distance;
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        total_distance += delta_distance;
    }
}

fn generate_fai_triangle_large_top(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                   dist_max: f64, reverse: bool) {
    let max_leg = dist_max * LARGE_MAX_LEG;
    let min_leg = dist_max - leg_c.distance - max_leg;

    let delta_distance = (max_leg - min_leg) / STEPS as f64;
    let mut dist_a = min_leg;
    let mut dist_b = max_leg;
    for _ in 0..STEPS {
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        dist_a += delta_distance;
        dist_b -= delta_distance;
    }
}

fn generate_fai_triangle_large_left2(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                     dist_min: f64, dist_max: f64, reverse: bool,
                                     large_threshold: f64) {
    let delta_distance = (dist_max - dist_min) / STEPS as f64;
    let mut total_distance = dist_max;
    for _ in 0..STEPS {
        if total_distance < large_threshold {
            break;
        }

        let dist_a = total_distance * LARGE_MAX_LEG;
        let dist_b = total_distance - dist_a - leg_c.distance;
        if dist_b < total_distance * LARGE_MIN_LEG {
            break;
        }

        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        total_distance -= delta_distance;
    }
}

fn generate_fai_triangle_large_left1(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                     dist_min: f64, dist_max: f64, reverse: bool,
                                     large_threshold: f64) {
    let max_total_for_a = leg_c.distance / (1.0 - LARGE_MAX_LEG - LARGE_MIN_LEG);
    let total_start = min(dist_max, max_total_for_a);
    let total_end = max(dist_min, large_threshold);
    if total_start <= total_end {
        return;
    }

    let delta_distance = (total_start - total_end) / STEPS as f64;
    let mut total_distance = total_start;
    for _ in 0..STEPS {
        let dist_b = total_distance * LARGE_MIN_LEG;
        let dist_a = total_distance - dist_b - leg_c.distance;
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        total_distance -= delta_distance;
    }
}

fn generate_fai_triangle_large_bottom_left(dest: &mut Vec<GeoPoint>, origin: GeoPoint, leg_c: GeoVector,
                                           reverse: bool, large_threshold: f64) {
    let max_leg = large_threshold * LARGE_MAX_LEG;
    let min_leg = large_threshold - max_leg - leg_c.distance;

    let min_b = large_threshold * LARGE_MIN_LEG;
    let b_start = max(min_leg, min_b);
    let b_end = large_threshold * SMALL_MIN_LEG;
    if b_start >= b_end {
        return;
    }

    let mut dist_b = b_start;
    let mut dist_a = large_threshold - leg_c.distance - dist_b;
    let delta_distance = (b_end - b_start) / STEPS as f64;
    for _ in 0..STEPS {
        dest.push(calc_geo_point(origin, leg_c.bearing, dist_a, dist_b, leg_c.distance, reverse));
        dist_a -= delta_distance;
        dist_b += delta_distance;
    }
}

pub fn generate_fai_triangle_area(dest: &mut Vec<GeoPoint>, pt1: GeoPoint, pt2: GeoPoint,
                                  reverse: bool, settings: &FAITriangleSettings) {
    let large_threshold = settings.get_threshold();
    let leg_c = pt1.distance_bearing(&pt2);

    let dist_max = leg_c.distance / SMALL_MIN_LEG;
    let dist_min = leg_c.distance / SMALL_MAX_LEG;
    let large_dist_min = leg_c.distance / LARGE_MAX_LEG;
    let large_dist_max = leg_c.distance / LARGE_MIN_LEG;

    let have_large = large_dist_max > large_threshold;
    let have_small = large_dist_min < large_threshold || dist_min <= large_dist_min;

    if have_small {
        generate_fai_triangle_right(dest, pt1, leg_c, dist_min, dist_max, reverse, large_threshold);
        if have_large {
            generate_fai_triangle_large_bottom_right(dest, pt1, leg_c, reverse, large_threshold);
        }
    } else {
        generate_fai_triangle_large_bottom(dest, pt1, leg_c, reverse);
    }

    if have_large {
        generate_fai_triangle_large_right1(dest, pt1, leg_c, large_dist_min, large_dist_max,
                                           reverse, large_threshold);
        generate_fai_triangle_large_right2(dest, pt1, leg_c, large_dist_min, large_dist_max,
                                           reverse, large_threshold);
        generate_fai_triangle_large_top(dest, pt1, leg_c, large_dist_max, reverse);
        generate_fai_triangle_large_left2(dest, pt1, leg_c, large_dist_min, large_dist_max,
                                          reverse, large_threshold);
        generate_fai_triangle_large_left1(dest, pt1, leg_c, large_dist_min, large_dist_max,
                                          reverse, large_threshold);
    }

    if have_small {
        if have_large {
            generate_fai_triangle_large_bottom_left(dest, pt1, leg_c, reverse, large_threshold);
        } else {
            generate_fai_triangle_top(dest, pt1, leg_c, dist_max, reverse);
        }

        generate_fai_triangle_left(dest, pt1, leg_c, dist_min, dist_max, reverse, large_threshold);
    }
}
