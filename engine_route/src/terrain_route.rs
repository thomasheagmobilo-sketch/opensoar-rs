// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/TerrainRoute.hpp/.cpp
//
// TerrainRoute ist Basisklasse von AirspaceRoute: CheckSecondary ist virtuell (Trait CheckSecondary), die
// virtuellen Methoden der Basis RoutePlanner liegen im Trait RouteHooks.
use crate::config::{ConfigPolar, RoutePlannerConfig};
use crate::reach_fan::ReachFan;
use crate::route_link::{RouteLink, RouteLinkBase, RoutePoint};
use crate::route_planner::{RouteHooks, RoutePlannerCore};
use crate::route_polars::RoutePolars;
use crate::terrain::RouteTerrain;
use engine_glide::{GlidePolar, GlideSettings};
use geo_core::{AGeoPoint, GeoPoint, SpeedVector};
use geo_core::flat::{FlatGeoPoint, FlatProjection};
use std::rc::Rc;

/// virtual bool CheckSecondary(const RouteLink &e) (Standard: true)
pub trait CheckSecondary {
    fn check_secondary(&mut self, _core: &mut RoutePlannerCore, _e: &RouteLink) -> bool {
        true
    }
}

pub struct TerrainRoute {
    terrain: Option<Rc<dyn RouteTerrain>>,
    rpolars_reach: RoutePolars,
    rpolars_reach_working: RoutePolars,
    /// mutable RoutePoint m_inx_terrain
    pub m_inx_terrain: RoutePoint,
}

impl TerrainRoute {
    pub fn new() -> Self {
        Self {
            terrain: None,
            rpolars_reach: RoutePolars::new(),
            rpolars_reach_working: RoutePolars::new(),
            m_inx_terrain: RoutePoint::new(0, 0, 0),
        }
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<dyn RouteTerrain>>) {
        self.terrain = terrain;
    }

    pub fn get_reach_polar(&self) -> &RoutePolars {
        &self.rpolars_reach
    }

    #[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
    pub fn update_polar(
        &mut self,
        core: &mut RoutePlannerCore,
        settings: &GlideSettings,
        config: &RoutePlannerConfig,
        task_polar: &GlidePolar,
        safety_polar: &GlidePolar,
        wind: &SpeedVector,
        height_min_working: i32,
    ) {
        core.update_polar(settings, config, task_polar, wind);

        match config.reach_polar_mode {
            ConfigPolar::TASK => {
                // make copy to avoid waste
                self.rpolars_reach = core.rpolars_route.clone();
            }
            ConfigPolar::SAFETY => {
                self.rpolars_reach.set_config(config, i32::MAX, i32::MAX);
                self.rpolars_reach.initialise(settings, safety_polar, wind, 0);
            }
        }

        self.rpolars_reach_working.set_config(config, i32::MAX, i32::MAX);
        self.rpolars_reach_working.initialise(settings, task_polar, wind, height_min_working);
    }

    pub fn solve_reach(
        &mut self,
        origin: &AGeoPoint,
        config: &RoutePlannerConfig,
        h_ceiling: i32,
        do_solve: bool,
        working: bool,
    ) -> ReachFan {
        let rpolars = if working { &mut self.rpolars_reach_working } else { &mut self.rpolars_reach };
        rpolars.set_config(config, origin.altitude as i32, h_ceiling);

        let mut reach = ReachFan::new();
        reach.solve(origin, rpolars, self.terrain.as_deref(), do_solve);
        reach
    }

    pub fn intersection(&self, core: &RoutePlannerCore, origin: &AGeoPoint, destination: &AGeoPoint) -> GeoPoint {
        let proj = FlatProjection::new(origin.point);
        core.rpolars_route.intersection(origin, destination, self.terrain.as_deref(), &proj)
    }

    /// TerrainRoute::IsClear
    pub fn is_clear_terrain(&mut self, core: &RoutePlannerCore, e: &RouteLink) -> bool {
        let terrain = match self.terrain.as_deref() {
            Some(t) if t.is_defined() => t,
            _ => return true,
        };

        let inp = core.rpolars_route.check_clearance(e, terrain, &core.projection);
        if let Some(p) = inp {
            self.m_inx_terrain = p;
        }
        inp.is_none()
    }
}

