// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::fast_rotation::DoublePoint2D;

pub const fn calc_quadrilateral_u(
    h: DoublePoint2D,
    f: DoublePoint2D,
    e: DoublePoint2D,
    g: DoublePoint2D,
    v: f64,
) -> f64 {
    if e.x + g.x * v == 0.0 {
        (h.y - f.y * v) / (e.y + g.y * v)
    } else {
        (h.x - f.x * v) / (e.x + g.x * v)
    }
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
pub fn map_in_quadrilateral(
    a: DoublePoint2D,
    b: DoublePoint2D,
    c: DoublePoint2D,
    d: DoublePoint2D,
    p: DoublePoint2D,
) -> DoublePoint2D {
    let e = DoublePoint2D { x: b.x - a.x, y: b.y - a.y };
    let f = DoublePoint2D { x: d.x - a.x, y: d.y - a.y };
    let g = DoublePoint2D { x: (a.x - b.x) + (c.x - d.x), y: (a.y - b.y) + (c.y - d.y) };
    let h = DoublePoint2D { x: p.x - a.x, y: p.y - a.y };

    let k2 = g.x * f.y - f.x * g.y;
    let k1 = (e.x * f.y - f.x * e.y) + (h.x * g.y - g.x * h.y);
    let k0 = h.x * e.y - e.x * h.y;

    let mut w = k1 * k1 - 4.0 * k0 * k2;
    if w < 0.0 {
        return DoublePoint2D { x: -1.0, y: -1.0 };
    }

    if k2 > -1e-10 && k2 < 1e-10 {
        let v = -k0 / k1;
        let u = calc_quadrilateral_u(h, f, e, g, v);
        return DoublePoint2D { x: u, y: v };
    }

    w = w.sqrt();

    let v1 = (-k1 - w) / (2.0 * k2);
    let u1 = calc_quadrilateral_u(h, f, e, g, v1);

    let v2 = (-k1 + w) / (2.0 * k2);
    let u2 = calc_quadrilateral_u(h, f, e, g, v2);

    let mut u = u1;
    let mut v = v1;

    if v < 0.0 || v > 1.0 || u < 0.0 || u > 1.0 {
        u = u2;
        v = v2;
    }

    if v < 0.0 || v > 1.0 || u < 0.0 || u > 1.0 {
        u = -1.0;
        v = -1.0;
    }

    DoublePoint2D { x: u, y: v }
}
