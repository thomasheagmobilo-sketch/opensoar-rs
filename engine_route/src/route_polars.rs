// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/RoutePolars.hpp/.cpp
use crate::config::RoutePlannerConfig;
use crate::route_link::{RouteLink, RoutePoint};
use crate::route_polar::{RoutePolar, ROUTEPOLAR_POINTS};
use crate::terrain::RouteTerrain;
use engine_glide::{GlidePolar, GlideSettings};
use geo_core::flat::{AFlatGeoPoint, FlatGeoPoint, FlatProjection};
use geo_core::{AGeoPoint, GeoPoint, SpeedVector};

const MC_CEILING_PENALTY_FACTOR: f64 = 5.0;

#[derive(Clone, Debug)]
pub struct RoutePolars {
    polar_glide: RoutePolar,
    polar_cruise: RoutePolar,
    /// Reciprocal of MacCready value (s/m)
    inv_mc: f64,
    /// Minimum working height (m)
    height_min_working: i32,
    config: RoutePlannerConfig,
    /// Altitude (m) above which climbs become slow
    pub cruise_altitude: i32,
    /// Altitude (m) above which the aircraft cannot climb
    pub climb_ceiling: i32,
}

impl Default for RoutePolars {
    /// C++-Standardkonstruktor lässt inv_mc usw. unbelegt; hier Nullen (Treiber ruft Initialise/SetConfig).
    fn default() -> Self {
        Self {
            polar_glide: RoutePolar::default(),
            polar_cruise: RoutePolar::default(),
            inv_mc: 0.0,
            height_min_working: 0,
            config: RoutePlannerConfig::default(),
            cruise_altitude: 0,
            climb_ceiling: 0,
        }
    }
}

impl RoutePolars {
    pub fn new() -> Self {
        Self::default()
    }

    fn msl_intercept(&self, index: i32, fp: FlatGeoPoint, altitude: f64, proj: &FlatProjection) -> FlatGeoPoint {
        let safe_index = (index as u32) % ROUTEPOLAR_POINTS;
        let d = altitude * self.polar_glide.get_point(safe_index as usize).inv_gradient;
        let scale = proj.get_approximate_scale();
        let steps = ((d / scale) as i32).wrapping_add(1);
        let mut dp = RoutePolar::index_to_dxdy(safe_index as i32);
        dp.x = dp.x.wrapping_mul(steps) >> 7;
        dp.y = dp.y.wrapping_mul(steps) >> 7;
        fp + dp
    }

    pub fn initialise(&mut self, settings: &GlideSettings, polar: &GlidePolar, wind: &SpeedVector, height_min_working: i32) {
        self.polar_glide.initialise(settings, polar, wind, true);
        self.polar_cruise.initialise(settings, polar, wind, false);
        self.inv_mc = MC_CEILING_PENALTY_FACTOR * polar.get_inv_mc();
        // C++: int-Differenz (signed, UB bei Ueberlauf; arm64 rechnet modulo 2^32)
        self.height_min_working = std::cmp::max(0, height_min_working.wrapping_sub(self.get_safety_height()));
    }

    pub fn round_time(val: u32) -> u32 {
        val | 0x07
    }

    pub fn calc_time(&self, link: &RouteLink) -> u32 {
        let dh = link.second().altitude.wrapping_sub(link.first().altitude);
        if dh < 0 && self.inv_mc <= 0.0 {
            return u32::MAX;
        }
        let g = self.polar_glide.get_point(link.polar_index as usize);
        let c = self.polar_cruise.get_point(link.polar_index as usize);
        let rho = if dh > 0 { f64::min(1.0, (dh as f64) * link.inv_d * g.inv_gradient) } else { 0.0 };
        if rho < 1.0 && !c.valid {
            return u32::MAX;
        }
        if rho > 0.0 && !g.valid {
            return u32::MAX;
        }
        let t_cruise = (link.d * (rho * g.slowness + (1.0 - rho) * c.slowness)) as i32;
        if link.second().altitude > self.cruise_altitude {
            let h_penalty = std::cmp::max(
                0,
                link.second().altitude.wrapping_sub(std::cmp::max(self.cruise_altitude, link.first().altitude)),
            );
            return t_cruise.wrapping_add(((h_penalty as f64) * self.inv_mc) as i32) as u32;
        }
        t_cruise as u32
    }