impl Default for TerrainRoute {
    fn default() -> Self {
        Self::new()
    }
}

impl CheckSecondary for TerrainRoute {}

impl RouteHooks for TerrainRoute {
    fn is_clear(&mut self, core: &RoutePlannerCore, e: &RouteLink) -> bool {
        self.is_clear_terrain(core, e)
    }

    fn add_nearby(&mut self, core: &mut RoutePlannerCore, e: &RouteLink) {
        let p = self.m_inx_terrain;
        add_nearby_terrain(self, core, &p, e);
    }
}

fn add_nearby_terrain_sweep(core: &mut RoutePlannerCore, p: &RoutePoint, c_link: &RouteLink, sign: i32) {
    // dont add if no distance
    if c_link.first().point == p.point {
        return;
    }

    // make short link neighbouring last intercept
    let link_divert = core.rpolars_route.neighbour_link(&c_link.first(), p, &core.projection, sign);

    // dont add directions 90 degrees away from target
    if link_divert.base.dot_product(&c_link.base) <= 0 {
        return;
    }

    // ensure the target is achievable due to climb constraints
    if !core.rpolars_route.is_achievable(&link_divert, false) {
        return;
    }

    // don't add if inside hull
    if !core.is_hull_extended(&link_divert.second()) {
        return;
    }

    core.add_candidate(&link_divert);
}

/// TerrainRoute::AddNearbyTerrain (ruft CheckSecondary/IsClear der abgeleiteten Klasse virtuell)
pub fn add_nearby_terrain<D: RouteHooks + CheckSecondary>(d: &mut D, core: &mut RoutePlannerCore, p: &RoutePoint, e: &RouteLink) {
    let c_link = RouteLink::new(e.first(), *p, &core.projection);

    // dont process at all if too short
    if c_link.base.is_short() {
        return;
    }

    // give secondary intersect method a chance to catch earlier intercept
    if !d.check_secondary(core, &c_link) {
        return;
    }

    // got this far, only process if first time here
    if !core.is_set_unique(&c_link.base) {
        return;
    }

    // add deflecting paths to get around obstacle
    if c_link.d > 0.0 {
        let end = RouteLinkBase::new(e.first(), core.astar_goal);
        let goal_point: FlatGeoPoint = core.astar_goal.point;
        if e.second().point == goal_point {
            // if this link was shooting directly for goal, try both directions
            add_nearby_terrain_sweep(core, p, e, 1);
            add_nearby_terrain_sweep(core, p, e, -1);
        } else if e.base.dot_product(&end) > 0 {
            // this link was already deflecting, so keep deflecting in same direction
            // until we get 90 degrees to goal (no backtracking)
            add_nearby_terrain_sweep(core, p, e, if e.base.cross_product(&end) > 0 { 1 } else { -1 });
        }
    }

    if !core.rpolars_route.is_achievable(&c_link, false) {
        return; // cant reach this
    }

    // add clearance to intercept path
    core.link_cleared(&c_link);

    // and add a shortcut option to this intercept point
    let second = c_link.second();
    core.add_shortcut(d, &second);
}

impl crate::route_planner::RoutePlanner<TerrainRoute> {
    pub fn new_terrain() -> Self {
        Self::new(TerrainRoute::new())
    }

    pub fn set_terrain(&mut self, terrain: Option<Rc<dyn RouteTerrain>>) {
        self.d.set_terrain(terrain);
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
        self.d.update_polar(&mut self.core, settings, config, task_polar, safety_polar, wind, height_min_working);
    }

    pub fn solve_reach(&mut self, origin: &AGeoPoint, config: &RoutePlannerConfig, h_ceiling: i32, do_solve: bool, working: bool) -> ReachFan {
        self.d.solve_reach(origin, config, h_ceiling, do_solve, working)
    }

    pub fn intersection(&self, origin: &AGeoPoint, destination: &AGeoPoint) -> GeoPoint {
        self.d.intersection(&self.core, origin, destination)
    }
}
