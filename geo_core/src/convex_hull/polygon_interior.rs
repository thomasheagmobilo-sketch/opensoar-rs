// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::{DoublePoint2D, Line2D};

use crate::flat::FlatGeoPoint;
use crate::{GeoPoint, SearchPoint};

fn geo_to_2d(point: GeoPoint) -> DoublePoint2D {
    DoublePoint2D::new(
        point.longitude.native_value(),
        point.latitude.native_value(),
    )
}

fn is_left_geo(p0: GeoPoint, p1: GeoPoint, p2: GeoPoint) -> f64 {
    Line2D::new(geo_to_2d(p0), geo_to_2d(p1)).locate_point(geo_to_2d(p2))
}

fn is_left_flat(p0: FlatGeoPoint, p1: FlatGeoPoint, p2: FlatGeoPoint) -> i32 {
    (p1 - p0).cross_product(p2 - p0)
}

pub fn polygon_interior_geo(p: &GeoPoint, points: &[SearchPoint]) -> bool {
    if points.len() < 3 {
        return false;
    }

    let mut wn = 0;

    for i in 0..points.len() - 1 {
        let current = points[i].location;
        let next = points[i + 1].location;

        if current.latitude <= p.latitude {
            if next.latitude > p.latitude {
                if is_left_geo(current, next, *p) > 0.0 {
                    wn += 1;
                }
            }
        } else if next.latitude <= p.latitude {
            if is_left_geo(current, next, *p) < 0.0 {
                wn -= 1;
            }
        }
    }

    wn != 0
}

pub fn polygon_interior_flat(p: &FlatGeoPoint, points: &[SearchPoint]) -> bool {
    if points.len() < 3 {
        return false;
    }

    let mut wn = 0;

    for i in 0..points.len() - 1 {
        let current = points[i].flat_location;
        let next = points[i + 1].flat_location;

        if current.y <= p.y {
            if next.y > p.y {
                if is_left_flat(current, next, *p) > 0 {
                    wn += 1;
                }
            }
        } else if next.y <= p.y {
            if is_left_flat(current, next, *p) < 0 {
                wn -= 1;
            }
        }
    }

    wn != 0
}
