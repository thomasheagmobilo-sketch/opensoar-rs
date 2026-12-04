// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::fai_triangle_settings::FAITriangleSettings;
use geo_core::GeoPoint;

pub const SMALL_MIN_LEG: f64 = 0.28;
pub const SMALL_MAX_LEG: f64 = 1.0 - 2.0 * SMALL_MIN_LEG;
pub const LARGE_THRESHOLD_FAI: f64 = 750000.0;
pub const LARGE_THRESHOLD_500: f64 = 500000.0;
pub const LARGE_MIN_LEG: f64 = 0.25;
pub const LARGE_MAX_LEG: f64 = 0.45;

fn min_u32(a: u32, b: u32) -> u32 {
    if b < a { b } else { a }
}

fn max_u32(a: u32, b: u32) -> u32 {
    if a < b { b } else { a }
}

pub struct FAITriangleRules;

impl FAITriangleRules {
    pub fn check_small_triangle(a: f64, b: f64, c: f64) -> bool {
        let total = a + b + c;
        let min = total * SMALL_MIN_LEG;
        a >= min && b >= min && c >= min
    }

    pub fn check_small_triangle_unsigned(a: u32, b: u32, c: u32) -> bool {
        let total = a.wrapping_add(b).wrapping_add(c);
        let shortest = min_u32(min_u32(a, b), c);
        shortest.wrapping_mul(25) >= total.wrapping_mul(7)
    }

    pub fn check_large_triangle(a: f64, b: f64, c: f64) -> bool {
        let total = a + b + c;
        let min = total * LARGE_MIN_LEG;
        if a < min || b < min || c < min {
            return false;
        }

        let max = total * LARGE_MAX_LEG;
        a <= max && b <= max && c <= max
    }

    pub fn check_large_triangle_unsigned(a: u32, b: u32, c: u32) -> bool {
        let total = a.wrapping_add(b).wrapping_add(c);
        let shortest = min_u32(min_u32(a, b), c);
        let longest = max_u32(max_u32(a, b), c);
        shortest.wrapping_mul(4) >= total && longest.wrapping_mul(20) < total.wrapping_mul(9)
    }

    pub fn test_distances(d1: f64, d2: f64, d3: f64, settings: &FAITriangleSettings) -> bool {
        let d_wp = d1 + d2 + d3;
        if d_wp >= settings.get_threshold() {
            Self::check_large_triangle(d1, d2, d3)
        } else {
            Self::check_small_triangle(d1, d2, d3)
        }
    }

    pub fn test_distances_geo(a: &GeoPoint, b: &GeoPoint, c: &GeoPoint, settings: &FAITriangleSettings) -> bool {
        Self::test_distances(a.distance(b), b.distance(c), c.distance(a), settings)
    }
}
