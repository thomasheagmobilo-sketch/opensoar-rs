// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/FlatTriangleFan.hpp/.cpp, FlatTriangleFanVisitor.hpp
use geo_core::flat::{AFlatGeoPoint, FlatBoundingBox, FlatGeoPoint};

pub trait FlatTriangleFanVisitor {
    fn visit_fan(&mut self, origin: FlatGeoPoint, fan: &[FlatGeoPoint]);
}

#[derive(Clone, Debug, Default)]
pub struct FlatTriangleFan {
    pub vs: Vec<FlatGeoPoint>,
    pub bounding_box: FlatBoundingBox,
    pub height: i32,
}

/// Line2D<FlatGeoPoint>(a, b).Contains(c)
fn is_spike(a: FlatGeoPoint, b: FlatGeoPoint, c: FlatGeoPoint) -> bool {
    (b - a).cross_product(c - a) == 0
}

fn is_wrapped_spike(hull: &[FlatGeoPoint]) -> bool {
    let n = hull.len();
    is_spike(hull[n - 2], hull[n - 1], hull[0]) || is_spike(hull[n - 1], hull[0], hull[1])
}

impl FlatTriangleFan {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calc_bounding_box(&mut self) -> &FlatBoundingBox {
        assert!(!self.vs.is_empty());
        self.bounding_box = FlatBoundingBox::from_points(&self.vs);
        &self.bounding_box
    }

    pub fn add_origin(&mut self, origin: &AFlatGeoPoint, reserve: usize) {
        // Original: assert(vs.empty()) - im Release (NDEBUG) ohne Wirkung; bei nicht leerem Faecher wird einfach angehaengt.
        self.height = origin.altitude;
        self.vs.reserve(reserve + 1);
        self.vs.push(origin.point);
    }

    pub fn add_point(&mut self, p: FlatGeoPoint) {
        assert!(!self.vs.is_empty());
        if p == *self.vs.last().unwrap() {
            return;
        }
        let n = self.vs.len();
        if n >= 2 && is_spike(self.vs[n - 2], self.vs[n - 1], p) {
            return;
        }
        self.vs.push(p);
    }

    pub fn commit_points(&mut self, closed: bool) -> bool {
        let mut hull_len = self.get_hull(closed).len();
        while hull_len > 3 {
            let start = if closed { 1 } else { 0 };
            if !is_wrapped_spike(&self.vs[start..start + hull_len]) {
                return true;
            }
            self.vs.pop();
            hull_len -= 1;
        }
        false
    }

    pub fn is_inside(&self, p: FlatGeoPoint, closed: bool) -> bool {
        if !self.bounding_box.is_inside(p) {
            return false;
        }
        let mut inside = false;
        let hull = self.get_hull(closed);
        if hull.is_empty() {
            return false;
        }
        let mut j = hull.len() - 1;
        for i in 0..hull.len() {
            let (hi, hj) = (hull[i], hull[j]);
            if (hi.y > p.y) == (hj.y > p.y) {
                j = i;
                continue;
            }
            let ji = hj - hi;
            let pi = p - hi;
            if 0 < ji.x.wrapping_mul(pi.y) / ji.y - pi.x {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    pub fn clear(&mut self) {
        self.vs.clear();
    }

    pub fn get_vertices(&self) -> &[FlatGeoPoint] {
        &self.vs
    }

    pub fn is_empty(&self) -> bool {
        self.vs.is_empty()
    }

    pub fn is_only_origin(&self) -> bool {
        self.vs.len() == 1
    }

    pub fn get_origin(&self) -> AFlatGeoPoint {
        AFlatGeoPoint::from_point(self.vs[0], self.height)
    }

    pub fn get_hull(&self, closed: bool) -> &[FlatGeoPoint] {
        if closed { &self.vs[1.min(self.vs.len())..] } else { &self.vs[..] }
    }

    pub fn get_height(&self) -> i32 {
        self.height
    }

    pub fn set_height(&mut self, height: i32) {
        self.height = height;
    }

    pub fn accept_in_range(&self, bb: &FlatBoundingBox, visitor: &mut dyn FlatTriangleFanVisitor, closed: bool) {
        if bb.overlaps(&self.bounding_box) {
            visitor.visit_fan(self.get_origin().point, self.get_hull(closed));
        }
    }
}

#[cfg(test)]
mod w16_tests {
    use super::*;

    #[test]
    fn add_origin_auf_nicht_leerem_faecher_haengt_an() {
        let mut f = FlatTriangleFan::new();
        f.add_origin(&AFlatGeoPoint::from_point(FlatGeoPoint::new(1, 2), 10), 0);
        f.add_origin(&AFlatGeoPoint::from_point(FlatGeoPoint::new(3, 4), 20), 0);
        assert_eq!(f.vs.len(), 2);
        assert_eq!(f.height, 20);
    }
}
