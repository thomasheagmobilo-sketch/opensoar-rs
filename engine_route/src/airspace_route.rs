// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/AirspaceRoute.hpp/.cpp
//
// Zeiger auf Luftraum-Iteratoren (SearchPointVector::const_iterator) sind Indizes; end() ist None.
// Undefiniertes Verhalten (Dereferenzieren von end() bei leerem Vektor) wird nicht nachgebildet.
use crate::config::RoutePlannerConfig;
use crate::route_link::{RouteLink, RouteLinkBase, RoutePoint};
use crate::route_planner::{RouteHooks, RoutePlanner, RoutePlannerCore};
use crate::terrain_route::{add_nearby_terrain, CheckSecondary, TerrainRoute};
use engine_airspace::predicate::AirspacePredicateHeightRangeExcludeTwo;
use engine_airspace::visitor::{AirspaceIntersectionVisitor, AirspaceVisitor, IntersectionVisitorBase};
use engine_airspace::{AbstractAirspace, AirspacePtr, Airspaces};
use engine_glide::{GlidePolar, GlideSettings};
use geo_core::flat::{AFlatGeoPoint, FlatProjection, FlatRay};
use geo_core::{AGeoPoint, SearchPointVector, SpeedVector};

/// typedef std::pair<AFlatGeoPoint, AFlatGeoPoint> ClearingPair
pub type ClearingPair = (AFlatGeoPoint, AFlatGeoPoint);

#[derive(Clone)]
pub struct RouteAirspaceIntersection {
    pub airspace: Option<AirspacePtr>,
    pub point: RoutePoint,
}

/// Find airspace and location of nearest intercept (class AIV)
struct Aiv<'a> {
    base: IntersectionVisitorBase,
    link: &'a RouteLink,
    min_distance: f64,
    proj: &'a FlatProjection,
    rpolar: &'a crate::route_polars::RoutePolars,
    nearest: (Option<AirspacePtr>, RoutePoint),
}

impl<'a> Aiv<'a> {
    fn new(e: &'a RouteLink, proj: &'a FlatProjection, rpolar: &'a crate::route_polars::RoutePolars) -> Self {
        Self {
            base: IntersectionVisitorBase::default(),
            link: e,
            min_distance: -1.0,
            proj,
            rpolar,
            nearest: (None, e.first()),
        }
    }

    fn get_nearest(&self) -> (Option<AirspacePtr>, RoutePoint) {
        self.nearest.clone()
    }
}

impl<'a> AirspaceVisitor for Aiv<'a> {
    fn visit(&mut self, as_ptr: AirspacePtr) {
        let point = self.base.intersections[0].0;

        let l = self.rpolar.generate_intermediate(
            &self.link.first(),
            &RoutePoint::from_point(self.proj.project_integer(&point), self.link.second().altitude),
            self.proj,
        );

        {
            let as_ = as_ptr.borrow();
            let alt = l.second().altitude as f64;
            if alt < as_.get_base().altitude || alt > as_.get_top().altitude {
                return;
            }
        }

        if self.min_distance < 0.0 || l.d < self.min_distance {
            self.min_distance = l.d;
            self.nearest = (Some(as_ptr), l.second());
        }
    }
}

impl<'a> AirspaceIntersectionVisitor for Aiv<'a> {
    fn base(&mut self) -> &mut IntersectionVisitorBase {
        &mut self.base
    }
}

pub struct AirspaceRoute {
    pub t: TerrainRoute,
    m_airspaces: Airspaces,
    /// mutable RouteAirspaceIntersection m_inx
    m_inx: RouteAirspaceIntersection,
}

impl AirspaceRoute {
    pub fn new() -> Self {
        Self {
            t: TerrainRoute::new(),
            m_airspaces: Airspaces::new(),
            m_inx: RouteAirspaceIntersection { airspace: None, point: RoutePoint::new(0, 0, 0) },
        }
    }

    pub fn airspace_size(&self) -> u32 {
        self.m_airspaces.get_size()
    }

    fn first_intersecting(&self, core: &RoutePlannerCore, e: &RouteLink) -> RouteAirspaceIntersection {
        let origin = core.projection.unproject_integer(e.first().point);
        let dest = core.projection.unproject_integer(e.second().point);
        let mut visitor = Aiv::new(e, &core.projection, &core.rpolars_route);
        self.m_airspaces.visit_intersecting(&origin, &dest, false, &mut visitor);
        let res = visitor.get_nearest();
        RouteAirspaceIntersection { airspace: res.0, point: res.1 }
    }

