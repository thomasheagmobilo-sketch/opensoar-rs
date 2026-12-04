// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::{GeoPoint, SearchPoint, SearchPointVector};

#[derive(Clone, Debug, PartialEq)]
struct GrahamPartitions {
    left: SearchPoint,
    right: SearchPoint,
    upper: Vec<SearchPoint>,
    lower: Vec<SearchPoint>,
    pruned: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct GrahamHull {
    lower: Vec<SearchPoint>,
    upper: Vec<SearchPoint>,
    pruned: bool,
}

fn sign(value: f64, tolerance: f64) -> i32 {
    if value > tolerance {
        1
    } else if value < -tolerance {
        -1
    } else {
        0
    }
}

fn direction(p0: GeoPoint, p1: GeoPoint, p2: GeoPoint, mut tolerance: f64) -> i32 {
    let delta_a = p0 - p1;
    let delta_b = p2 - p1;

    let a = delta_a.longitude.native_value() * delta_b.latitude.native_value();
    let b = delta_b.longitude.native_value() * delta_a.latitude.native_value();

    if tolerance < 0.0 {
        let abs_a = a.abs();
        let abs_b = b.abs();
        tolerance = if abs_a < abs_b { abs_b } else { abs_a } / 10.0;
    }

    sign(a - b, tolerance)
}

fn sorted(mut points: Vec<SearchPoint>) -> Vec<SearchPoint> {
    points.sort_unstable_by(|sp1, sp2| {
        let gp1 = sp1.location;
        let gp2 = sp2.location;
        if gp1.longitude < gp2.longitude {
            std::cmp::Ordering::Less
        } else if gp1.longitude == gp2.longitude {
            if gp1.latitude < gp2.latitude {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        } else {
            std::cmp::Ordering::Greater
        }
    });
    points
}

fn partition_points(src: &[SearchPoint], tolerance: f64) -> GrahamPartitions {
    let mut result = GrahamPartitions {
        left: src[0],
        right: src[0],
        upper: Vec::with_capacity(src.len()),
        lower: Vec::with_capacity(src.len()),
        pruned: false,
    };

    let raw_points = sorted(src.to_vec());

    result.left = raw_points[0];
    result.right = raw_points[raw_points.len() - 1];

    let mut loclast = result.left.location;

    for point in &raw_points[1..raw_points.len() - 1] {
        if loclast.longitude != point.location.longitude
            || loclast.latitude != point.location.latitude
        {
            loclast = point.location;

            let dir = direction(
                result.left.location,
                result.right.location,
                point.location,
                tolerance,
            );
            if dir < 0 {
                result.upper.push(*point);
            } else {
                result.lower.push(*point);
            }
        } else {
            result.pruned = true;
        }
    }

    result
}

fn build_half_hull(
    left: SearchPoint,
    right: SearchPoint,
    mut input: Vec<SearchPoint>,
    output: &mut Vec<SearchPoint>,
    tolerance: f64,
    factor: i32,
) -> bool {
    output.reserve(input.len() + 1);

    input.push(right);
    output.push(left);

    let mut pruned = false;

    for point in input {
        while output.len() >= 2 {
            let last = output.len() - 1;
            if factor
                * direction(
                    output[last - 1].location,
                    point.location,
                    output[last].location,
                    tolerance,
                )
                > 0
            {
                break;
            }

            output.pop();
            pruned = true;
        }

        output.push(point);
    }

    pruned
}

fn build_hull(partitions: GrahamPartitions, tolerance: f64) -> GrahamHull {
    let mut lower = Vec::with_capacity(partitions.lower.len() + 1);
    let mut upper = Vec::with_capacity(partitions.upper.len() + 1);

    let lower_pruned = build_half_hull(
        partitions.left,
        partitions.right,
        partitions.lower,
        &mut lower,
        tolerance,
        1,
    );
    let upper_pruned = build_half_hull(
        partitions.left,
        partitions.right,
        partitions.upper,
        &mut upper,
        tolerance,
        -1,
    );

    GrahamHull {
        lower,
        upper,
        pruned: partitions.pruned || lower_pruned || upper_pruned,
    }
}

pub fn prune_interior(raw_vector: &mut SearchPointVector, tolerance: f64) -> bool {
    if raw_vector.len() < 3 {
        return false;
    }

    let hull = build_hull(partition_points(&raw_vector.points, tolerance), tolerance);
    if !hull.pruned {
        return false;
    }

    let mut result = Vec::with_capacity(raw_vector.len());

    // Original: for (i = 0; i + 1 < lower.size(); i++) / for (i = upper.size() - 1; i >= 1; i--)
    for point in &hull.lower[..hull.lower.len().saturating_sub(1)] {
        result.push(*point);
    }

    for i in (1..hull.upper.len()).rev() {
        result.push(hull.upper[i]);
    }

    // Original: assert(res.size() <= raw_vector.size()) -- Android (NDEBUG): entfaellt
    std::mem::swap(&mut raw_vector.points, &mut result);
    true
}

pub fn prune_interior_default(raw_vector: &mut SearchPointVector) -> bool {
    prune_interior(raw_vector, -1.0)
}

pub fn prune_interior_with_tolerance(raw_vector: &mut SearchPointVector, tolerance: f64) -> bool {
    prune_interior(raw_vector, tolerance)
}
