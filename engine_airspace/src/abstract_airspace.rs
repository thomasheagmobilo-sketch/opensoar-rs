// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AbstractAirspace.{hpp,cpp}, AirspaceCircle.{hpp,cpp}, AirspacePolygon.{hpp,cpp},
// AirspaceIntersectionVector.hpp. Die virtuellen Methoden (Circle/Polygon) sind als match über `Shape` umgesetzt.

use basis_core::AtmosphericPressure;
use engine_glide::{AircraftState, AltitudeState};
use geo_core::flat::{FlatBoundingBox, FlatLine, FlatProjection, FlatRay};
use geo_core::{GeoBounds, GeoPoint, GeoVector, SearchPoint, SearchPointVector};
use math_core::Angle;

use crate::activity::AirspaceActivity;
use crate::aircraft_performance::AirspaceAircraftPerformance;
use crate::altitude::AirspaceAltitude;
use crate::class::AirspaceClass;
use crate::intercept_solution::AirspaceInterceptSolution;
use crate::intersect_sort::AirspaceIntersectSort;
use crate::radio_frequency::RadioFrequency;
use crate::tristate::TriState;

/// AirspaceIntersectionVector: std::vector<std::pair<GeoPoint, GeoPoint>>
pub type AirspaceIntersectionVector = Vec<(GeoPoint, GeoPoint)>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Circle { center: GeoPoint, radius: f64 },
    Polygon,
}

pub struct AbstractAirspace {
    shape: Shape,
    asclass: AirspaceClass,
    pub is_convex: TriState,
    pub active: bool,
    pub altitude_base: AirspaceAltitude,
    pub altitude_top: AirspaceAltitude,
    pub name: String,
    pub astype: AirspaceClass,
    pub radio_frequency: RadioFrequency,
    pub m_border: SearchPointVector,
    pub m_clearance: SearchPointVector,
    pub days_of_operation: AirspaceActivity,
}

/// strncasecmp(a, b, n) == 0 für Bytefolgen (C-Locale; `b` ist der Präfix, `n` höchstens strlen(b), also ohne NUL
/// innerhalb von `b[..n]`; endet `a` (NUL) vorher, ist der Unterschied zu b[i] != 0 sofort gefunden).
fn strncasecmp_eq(a: &[u8], b: &[u8], n: usize) -> bool {
    for i in 0..n {
        let ca = a.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        let cb = b.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        if ca != cb {
            return false;
        }
    }
    true
}

impl AbstractAirspace {
    fn base(shape: Shape) -> Self {
        Self {
            shape,
            asclass: AirspaceClass::OTHER,
            is_convex: TriState::Unknown,
            active: true,
            altitude_base: AirspaceAltitude::default(),
            altitude_top: AirspaceAltitude::default(),
            name: String::new(),
            astype: AirspaceClass::OTHER,
            radio_frequency: RadioFrequency::null(),
            m_border: SearchPointVector::new(),
            m_clearance: SearchPointVector::new(),
            days_of_operation: AirspaceActivity::new(),
        }
    }

    /// AirspaceCircle::AirspaceCircle
    pub fn new_circle(loc: GeoPoint, radius: f64) -> Self {
        let mut a = Self::base(Shape::Circle { center: loc, radius });
        a.is_convex = TriState::True;
        const NUM_SEGMENTS: u32 = 12;
        let mut angle = Angle::zero();
        let delta = Angle::full_circle() / NUM_SEGMENTS as f64;
        for _ in 0..=NUM_SEGMENTS {
            let p = GeoVector::new(radius * 1.1, angle).end_point(&loc);
            a.m_border.points.push(SearchPoint::new(p));
            angle += delta;
        }
        a
    }

    /// AirspacePolygon::AirspacePolygon (assert(pts.size() >= 3))
    pub fn new_polygon(pts: &[GeoPoint]) -> Self {
        assert!(pts.len() >= 3);
        let mut a = Self::base(Shape::Polygon);
        for pt in pts {
            a.m_border.points.push(SearchPoint::new(*pt));
        }
        let p_start = pts[0];
        let p_end = pts[pts.len() - 1];
        if p_start != p_end {
            a.m_border.points.push(SearchPoint::new(p_start));
        }
        a.is_convex = TriState::Unknown;
        a
    }

