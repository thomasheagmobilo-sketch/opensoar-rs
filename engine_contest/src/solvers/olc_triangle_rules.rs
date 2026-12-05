// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/OLCTriangleRules.{hpp,cpp}

use engine_task::shapes::FAITriangleRules;
use geo_core::flat::FlatProjection;
use geo_core::GeoPoint;

/// OLCTriangleConstants::large_threshold_m: 500km for DMSt/OLC
pub const LARGE_THRESHOLD_M: f64 = 500000.0;

#[derive(Clone, Copy, Debug)]
pub struct OLCTriangleValidator {
    large_threshold_flat: u32,
}

impl OLCTriangleValidator {
    pub fn new(large_threshold_flat: u32) -> Self {
        Self { large_threshold_flat }
    }

    pub fn is_feasible(&self, df_min: u32, df_max: u32, shortest_max: u32, longest_min: u32) -> bool {
        // shortest leg min 28% (here: 27.5%) for small triangle,
        // min 25% (here: 24.3%) for large triangle
        if (df_max > self.large_threshold_flat && shortest_max.wrapping_mul(37) < df_min.wrapping_mul(9))
            || (df_max <= self.large_threshold_flat && shortest_max.wrapping_mul(40) < df_min.wrapping_mul(11))
        {
            return false;
        }

        // longest leg max 45% (here: 47%)
        if longest_min.wrapping_mul(19) > df_max.wrapping_mul(9) {
            return false;
        }

        true
    }

    /// `GetMaxDistance`/`GetLocation` sind im Original Lambdas; hier als Funktionsparameter
    #[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
    pub fn is_integral<P, GD, GL>(
        &self,
        tp1: &P,
        tp2: &P,
        tp3: &P,
        shortest_max: u32,
        longest_max: u32,
        get_max_distance: GD,
        get_location: GL,
    ) -> bool
    where
        GD: Fn(&P, &P) -> u32,
        GL: Fn(&P) -> GeoPoint,
    {
        // Solution is integral, calculate rough distance for fast checks
        let df_total = get_max_distance(tp1, tp2)
            .wrapping_add(get_max_distance(tp2, tp3))
            .wrapping_add(get_max_distance(tp3, tp1));

        // fast checks, as in IsFeasible

        // shortest >= 28.2% * df_total
        if shortest_max.wrapping_mul(39) >= df_total.wrapping_mul(11) {
            return true;
        }

        // longest >= 45.8% * df_total
        if longest_max.wrapping_mul(24) > df_total.wrapping_mul(11) {
            return false;
        }

        // small triangle and shortest < 27.5% df_total
        if df_total < self.large_threshold_flat && shortest_max.wrapping_mul(40) < df_total.wrapping_mul(11) {
            return false;
        }

        // detailed checks
        let geo_tp1 = get_location(tp1);
        let geo_tp2 = get_location(tp2);
        let geo_tp3 = get_location(tp3);

        let d_12 = geo_tp1.distance(&geo_tp2) as u32;
        let d_23 = geo_tp2.distance(&geo_tp3) as u32;
        let d_31 = geo_tp3.distance(&geo_tp1) as u32;
        let d_total = d_12.wrapping_add(d_23).wrapping_add(d_31);

        if d_total >= LARGE_THRESHOLD_M as u32 {
            FAITriangleRules::check_large_triangle_unsigned(d_12, d_23, d_31)
        } else {
            FAITriangleRules::check_small_triangle_unsigned(d_12, d_23, d_31)
        }
    }
}

pub struct OLCTriangleRules;

impl OLCTriangleRules {
    pub fn make_validator(projection: &FlatProjection, _reference: &GeoPoint) -> OLCTriangleValidator {
        // note: this is _not_ the breakepoint between small and large triangles,
        // but a slightly lower value used for relaxed large triangle checking.
        let large_threshold_flat = ((projection.project_range_integer(LARGE_THRESHOLD_M) as f64) * 0.99) as u32;
        OLCTriangleValidator::new(large_threshold_flat)
    }
}
