// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/FlatTriangleFanTree.hpp/.cpp, ReachFanParms.hpp
use crate::flat_triangle_fan::{FlatTriangleFan, FlatTriangleFanVisitor};
use crate::route_link::{RouteLink, RoutePoint};
use crate::route_polar::{ROUTEPOLAR_POINTS, ROUTEPOLAR_Q1};
use crate::route_polars::RoutePolars;
use crate::terrain::RouteTerrain;
use geo_core::flat::{AFlatGeoPoint, FlatBoundingBox, FlatGeoPoint, FlatProjection};
use geo_core::GeoPoint;

const BUFFER: u32 = 1;
const MAX_DEPTH: u32 = 4;
const MAX_VERTICES: u32 = 2000;
pub const MIN_STEP: u32 = 25;
pub const MAX_FANS: u32 = 300;
const REACH_SWEEP: u32 = ROUTEPOLAR_Q1 - BUFFER;

pub struct ReachFanParms<'a> {
    pub rpolars: &'a RoutePolars,
    pub projection: &'a FlatProjection,
    pub terrain: Option<&'a dyn RouteTerrain>,
    pub terrain_base: i32,
    pub terrain_counter: u32,
    pub fan_counter: u32,
    pub vertex_counter: u32,
    pub set_depth: u8,
}

impl<'a> ReachFanParms<'a> {
    pub fn new(
        rpolars: &'a RoutePolars, projection: &'a FlatProjection, terrain_base: i16, terrain: Option<&'a dyn RouteTerrain>,
    ) -> Self {
        Self {
            rpolars,
            projection,
            terrain,
            terrain_base: terrain_base as i32,
            terrain_counter: 0,
            fan_counter: 0,
            vertex_counter: 0,
            set_depth: 0,
        }
    }

    pub fn reach_intercept(&self, index: i32, flat_origin: &AFlatGeoPoint, origin: &GeoPoint) -> FlatGeoPoint {
        self.rpolars.reach_intercept(index, flat_origin, origin, self.terrain, self.projection)
    }
}

fn almost_the_same(p1: FlatGeoPoint, p2: FlatGeoPoint) -> bool {
    let k = p1 - p2;
    let dmax = std::cmp::max(k.x.wrapping_abs() as u32, k.y.wrapping_abs() as u32);
    dmax <= 1
}

fn too_close(p1: FlatGeoPoint, p2: FlatGeoPoint) -> bool {
    let k = p1 - p2;
    let dmax = std::cmp::max(k.x.wrapping_abs() as u32, k.y.wrapping_abs() as u32);
    dmax < MIN_STEP
}

#[derive(Clone, Debug, Default)]
pub struct FlatTriangleFanTree {
    pub fan: FlatTriangleFan,
    bb_children: FlatBoundingBox,
    /// forward_list: emplace_front => neuestes Kind zuerst (Index 0)
    pub children: Vec<FlatTriangleFanTree>,
    depth: u8,
    gaps_filled: bool,
}

impl FlatTriangleFanTree {
    pub fn new(depth: u8) -> Self {
        Self { depth, ..Default::default() }
    }

    pub fn clear(&mut self) {
        self.fan.clear();
        self.children.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.fan.is_empty()
    }

    pub fn get_height(&self) -> i32 {
        self.fan.get_height()
    }

    fn is_root(&self) -> bool {
        self.depth == 0
    }

    fn calc_bounding_box(&mut self) -> FlatBoundingBox {
        self.bb_children = *self.fan.calc_bounding_box();
        for child in self.children.iter_mut() {
            let b = child.calc_bounding_box();
            self.bb_children.merge(&b);
        }
        self.bb_children
    }

    pub fn fill_reach_root(&mut self, origin: &AFlatGeoPoint, parms: &mut ReachFanParms) {
        self.gaps_filled = false;
        self.fill_reach(origin, 0, ROUTEPOLAR_POINTS as i32, parms);
        parms.set_depth = 0;
        while (parms.set_depth as u32) < MAX_DEPTH {
            if !self.fill_depth(origin, parms) {
                break;
            }
            parms.set_depth += 1;
        }
        self.calc_bounding_box();
    }

    pub fn dummy_reach(&mut self, ao: &AFlatGeoPoint) {
        // Original: assert(children.empty()) - im Release (NDEBUG) ohne Wirkung.
        self.fan.add_origin(ao, 0);
        self.calc_bounding_box();
    }

    pub fn is_dummy(&self) -> bool {
        self.fan.is_only_origin() && self.children.is_empty()
    }

    fn fill_depth(&mut self, origin: &AFlatGeoPoint, parms: &mut ReachFanParms) -> bool {
        if self.depth == parms.set_depth {
            if self.gaps_filled {
                return true;
            }
            self.gaps_filled = true;
            if parms.vertex_counter > MAX_VERTICES {
                return false;
            }
            if parms.fan_counter > MAX_FANS {
                return false;
            }
            self.fill_gaps(origin, parms);
        } else if self.depth < parms.set_depth {
            for child in self.children.iter_mut() {
                if !child.fill_depth(origin, parms) {
                    return false;
                }
            }
        }
        true
    }

