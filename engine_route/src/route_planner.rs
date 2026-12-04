// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/RoutePlanner.hpp/.cpp, Route.hpp
//
// Virtuelle Methoden des C++-Originals (IsClear, AddNearby, OnSolve, IsTrivial, Reset) sind im Trait RouteHooks;
// RoutePlannerCore enthält die Basisklassen-Daten, RoutePlanner<D> verbindet Kern und abgeleitete Klasse.
// unique_links wird nur mit insert/clear benutzt (nie iteriert): HashSet mit Schlüssel (first.point, second.point)
// entspricht RouteLinkBaseEqual (Höhe ohne Bedeutung); die Hash-Reihenfolge ist unbeobachtbar.
use crate::astar::{AStar, AStarPriorityValue};
use crate::config::RoutePlannerConfig;
use crate::route_link::{RouteLink, RouteLinkBase, RoutePoint};
use crate::route_polars::RoutePolars;
use engine_glide::{GlidePolar, GlideSettings};
use geo_core::flat::{AFlatGeoPoint, FlatGeoPoint, FlatProjection};
use geo_core::{AGeoPoint, SearchPoint, SearchPointVector, SpeedVector};
use std::collections::{HashSet, VecDeque};

/// typedef std::vector<AGeoPoint> Route
pub type Route = Vec<AGeoPoint>;

/// struct StaticRoute : TrivialArray<AGeoPoint, 64>
#[derive(Clone, Debug, Default)]
pub struct StaticRoute {
    items: Vec<AGeoPoint>,
}

impl StaticRoute {
    pub const CAPACITY: usize = 64;

    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn full(&self) -> bool {
        self.items.len() >= Self::CAPACITY
    }

    pub fn push_back(&mut self, p: AGeoPoint) {
        self.items.push(p);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn as_slice(&self) -> &[AGeoPoint] {
        &self.items
    }

    /// operator=(const Route&): kopiert höchstens 64 Elemente
    pub fn assign(&mut self, src: &Route) {
        self.clear();
        for p in src.iter() {
            if self.full() {
                break;
            }
            self.push_back(*p);
        }
    }
}

type LinkKey = (FlatGeoPoint, FlatGeoPoint);

fn link_key(e: &RouteLinkBase) -> LinkKey {
    (e.first.point, e.second.point)
}

/// Abgeleitete Klasse (TerrainRoute, AirspaceRoute): die virtuellen Methoden.
pub trait RouteHooks {
    fn is_clear(&mut self, core: &RoutePlannerCore, e: &RouteLink) -> bool;
    fn add_nearby(&mut self, core: &mut RoutePlannerCore, e: &RouteLink);

    fn on_solve(&mut self, core: &mut RoutePlannerCore, origin: &AGeoPoint, _destination: &AGeoPoint) {
        core.projection.set_center(origin.point);
    }

    fn is_trivial(&self, core: &RoutePlannerCore) -> bool {
        !core.dirty
    }

    fn reset(&mut self, core: &mut RoutePlannerCore) {
        core.reset();
    }
}

pub struct RoutePlannerCore {
    pub dirty: bool,
    pub projection: FlatProjection,
    pub rpolars_route: RoutePolars,
    pub h_min: i32,
    pub h_max: i32,
    planner: AStar<RoutePoint>,
    search_hull: SearchPointVector,
    unique_links: HashSet<LinkKey>,
    links: VecDeque<RouteLink>,
    solution_route: Route,
    origin_last: AFlatGeoPoint,
    destination_last: AFlatGeoPoint,
    pub astar_goal: RoutePoint,
}

impl RoutePlannerCore {
    pub fn new() -> Self {
        let mut c = Self {
            dirty: true,
            projection: FlatProjection::default(),
            rpolars_route: RoutePolars::new(),
            h_min: 0,
            h_max: 0,
            planner: AStar::new(),
            search_hull: SearchPointVector::new(),
            unique_links: HashSet::new(),
            links: VecDeque::new(),
            solution_route: Vec::new(),
            origin_last: AFlatGeoPoint::new(0, 0, 0),
            destination_last: AFlatGeoPoint::new(0, 0, 0),
            astar_goal: AFlatGeoPoint::new(0, 0, 0),
        };
        c.reset();
        c
    }

    /// RoutePlanner::Reset (Basisversion)
    pub fn reset(&mut self) {
        self.origin_last = AFlatGeoPoint::new(0, 0, 0);
        self.destination_last = AFlatGeoPoint::new(0, 0, 0);
        self.dirty = true;
        self.solution_route.clear();
        self.planner.clear();
        self.unique_links.clear();
        self.h_min = -1;
        self.h_max = 0;
        self.search_hull.clear();
    }

    pub fn get_solution(&self) -> &Route {
        &self.solution_route
    }