    pub fn calc_v_height(&self, link: &RouteLink) -> f64 {
        self.polar_glide.get_point(link.polar_index as usize).gradient * link.d
    }

    pub fn check_clearance(&self, e: &RouteLink, map: &dyn RouteTerrain, proj: &FlatProjection) -> Option<RoutePoint> {
        if !self.config.is_terrain_enabled() {
            return None;
        }
        let start = proj.unproject_integer(e.first().point);
        let dest = proj.unproject_integer(e.second().point);
        let inter = map.first_intersection(
            &start, e.first().altitude, &dest, e.second().altitude,
            self.calc_v_height(e) as i32, self.climb_ceiling, self.get_safety_height(),
        );
        if !inter.is_valid() {
            return None;
        }
        Some(RoutePoint::from_point(proj.project_integer(&inter.location), inter.height))
    }

    pub fn generate_intermediate(&self, dest: &RoutePoint, origin: &RoutePoint, proj: &FlatProjection) -> RouteLink {
        let mut link = RouteLink::new(*dest, *origin, proj);
        // C++ (RoutePolars.cpp:116): `const int vh = CalcVHeight(link) + _dest.altitude;` - double + int, Abschneiden NACH der Summe
        let vh = (self.calc_v_height(&link) + dest.altitude as f64) as i32;
        if self.can_climb() {
            link.base.second.altitude = std::cmp::max(dest.altitude, std::cmp::min(vh, self.cruise_altitude));
        } else {
            link.base.second.altitude = vh;
        }
        link
    }

    pub fn neighbour_link(&self, start: &RoutePoint, end: &RoutePoint, proj: &FlatProjection, sign: i32) -> RouteLink {
        let d = end.point - start.point;
        const SINA: [i32; 14] = [256, 128, 85, 64, 51, 43, 37, 32, 28, 26, 23, 21, 20, 18];
        const COSA: [i32; 14] = [256, 222, 241, 248, 251, 252, 253, 254, 254, 255, 255, 255, 255, 255];
        let index = std::cmp::min(8, std::cmp::max(d.x.wrapping_abs(), d.y.wrapping_abs()).wrapping_sub(1));
        // index kann bei d == 0 negativ werden (-1): wie C++ (Indexzugriff vor Feldanfang) nicht nachbildbar
        let index = index as usize;
        let (s, c) = (SINA[index], COSA[index]);
        let dr = FlatGeoPoint::new(
            d.x.wrapping_mul(c).wrapping_sub(d.y.wrapping_mul(s).wrapping_mul(sign)) >> 8,
            d.x.wrapping_mul(s).wrapping_mul(sign).wrapping_add(d.y.wrapping_mul(c)) >> 8,
        );
        let mut pd = RoutePoint::from_point(start.point + dr, start.altitude);
        pd.round_location();
        self.generate_intermediate(start, &pd, proj)
    }

    pub fn can_climb(&self) -> bool {
        self.config.allow_climb && self.inv_mc > 0.0
    }

    pub fn is_achievable(&self, link: &RouteLink, check_ceiling: bool) -> bool {
        if self.can_climb() {
            return true;
        }
        if check_ceiling && self.config.use_ceiling && link.second().altitude > self.climb_ceiling {
            return false;
        }
        link.second().altitude <= self.cruise_altitude
            && (link.second().altitude.wrapping_sub(link.first().altitude) as f64) >= self.calc_v_height(link)
    }

    pub fn set_config(&mut self, config: &RoutePlannerConfig, cruise_alt: i32, ceiling_alt: i32) {
        self.config = config.clone();
        self.cruise_altitude = cruise_alt;
        if self.config.use_ceiling {
            self.climb_ceiling = std::cmp::max(ceiling_alt, self.cruise_altitude);
        } else {
            self.climb_ceiling = i32::MAX;
        }
    }

    pub fn is_airspace_enabled(&self) -> bool {
        self.config.is_airspace_enabled()
    }

