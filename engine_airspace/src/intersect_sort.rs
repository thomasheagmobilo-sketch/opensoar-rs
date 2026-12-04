// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceIntersectSort.{hpp,cpp}: std::priority_queue<pair<double,GeoPoint>, vector, Rank>
// mit libc++-push_heap/pop_heap (Rank: x.first > y.first, also Min-Heap nach t).

use geo_core::GeoPoint;
use rtree_rs::libcxx_algo::{pop_heap, push_heap};

use crate::abstract_airspace::{AbstractAirspace, AirspaceIntersectionVector};

type Intersection = (f64, GeoPoint);

fn rank(x: &Intersection, y: &Intersection) -> bool {
    x.0 > y.0
}

pub struct AirspaceIntersectSort<'a> {
    q: Vec<Intersection>,
    start: GeoPoint,
    airspace: &'a AbstractAirspace,
}

impl<'a> AirspaceIntersectSort<'a> {
    pub fn new(start: GeoPoint, airspace: &'a AbstractAirspace) -> Self {
        Self { q: Vec::new(), start, airspace }
    }

    pub fn add(&mut self, t: f64, p: GeoPoint) {
        if t >= 0.0 {
            self.q.push((t, p));
            push_heap(&mut self.q, rank);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.q.is_empty()
    }

    fn pop(&mut self) {
        let n = self.q.len();
        pop_heap(&mut self.q, n, &mut rank, n);
        self.q.pop();
    }

    pub fn top(&self) -> Option<GeoPoint> {
        if self.airspace.inside_geo(&self.start) {
            return Some(self.start);
        }
        self.q.first().map(|x| x.1)
    }

    pub fn all(&mut self) -> AirspaceIntersectionVector {
        let mut res = AirspaceIntersectionVector::new();
        let mut p_last = self.start;
        let mut waiting = false;
        let mut start = true;
        while !self.q.is_empty() {
            let p_this = self.q[0].1;
            let p_mid = if start { p_last } else { p_last.middle(&p_this) };
            if self.airspace.inside_geo(&p_mid) {
                res.push((p_last, p_this));
                waiting = false;
            } else {
                if self.q[0].0 >= 1.0 {
                    break;
                }
                waiting = true;
            }
            p_last = p_this;
            self.pop();
            start = false;
        }
        if waiting {
            res.push((p_last, p_last));
        }
        res
    }
}