    /// AirspacePolygon::MakeConvex
    pub fn make_convex(&mut self) {
        self.m_border.prune_interior();
        self.is_convex = TriState::True;
    }

    pub fn get_shape(&self) -> Shape {
        self.shape
    }

    pub fn get_bounding_box(&mut self, projection: &FlatProjection) -> FlatBoundingBox {
        self.project(projection);
        self.m_border.calculate_boundingbox()
    }

    pub fn get_geo_bounds(&self) -> GeoBounds {
        self.m_border.calculate_geo_bounds()
    }

    pub fn get_reference_location(&self) -> GeoPoint {
        match self.shape {
            Shape::Circle { center, .. } => center,
            Shape::Polygon => {
                assert!(self.m_border.len() >= 3);
                self.m_border[0].location
            }
        }
    }

    pub fn get_center(&self) -> GeoPoint {
        match self.shape {
            Shape::Circle { center, .. } => center,
            Shape::Polygon => {
                assert!(self.m_border.len() >= 3);
                let (mut lat, mut lon) = (0.0f64, 0.0f64);
                for pt in self.m_border.points.iter() {
                    lat += pt.location.latitude.native_value();
                    lon += pt.location.longitude.native_value();
                }
                lon /= self.m_border.len() as f64;
                lat /= self.m_border.len() as f64;
                GeoPoint::new(Angle::native(lon), Angle::native(lat))
            }
        }
    }

    pub fn inside_geo(&self, loc: &GeoPoint) -> bool {
        match self.shape {
            Shape::Circle { center, radius } => loc.distance_s(&center) <= radius,
            Shape::Polygon => self.m_border.is_inside_geo(loc),
        }
    }

    pub fn inside_altitude(&self, state: &AltitudeState) -> bool {
        self.altitude_base.is_below(state, 0.0) && self.altitude_top.is_above(state, 0.0)
    }

    pub fn inside_aircraft(&self, state: &AircraftState) -> bool {
        let a = altitude_state(state);
        self.altitude_base.is_below(&a, 0.0) && self.altitude_top.is_above(&a, 0.0) && self.inside_geo(&state.location)
    }

    pub fn intersects(&self, start: &GeoPoint, end: &GeoPoint, projection: &FlatProjection) -> AirspaceIntersectionVector {
        match self.shape {
            Shape::Circle { center, radius } => {
                let f_radius = projection.project_range_float(radius);
                let f_center = projection.project_float(&center);
                let f_start = projection.project_float(start);
                let f_end = projection.project_float(end);
                let line = FlatLine::new(f_start, f_end);
                let Some((f_p1, f_p2)) = line.intersect_circle(f_radius, f_center) else {
                    return Vec::new();
                };
                let mag = line.get_squared_distance();
                if mag <= 0.0 {
                    return Vec::new();
                }
                let inv_mag = 1.0 / mag;
                let t1 = FlatLine::new(f_start, f_p1).dot_product(line);
                let t2 = if f_p1 == f_p2 { -1.0 } else { FlatLine::new(f_start, f_p2).dot_product(line) };
                let in_range = (t1 < mag) || (t2 < mag);
                let mut sorter = AirspaceIntersectSort::new(*start, self);
                if t1 >= 0.0 && in_range {
                    sorter.add(t1 * inv_mag, projection.unproject_float(f_p1));
                }
                if t2 >= 0.0 && in_range {
                    sorter.add(t2 * inv_mag, projection.unproject_float(f_p2));
                }
                sorter.all()
            }
            Shape::Polygon => {
                let ray = FlatRay::new(projection.project_integer(start), projection.project_integer(end));
                let mut sorter = AirspaceIntersectSort::new(*start, self);
                for w in self.m_border.points.windows(2) {
                    let r_seg = FlatRay::new(w[0].flat_location, w[1].flat_location);
                    let t = ray.distinct_intersection(&r_seg);
                    if t >= 0.0 {
                        sorter.add(t, projection.unproject_integer(ray.parametric(t)));
                    }
                }
                sorter.all()
            }
        }
    }