    fn inside_others(&self, origin: &AGeoPoint) -> Option<AirspacePtr> {
        self.m_airspaces.query_within_range(&origin.point, 1.0).into_iter().next().map(|i| i.get_airspace_ptr())
    }

    fn find_clearing_pair(
        &self,
        spv: &SearchPointVector,
        start: Option<usize>,
        end: Option<usize>,
        dest: &RoutePoint,
    ) -> ClearingPair {
        let mut backwards = false;
        let mut p: ClearingPair = (*dest, *dest);

        let check_others = false;

        let mut i = start;

        let mut j = 0;
        while i != end && j < 2 {
            let idx = match i {
                Some(x) => x,
                None => break,
            };
            let pborder = AFlatGeoPoint::from_point(spv.points[idx].flat_location, dest.altitude); // @todo alt!
            let ray = FlatRay::new(pborder.point, dest.point);

            if spv.intersects_with(&ray) {
                j += 1;
                if j == 1 {
                    i = start;
                    backwards = true;
                    continue;
                }
            } else {
                let gborder = AGeoPoint::new(spv.points[idx].location, pborder.altitude as f64);
                if !check_others || self.inside_others(&gborder).is_none() {
                    if j == 0 {
                        p.0 = pborder;
                    } else if j == 1 {
                        p.1 = pborder;
                    }
                }
            }

            i = Some(if backwards { spv.previous_circular(idx) } else { spv.next_circular(idx) });
        }

        p
    }

    fn get_pairs(&self, spv: &SearchPointVector, start: &RoutePoint, dest: &RoutePoint) -> ClearingPair {
        let i_closest = spv.nearest_index_convex(&start.point);
        let i_furthest = spv.nearest_index_convex(&dest.point);
        self.find_clearing_pair(spv, i_closest, i_furthest, start)
    }

    fn get_backup_pairs(&self, spv: &SearchPointVector, start_: &RoutePoint, intc: &RoutePoint) -> ClearingPair {
        let start = spv.nearest_index_convex(&intc.point).unwrap_or(0);
        let mut p: ClearingPair = (*intc, *intc);

        let i_left = spv.next_circular(start);
        p.0 = AFlatGeoPoint::from_point(spv.points[i_left].flat_location, start_.altitude); // @todo alt!

        let i_right = spv.previous_circular(start);
        p.1 = AFlatGeoPoint::from_point(spv.points[i_right].flat_location, start_.altitude); // @todo alt!

        p
    }

    fn add_nearby_airspace(&mut self, core: &mut RoutePlannerCore, inx: &RouteAirspaceIntersection, e: &RouteLink) {
        let fat: SearchPointVector = match inx.airspace.as_ref() {
            Some(a) => a.borrow_mut().get_clearance(self.m_airspaces.get_projection()).clone(),
            None => return,
        };
        let p = self.get_pairs(&fat, &e.first(), &e.second());
        let pb = self.get_backup_pairs(&fat, &e.first(), &inx.point);

        // process all options
        core.add_candidate_base(&RouteLinkBase::new(e.first(), p.0));
        core.add_candidate_base(&RouteLinkBase::new(e.first(), p.1));
        core.add_candidate_base(&RouteLinkBase::new(e.first(), pb.0));
        core.add_candidate_base(&RouteLinkBase::new(e.first(), pb.1));
    }

    pub fn synchronise(
        &mut self,
        core: &mut RoutePlannerCore,
        master: &Airspaces,
        condition: &dyn Fn(&AbstractAirspace) -> bool,
        origin: &AGeoPoint,
        destination: &AGeoPoint,
    ) {
        // @todo: also synchronise with AirspaceWarningManager to filter out items that are acknowledged.
        core.h_min = std::cmp::min(origin.altitude as i32, std::cmp::min(destination.altitude as i32, core.h_min));
        core.h_max = std::cmp::max(origin.altitude as i32, std::cmp::max(destination.altitude as i32, core.h_max));

        // @todo: have margin for h_max to allow for climb
        let h_condition = AirspacePredicateHeightRangeExcludeTwo::new(core.h_min as f64, core.h_max as f64, *origin, *destination);

        let predicate = |t: &AbstractAirspace| h_condition.call(t) && condition(t);

        if self.m_airspaces.synchronise_in_range(
            master,
            &origin.point.middle(&destination.point),
            0.5 * origin.point.distance(&destination.point),
            &predicate,
        ) && !self.m_airspaces.is_empty()
        {
            core.dirty = true;
        }
    }
}