    pub fn is_terrain_enabled(&self) -> bool {
        self.config.is_terrain_enabled()
    }

    pub fn is_turning_reach_enabled(&self) -> bool {
        self.config.is_turning_reach_enabled()
    }

    pub fn intersection(
        &self, origin: &AGeoPoint, destination: &AGeoPoint, map: Option<&dyn RouteTerrain>, proj: &FlatProjection,
    ) -> GeoPoint {
        let map = match map {
            Some(m) if m.is_defined() => m,
            _ => return GeoPoint::invalid(),
        };
        let e = RouteLink::new(
            RoutePoint::from_point(proj.project_integer(&destination.point), destination.altitude as i32),
            RoutePoint::from_point(proj.project_integer(&origin.point), origin.altitude as i32),
            proj,
        );
        if e.d <= 0.0 {
            return GeoPoint::invalid();
        }
        map.ground_intersection(
            &origin.point,
            (origin.altitude - self.get_safety_height() as f64) as i32, // Original: double - int = double, danach Umwandlung nach int (RoutePolars.cpp:210)
            self.calc_v_height(&e) as i32,
            &destination.point,
            self.height_min_working,
        )
    }

    pub fn calc_glide_arrival(&self, origin: &AFlatGeoPoint, dest: FlatGeoPoint, proj: &FlatProjection) -> i32 {
        let e = RouteLink::new(RoutePoint::from_point(dest, 0), *origin, proj);
        ((origin.altitude as f64) - self.calc_v_height(&e)) as i32
    }

    pub fn get_safety_height(&self) -> i32 {
        self.config.safety_height_terrain as i32
    }

    pub fn get_floor(&self) -> i32 {
        self.height_min_working
    }

    pub fn reach_intercept(
        &self, index: i32, flat_origin: &AFlatGeoPoint, origin: &GeoPoint, map: Option<&dyn RouteTerrain>,
        proj: &FlatProjection,
    ) -> FlatGeoPoint {
        let valid = matches!(map, Some(m) if m.is_defined());
        let altitude = flat_origin.altitude.wrapping_sub(self.get_safety_height());
        let flat_dest = self.msl_intercept(index, flat_origin.point, altitude as f64, proj);
        if !valid {
            return flat_dest;
        }
        let map = map.unwrap();
        let dest = proj.unproject_integer(flat_dest);
        let p = map.ground_intersection(origin, altitude, altitude, &dest, self.height_min_working);
        if !p.is_valid() {
            return flat_dest;
        }
        let mut fp = proj.project_integer(&p);
        let delta1 = flat_dest - flat_origin.point;
        let delta2 = fp - flat_origin.point;
        if delta1.x.wrapping_mul(delta2.x) < 0 {
            fp.x = flat_origin.point.x;
        }
        if delta1.y.wrapping_mul(delta2.y) < 0 {
            fp.y = flat_origin.point.y;
        }
        fp
    }
}

#[cfg(test)]
mod tests_w20 {
    use super::*;
    use engine_glide::GlideSettings;
    use engine_task::route_config::RoutePlannerConfig;
    use geo_core::SpeedVector;
    use math_core::Angle;

    /// Sicherheitshoehe saettigt auf i32::MAX: `hmin - safety` laeuft wie in C++ (arm64) modulo 2^32 um, statt
    /// mit overflow-checks zu paniken (Differenzlauf w20, drv_route). hmin = -10: -10 - MAX = MIN-9 -> wrappt auf MAX-8.
    #[test]
    fn riesige_sicherheitshoehe_in_initialise_laeuft_um() {
        let cfg = RoutePlannerConfig { safety_height_terrain: 3.0e9, ..Default::default() };
        let mut rp = RoutePolars::new();
        rp.set_config(&cfg, 3000, 3000);
        let gs = GlideSettings::new();
        let polar = GlidePolar::new(0.0, 1.0, 0.0);
        let wind = SpeedVector { bearing: Angle::native(0.0), norm: 0.0 };
        rp.initialise(&gs, &polar, &wind, -10);
        assert_eq!(rp.get_floor(), i32::MAX - 8);
    }
}