    pub fn update_polar(&mut self, settings: &GlideSettings, config: &RoutePlannerConfig, task_polar: &GlidePolar, wind: &SpeedVector) {
        self.rpolars_route.set_config(config, i32::MAX, i32::MAX);
        self.rpolars_route.initialise(settings, task_polar, wind, 0);
    }

    pub fn is_set_unique(&mut self, e: &RouteLinkBase) -> bool {
        self.unique_links.insert(link_key(e))
    }

    pub fn add_candidate_base(&mut self, e: &RouteLinkBase) {
        if e.is_short() {
            return;
        }
        if !self.is_set_unique(e) {
            return;
        }
        let c_link = self.rpolars_route.generate_intermediate(&e.first, &e.second, &self.projection);
        self.links.push_back(c_link);
    }

    pub fn add_candidate(&mut self, e: &RouteLink) {
        if !self.is_set_unique(&e.base) {
            return;
        }
        self.links.push_back(*e);
    }

    pub fn link_cleared(&mut self, e: &RouteLink) -> bool {
        let is_final = e.second() == self.astar_goal;

        if !self.rpolars_route.is_achievable(e, true) {
            return false;
        }

        let g = self.rpolars_route.calc_time(e);
        if g == u32::MAX {
            return false;
        }

        let e_rem = RouteLink::new(e.second(), self.astar_goal, &self.projection);
        if !self.rpolars_route.is_achievable(&e_rem, false) {
            return false;
        }

        let h = self.rpolars_route.calc_time(&e_rem);
        if h == u32::MAX {
            return false;
        }

        let v = AStarPriorityValue::new_gh(
            if is_final { RoutePolars::round_time(g.wrapping_add(h)) } else { g },
            if is_final { 0 } else { RoutePolars::round_time(h) },
        );

        self.planner.reserve(AStar::<RoutePoint>::DEFAULT_QUEUE_SIZE);
        self.planner.link(e.second(), e.first(), &v);
        true
    }

    pub fn add_shortcut<D: RouteHooks>(&mut self, d: &mut D, node: &RoutePoint) {
        let previous = self.planner.get_predecessor(node);
        if previous == *node {
            return;
        }

        let mut pre = previous;
        let mut ok = true;
        loop {
            let pre_new = self.planner.get_predecessor(&pre);
            if pre_new.point != previous.point {
                ok = false;
            }
            if pre_new == pre {
                return;
            }
            pre = pre_new;
            if !ok {
                break;
            }
        }

        let mut r_shortcut = RouteLink::new(pre, *node, &self.projection);
        if pre.altitude > node.altitude {
            return;
        }

        let vh = self.rpolars_route.calc_v_height(&r_shortcut) as i32;
        if !self.rpolars_route.can_climb() {
            r_shortcut.base.second.altitude = r_shortcut.base.first.altitude.wrapping_add(vh);
        }

        if d.is_clear(self, &r_shortcut) {
            self.link_cleared(&r_shortcut);
        }
    }

    fn add_edges<D: RouteHooks>(&mut self, d: &mut D, e: &RouteLink) {
        let this_short = e.base.is_short();

        if !d.is_clear(self, e) {
            if !this_short {
                d.add_nearby(self, e);
            }
            return;
        }

        if !self.rpolars_route.is_achievable(e, false) {
            return;
        }

        if !this_short {
            self.link_cleared(e);
        }

        let second = e.second();
        self.add_shortcut(d, &second);
    }

    pub fn is_hull_extended(&mut self, p: &RoutePoint) -> bool {
        if self.search_hull.is_inside_flat(&p.point) {
            return false;
        }

        let sp = SearchPoint::from_flat(p.point, &self.projection);
        self.search_hull.points.push(sp);
        self.search_hull.prune_interior();
        true
    }

    fn find_solution(&self, final_point: &RoutePoint, this_route: &mut Route) -> u32 {
        // we are iterating from goal (aircraft) backwards to start (target)
        let mut p = *final_point;
        let mut finished = false;

        this_route.insert(0, AGeoPoint::new(self.projection.unproject_integer(p.point), p.altitude as f64));

        loop {
            let p_last = p;
            p = self.planner.get_predecessor(&p);

            if p == p_last {
                finished = true;
            } else {
                if p.altitude < p_last.altitude && p.point != p_last.point {
                    // create intermediate point for part cruise, part glide
                    let l = RouteLink::new(p, p_last, &self.projection);
                    let vh = self.rpolars_route.calc_v_height(&l);
                    if vh > (p_last.altitude.wrapping_sub(p.altitude)) as f64 {
                        // climb was cut off
                        let f = (p_last.altitude.wrapping_sub(p.altitude)) as f64 / vh;
                        let gp = self.projection.unproject_integer(p.point);
                        let gp_last = self.projection.unproject_integer(p_last.point);
                        let gp_int = AGeoPoint::new(gp.interpolate(&gp_last, f), p_last.altitude as f64);
                        this_route.insert(0, gp_int);
                    }
                } else if p.altitude > p_last.altitude {
                    // create intermediate point for jump at end
                    let gp_int = AGeoPoint::new(self.projection.unproject_integer(p_last.point), p.altitude as f64);
                    this_route.insert(0, gp_int);
                }

                this_route.insert(0, AGeoPoint::new(self.projection.unproject_integer(p.point), p.altitude as f64));
            }
            if finished {
                break;
            }
        }

        self.planner.get_node_value(final_point).h
    }
}

impl Default for RoutePlannerCore {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RoutePlanner<D: RouteHooks> {
    pub core: RoutePlannerCore,
    pub d: D,
}

impl<D: RouteHooks> RoutePlanner<D> {
    pub fn new(d: D) -> Self {
        Self { core: RoutePlannerCore::new(), d }
    }