impl Default for AirspaceRoute {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AirspaceRoute {
    fn drop(&mut self) {
        // clean up, we dont need the clearances any more
        self.m_airspaces.clear_clearances();
    }
}

impl CheckSecondary for AirspaceRoute {
    fn check_secondary(&mut self, core: &mut RoutePlannerCore, e: &RouteLink) -> bool {
        if !core.rpolars_route.is_airspace_enabled() {
            return true; // trivial
        }

        self.m_inx = self.first_intersecting(core, e);
        if self.m_inx.airspace.is_some() {
            core.add_candidate(e);
            return false;
        }
        true
    }
}

impl RouteHooks for AirspaceRoute {
    fn is_clear(&mut self, core: &RoutePlannerCore, e: &RouteLink) -> bool {
        self.m_inx.airspace = None;

        // attempt terrain clearance first
        if !self.t.is_clear_terrain(core, e) {
            return false;
        }

        if !core.rpolars_route.is_airspace_enabled() {
            return true; // trivial
        }

        // passes terrain, so now check airspace clearance
        self.m_inx = self.first_intersecting(core, e);
        self.m_inx.airspace.is_none()
    }

    fn add_nearby(&mut self, core: &mut RoutePlannerCore, e: &RouteLink) {
        if self.m_inx.airspace.is_none() {
            let p = self.t.m_inx_terrain;
            add_nearby_terrain(self, core, &p, e);
        } else {
            let inx = self.m_inx.clone();
            self.add_nearby_airspace(core, &inx, e);
        }
    }

    fn on_solve(&mut self, core: &mut RoutePlannerCore, origin: &AGeoPoint, _destination: &AGeoPoint) {
        if self.m_airspaces.is_empty() {
            core.projection.set_center(origin.point);
        } else {
            core.projection = *self.m_airspaces.get_projection();
        }
    }

    fn is_trivial(&self, core: &RoutePlannerCore) -> bool {
        self.m_airspaces.is_empty() && !core.dirty
    }

    fn reset(&mut self, core: &mut RoutePlannerCore) {
        core.reset();
        self.m_airspaces.clear_clearances();
        self.m_airspaces.clear();
    }
}

impl RoutePlanner<AirspaceRoute> {
    pub fn new_airspace() -> Self {
        let mut p = Self::new(AirspaceRoute::new());
        p.reset(); // Konstruktor AirspaceRoute(): Reset()
        p
    }

    pub fn set_terrain(&mut self, terrain: Option<std::rc::Rc<dyn crate::terrain::RouteTerrain>>) {
        self.d.t.set_terrain(terrain);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_polar_terrain(
        &mut self,
        settings: &GlideSettings,
        config: &RoutePlannerConfig,
        task_polar: &GlidePolar,
        safety_polar: &GlidePolar,
        wind: &SpeedVector,
        height_min_working: i32,
    ) {
        self.d.t.update_polar(&mut self.core, settings, config, task_polar, safety_polar, wind, height_min_working);
    }

    pub fn solve_reach(
        &mut self, origin: &AGeoPoint, config: &RoutePlannerConfig, h_ceiling: i32, do_solve: bool, working: bool,
    ) -> crate::reach_fan::ReachFan {
        self.d.t.solve_reach(origin, config, h_ceiling, do_solve, working)
    }

    pub fn intersection(&self, origin: &AGeoPoint, destination: &AGeoPoint) -> geo_core::GeoPoint {
        self.d.t.intersection(&self.core, origin, destination)
    }

    pub fn synchronise(
        &mut self,
        master: &Airspaces,
        condition: &dyn Fn(&AbstractAirspace) -> bool,
        origin: &AGeoPoint,
        destination: &AGeoPoint,
    ) {
        self.d.synchronise(&mut self.core, master, condition, origin, destination);
    }

    pub fn airspace_size(&self) -> u32 {
        self.d.airspace_size()
    }
}
