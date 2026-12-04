// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::fast_rotation::{IntPoint2D, FastIntegerRotation};
use crate::angle::Angle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelPoint {
    pub x: i32,
    pub y: i32,
}

impl PixelPoint {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

fn multiply_round(p: PixelPoint, f: f64) -> PixelPoint {
    PixelPoint {
        x: (p.x as f64 * f).round() as i32,
        y: (p.y as f64 * f).round() as i32,
    }
}

pub fn screen_closest_point(p1: PixelPoint, p2: PixelPoint, p3: PixelPoint, offset: i32) -> PixelPoint {
    let v12 = PixelPoint { x: p2.x - p1.x, y: p2.y - p1.y };
    let v13 = PixelPoint { x: p3.x - p1.x, y: p3.y - p1.y };

    let mag12 = (v12.x as f64).hypot(v12.y as f64);
    if mag12 > 1.0 {
        let dot = v12.x.wrapping_mul(v13.x).wrapping_add(v12.y.wrapping_mul(v13.y));
        let mut proj = dot as f64 / mag12;
        if offset > 0 {
            let offset_f = offset as f64;
            if offset_f * 2.0 < mag12 {
                proj = 0.0f64.max(proj.min(mag12));
                proj = offset_f.max((mag12 - offset_f).min(proj + offset_f));
            } else {
                proj = mag12 / 2.0;
            }
        }
        let f = (proj / mag12).clamp(0.0, 1.0);
        let added = multiply_round(v12, f);
        PixelPoint { x: p1.x + added.x, y: p1.y + added.y }
    } else {
        p1
    }
}

fn roundshift<const SHIFT: i32>(x: i32) -> i32 {
    let one = 1 << SHIFT;
    let half = one / 2;
    let mut val = x;
    if val > 0 {
        val += half;
    } else if val < 0 {
        val -= half;
    }
    val >> SHIFT
}

fn roundshift_point<const SHIFT: i32>(p: IntPoint2D) -> IntPoint2D {
    IntPoint2D {
        x: roundshift::<SHIFT>(p.x),
        y: roundshift::<SHIFT>(p.y),
    }
}

pub fn polygon_rotate_shift(poly: &mut [IntPoint2D], shift: IntPoint2D, angle: Angle, scale: i32) {
    const SCALE_SHIFT: i32 = 2;
    const TOTAL_SHIFT: i32 = FastIntegerRotation::SHIFT + SCALE_SHIFT;

    let mut fr = FastIntegerRotation::from_angle(angle);
    fr.scale(scale / (100 >> SCALE_SHIFT), 1);

    for p in poly.iter_mut() {
        let rotated = fr.rotate_raw(IntPoint2D { x: p.x, y: p.y });
        let shifted = roundshift_point::<TOTAL_SHIFT>(rotated);
        p.x = shifted.x + shift.x;
        p.y = shifted.y + shift.y;
    }
}