    pub fn reset(&mut self) {
        self.d.reset(&mut self.core);
    }

    pub fn get_solution(&self) -> &Route {
        self.core.get_solution()
    }

    pub fn solve(&mut self, origin: &AGeoPoint, destination: &AGeoPoint, config: &RoutePlannerConfig, h_ceiling: i32) -> bool {
        let Self { core, d } = self;

        d.on_solve(core, origin, destination);
        let cruise = if destination.altitude > origin.altitude { destination.altitude } else { origin.altitude };
        core.rpolars_route.set_config(config, cruise as i32, h_ceiling);

        {
            let s_origin = AFlatGeoPoint::from_point(core.projection.project_integer(&origin.point), origin.altitude as i32);
            let s_destination = AFlatGeoPoint::from_point(core.projection.project_integer(&destination.point), destination.altitude as i32);

            if s_origin != core.origin_last || s_destination != core.destination_last {
                core.dirty = true;
            }

            if d.is_trivial(core) {
                return false;
            }

            core.dirty = false;
            core.origin_last = s_origin;
            core.destination_last = s_destination;

            core.h_min = std::cmp::min(s_origin.altitude, s_destination.altitude);
            core.h_max = core.rpolars_route.cruise_altitude;
        }

        core.solution_route.clear();
        core.solution_route.push(*origin);
        core.solution_route.push(*destination);

        if !core.rpolars_route.is_terrain_enabled() && !core.rpolars_route.is_airspace_enabled() {
            return false; // trivial
        }

        core.search_hull.clear();
        let sp0 = SearchPoint::from_flat(core.origin_last.point, &core.projection);
        core.search_hull.points.push(sp0);

        let start: RoutePoint = core.origin_last;
        core.astar_goal = core.destination_last;

        let e_test = RouteLink::new(start, core.astar_goal, &core.projection);
        if e_test.base.is_short() {
            return false;
        }
        if !core.rpolars_route.is_achievable(&e_test, false) {
            return false;
        }

        let mut retval = false;
        core.planner.restart(start);

        let mut best_d: u32 = u32::MAX;

        while !core.planner.is_empty() {
            let node = core.planner.pop();

            core.h_min = std::cmp::min(core.h_min, node.altitude);
            core.h_max = std::cmp::max(core.h_max, node.altitude);

            let is_final = node == core.astar_goal;
            if is_final {
                if !retval {
                    best_d = u32::MAX;
                }
                retval = true;
            }

            if is_final {
                // copy improving solutions
                let mut this_solution: Route = Vec::new();
                let dd = core.find_solution(&node, &mut this_solution);
                if dd < best_d {
                    best_d = dd;
                    core.solution_route = this_solution;
                }
            }

            if retval {
                break; // want top solution only
            }

            // shoot for final
            let e = RouteLink::new(node, core.astar_goal, &core.projection);
            if core.is_set_unique(&e.base) {
                core.add_edges(d, &e);
            }

            while let Some(front) = core.links.pop_front() {
                core.add_edges(d, &front);
            }
        }

        if retval {
            // correct solution for rounding
            for i in core.solution_route.iter_mut() {
                let p = core.projection.project_integer(&i.point);
                if p == core.origin_last.point {
                    *i = AGeoPoint::new(origin.point, i.altitude);
                } else if p == core.destination_last.point {
                    *i = AGeoPoint::new(destination.point, i.altitude);
                }
            }
        } else {
            core.solution_route.clear();
            core.solution_route.push(*origin);
            core.solution_route.push(*destination);
        }

        core.planner.clear();
        core.unique_links.clear();
        retval
    }

    pub fn update_polar(&mut self, settings: &GlideSettings, config: &RoutePlannerConfig, task_polar: &GlidePolar, wind: &SpeedVector) {
        self.core.update_polar(settings, config, task_polar, wind);
    }
}