    pub fn closest_point(&self, loc: &GeoPoint, projection: &FlatProjection) -> GeoPoint {
        match self.shape {
            Shape::Circle { center, radius } => {
                let d = loc.distance_s(&center);
                if d <= radius {
                    return *loc;
                }
                center.intermediate_point(loc, radius)
            }
            Shape::Polygon => {
                let p = projection.project_integer(loc);
                let pb = self.m_border.nearest_point(&p);
                projection.unproject_integer(pb)
            }
        }
    }

    pub fn set_ground_level(&mut self, alt: f64) {
        self.altitude_base.set_ground_level(alt);
        self.altitude_top.set_ground_level(alt);
    }

    pub fn need_ground_level(&self) -> bool {
        self.altitude_base.need_ground_level() || self.altitude_top.need_ground_level()
    }

    pub fn set_flight_level(&mut self, press: AtmosphericPressure) {
        self.altitude_base.set_flight_level(press);
        self.altitude_top.set_flight_level(press);
    }

    pub fn set_activity(&mut self, mask: AirspaceActivity) {
        self.active = self.days_of_operation.matches(mask);
    }

    pub fn set_properties(
        &mut self,
        name: String,
        class: AirspaceClass,
        type_: AirspaceClass,
        base: AirspaceAltitude,
        top: AirspaceAltitude,
    ) {
        self.name = name;
        self.asclass = class;
        self.astype = type_;
        self.altitude_base = base;
        self.altitude_top = top;
    }

    pub fn set_radio_frequency(&mut self, radio: RadioFrequency) {
        self.radio_frequency = radio;
    }

    pub fn set_days(&mut self, mask: AirspaceActivity) {
        self.days_of_operation = mask;
    }

    pub fn get_class(&self) -> AirspaceClass {
        self.asclass
    }

    pub fn get_type(&self) -> AirspaceClass {
        self.astype
    }

    pub fn get_type_or_class(&self) -> AirspaceClass {
        if self.get_type() == AirspaceClass::OTHER { self.get_class() } else { self.get_type() }
    }

    pub fn get_class_or_type(&self) -> AirspaceClass {
        if self.get_class() == AirspaceClass::UNCLASSIFIED { self.get_type() } else { self.get_class() }
    }

    pub fn is_base_terrain(&self) -> bool {
        self.altitude_base.is_terrain()
    }

    pub fn get_base(&self) -> &AirspaceAltitude {
        &self.altitude_base
    }

    pub fn get_top(&self) -> &AirspaceAltitude {
        &self.altitude_top
    }

    pub fn get_base_altitude(&self, state: &AltitudeState) -> f64 {
        self.altitude_base.get_altitude(state)
    }