    fn fill_reach(&mut self, origin: &AFlatGeoPoint, index_low: i32, index_high: i32, parms: &ReachFanParms) -> bool {
        let geo_origin = parms.projection.unproject_integer(origin.point);
        self.fan.set_height(origin.altitude);

        if !self.is_root() {
            let index_mid = index_high.wrapping_add(index_low) / 2;
            let x_mid = parms.reach_intercept(index_mid, origin, &geo_origin);
            if too_close(x_mid, origin.point) {
                return false;
            }
        }

        self.fan.add_origin(origin, index_high.wrapping_sub(index_low) as usize);
        let mut index = index_low;
        while index < index_high {
            let mut x = parms.reach_intercept(index, origin, &geo_origin);
            if almost_the_same(origin.point, x) {
                x = origin.point;
            }
            self.fan.add_point(x);
            index += 1;
        }
        let root = self.is_root();
        self.fan.commit_points(root)
    }

    fn fill_gaps(&mut self, origin: &AFlatGeoPoint, parms: &mut ReachFanParms) {
        let vertices: Vec<FlatGeoPoint> = self.fan.get_vertices().to_vec();
        if vertices.len() > 2 && parms.rpolars.is_turning_reach_enabled() {
            let mut e_last = RouteLink::new(RoutePoint::from_point(vertices[0], 0), *origin, parms.projection);
            let mut x_last = 0usize;
            let mut x = 1usize;
            while x != vertices.len() {
                if too_close(vertices[x], origin.point) || too_close(vertices[x_last], origin.point) {
                    x_last = x;
                    x += 1;
                    continue;
                }
                let e = RouteLink::new(RoutePoint::from_point(vertices[x], 0), *origin, parms.projection);
                self.check_gap(origin, &e_last, &e, parms);
                e_last = e;
                x_last = x;
                x += 1;
            }
        }
    }

    #[allow(clippy::manual_checked_ops)] // Ablauf wie C++
    pub fn update_terrain_base(&mut self, o: FlatGeoPoint, parms: &mut ReachFanParms) {
        let terrain = match parms.terrain {
            None => {
                parms.terrain_base = 0;
                return;
            }
            Some(t) => t,
        };
        for &x in self.fan.get_vertices() {
            let av = (o + x).scaled(0.5);
            let p = parms.projection.unproject_integer(av);
            let h = terrain.get_height(&p);
            if h.is_water() {
                parms.terrain_counter = parms.terrain_counter.wrapping_add(1);
            } else if !h.is_invalid() {
                parms.terrain_counter = parms.terrain_counter.wrapping_add(1);
                parms.terrain_base = parms.terrain_base.wrapping_add(h.get_value() as i32);
            }
        }
        if parms.terrain_counter != 0 {
            // int /= unsigned: Division im vorzeichenlosen Bereich
            parms.terrain_base = ((parms.terrain_base as u32) / parms.terrain_counter) as i32;
        }
    }

    fn check_gap(&mut self, n: &AFlatGeoPoint, e_1: &RouteLink, e_2: &RouteLink, parms: &mut ReachFanParms) -> bool {
        let side = e_1.d > e_2.d;
        let e_long = if side { e_1 } else { e_2 };
        let e_short = if side { e_2 } else { e_1 };
        if e_short.d >= e_long.d {
            return false;
        }
        let p_long = e_long.first().point;
        let f0 = e_short.d * e_long.inv_d;
        let h_loss = parms
            .rpolars
            .calc_glide_arrival(n, p_long, parms.projection)
            .wrapping_sub(n.altitude);
        let dp = p_long - n.point;
        let (index_left, index_right): (i32, i32);
        if !side {
            index_left = e_long.polar_index.wrapping_sub(REACH_SWEEP) as i32;
            index_right = e_long.polar_index.wrapping_sub(BUFFER) as i32;
        } else {
            index_left = e_long.polar_index.wrapping_add(BUFFER) as i32;
            index_right = e_long.polar_index.wrapping_add(REACH_SWEEP) as i32;
        }
        let mut f = f0;
        while f < 0.9 {
            let px = dp.scaled(f) + n.point;
            let h = ((n.altitude as f64) + f * (h_loss as f64)) as i32;
            let x = AFlatGeoPoint::from_point(px, h);
            let mut child = FlatTriangleFanTree::new(self.depth.wrapping_add(1));
            if child.fill_reach(&x, index_left, index_right, parms) {
                parms.vertex_counter = parms.vertex_counter.wrapping_add(child.fan.get_vertices().len() as u32);
                parms.fan_counter = parms.fan_counter.wrapping_add(1);
                self.children.insert(0, child);
                return true;
            }
            f += 0.1;
        }
        false
    }

    pub fn direct_arrival(&self, dest: FlatGeoPoint, parms: &ReachFanParms) -> i32 {
        assert!(!self.is_empty());
        parms.rpolars.calc_glide_arrival(&self.fan.get_origin(), dest, parms.projection)
    }

    pub fn find_positive_arrival(&self, n: FlatGeoPoint, parms: &ReachFanParms, arrival_height: &mut i32) -> bool {
        if self.get_height() < *arrival_height {
            return false;
        }
        if !self.bb_children.is_inside(n) {
            return false;
        }
        if self.fan.is_inside(n, self.is_root()) {
            let h = parms.rpolars.calc_glide_arrival(&self.fan.get_origin(), n, parms.projection);
            if h > *arrival_height {
                *arrival_height = h;
                return true;
            }
            return false;
        }
        let mut retval = false;
        for child in self.children.iter() {
            if child.find_positive_arrival(n, parms, arrival_height) {
                retval = true;
            }
        }
        retval
    }

    pub fn accept_in_range(&self, bb: &FlatBoundingBox, visitor: &mut dyn FlatTriangleFanVisitor) {
        if !bb.overlaps(&self.bb_children) {
            return;
        }
        self.fan.accept_in_range(bb, visitor, self.is_root());
        for child in self.children.iter() {
            child.accept_in_range(bb, visitor);
        }
    }
}