    pub fn get_top_altitude(&self, state: &AltitudeState) -> f64 {
        self.altitude_top.get_altitude(state)
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn match_name_prefix(&self, prefix: &str) -> bool {
        // C++: strlen(prefix) -- Zeichenkette endet beim ersten NUL
        let prefix_length = prefix.bytes().position(|c| c == 0).unwrap_or(prefix.len());
        let name_c = self.name.bytes().position(|c| c == 0).map_or(self.name.as_bytes(), |k| &self.name.as_bytes()[..k]);
        strncasecmp_eq(name_c, prefix.as_bytes(), prefix_length)
    }

    pub fn get_radio_frequency(&self) -> RadioFrequency {
        self.radio_frequency
    }

    pub fn get_points(&self) -> &SearchPointVector {
        &self.m_border
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn clear_clearance(&mut self) {
        self.m_clearance.points.clear();
    }

    pub fn get_clearance(&mut self, projection: &FlatProjection) -> &SearchPointVector {
        const RADIUS: i32 = 5;
        if !self.m_clearance.is_empty() {
            return &self.m_clearance;
        }
        self.m_clearance = self.m_border.clone();
        if self.is_convex != TriState::False {
            self.is_convex = if self.m_clearance.prune_interior() { TriState::False } else { TriState::True };
        }
        let bb = self.m_clearance.calculate_boundingbox();
        let center = bb.get_center();
        for i in self.m_clearance.points.iter_mut() {
            let mut p = i.flat_location;
            let r = FlatRay::new(center, p);
            let mag = r.magnitude() as i32;
            let mag_new = mag + RADIUS;
            p = r.parametric(mag_new as f64 / mag as f64);
            *i = SearchPoint::new_with_flat(projection.unproject_integer(p), p);
        }
        &self.m_clearance
    }

    fn project(&mut self, projection: &FlatProjection) {
        self.m_border.project(projection);
    }

    fn intercept_vertical(
        &self,
        state: &AircraftState,
        perf: &AirspaceAircraftPerformance,
        distance: f64,
    ) -> AirspaceInterceptSolution {
        let a = altitude_state(state);
        let mut solution = AirspaceInterceptSolution::invalid();
        solution.distance = distance;
        solution.elapsed_time = perf.solution_vertical(
            solution.distance,
            state.altitude,
            self.altitude_base.get_altitude(&a),
            self.altitude_top.get_altitude(&a),
            &mut solution.altitude,
        );
        solution
    }

    fn intercept_horizontal(
        &self,
        state: &AircraftState,
        perf: &AirspaceAircraftPerformance,
        distance_start: f64,
        distance_end: f64,
        lower: bool,
    ) -> AirspaceInterceptSolution {
        if lower && self.altitude_base.is_terrain() {
            return AirspaceInterceptSolution::invalid();
        }
        let a = altitude_state(state);
        let mut solution = AirspaceInterceptSolution::invalid();
        solution.altitude = if lower { self.altitude_base.get_altitude(&a) } else { self.altitude_top.get_altitude(&a) };
        solution.elapsed_time = perf.solution_horizontal(
            distance_start,
            distance_end,
            state.altitude,
            solution.altitude,
            &mut solution.distance,
        );
        solution
    }

    /// Intercept(state, perf, loc_start, loc_end)
    pub fn intercept(
        &self,
        state: &AircraftState,
        perf: &AirspaceAircraftPerformance,
        loc_start: &GeoPoint,
        loc_end: &GeoPoint,
    ) -> AirspaceInterceptSolution {
        let only_vertical = (loc_start == loc_end) && (*loc_start == state.location);
        let distance_start = if only_vertical { 0.0 } else { state.location.distance(loc_start) };
        let distance_end = if loc_start == loc_end {
            distance_start
        } else if only_vertical {
            0.0
        } else {
            state.location.distance(loc_end)
        };

        let mut solution = AirspaceInterceptSolution::invalid();
        let mut candidate;

        if !only_vertical {
            candidate = self.intercept_vertical(state, perf, distance_start);
            if candidate.is_earlier_than(&solution) {
                solution = candidate;
            }
            if distance_end != distance_start {
                candidate = self.intercept_vertical(state, perf, distance_end);
                if candidate.is_earlier_than(&solution) {
                    solution = candidate;
                }
            }
        }

        candidate = self.intercept_horizontal(state, perf, distance_start, distance_end, false);
        if candidate.is_earlier_than(&solution) {
            solution = candidate;
        }

        if !self.altitude_base.is_terrain() {
            candidate = self.intercept_horizontal(state, perf, distance_start, distance_end, true);
            if candidate.is_earlier_than(&solution) {
                solution = candidate;
            }
        }

        if solution.is_valid() {
            if solution.distance == distance_start {
                solution.location = *loc_start;
            } else if solution.distance == distance_end {
                solution.location = *loc_end;
            } else if distance_end > 0.0 {
                solution.location = state.location.interpolate(loc_end, solution.distance / distance_end);
            } else {
                solution.location = *loc_start;
            }
            assert!(solution.distance >= 0.0);
        }
        solution
    }

    /// Intercept(state, end, projection, perf)
    pub fn intercept_to(
        &self,
        state: &AircraftState,
        end: &GeoPoint,
        projection: &FlatProjection,
        perf: &AirspaceAircraftPerformance,
    ) -> AirspaceInterceptSolution {
        let mut solution = AirspaceInterceptSolution::invalid();
        for i in self.intersects(&state.location, end, projection) {
            let new_solution = self.intercept(state, perf, &i.0, &i.1);
            if new_solution.is_earlier_than(&solution) {
                solution = new_solution;
            }
        }
        solution
    }
}

/// AircraftState -> AltitudeState (in C++ erbt AircraftState von AltitudeState).
pub fn altitude_state(s: &AircraftState) -> AltitudeState {
    AltitudeState { altitude: s.altitude, working_band_fraction: s.working_band_fraction, altitude_agl: s.altitude_agl }
}
