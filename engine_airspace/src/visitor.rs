// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceVisitor.hpp, AirspaceIntersectionVisitor.{hpp,cpp}

use engine_glide::AircraftState;

use crate::abstract_airspace::{AbstractAirspace, AirspaceIntersectionVector};
use crate::aircraft_performance::AirspaceAircraftPerformance;
use crate::airspace::AirspacePtr;
use crate::intercept_solution::AirspaceInterceptSolution;

pub trait AirspaceVisitor {
    fn visit(&mut self, airspace: AirspacePtr);
}

/// protected: intersections
#[derive(Default)]
pub struct IntersectionVisitorBase {
    pub intersections: AirspaceIntersectionVector,
}

impl IntersectionVisitorBase {
    pub fn set_intersections(&mut self, p: AirspaceIntersectionVector) -> bool {
        self.intersections = p;
        !self.intersections.is_empty()
    }

    pub fn intercept(
        &self,
        as_: &AbstractAirspace,
        state: &AircraftState,
        perf: &AirspaceAircraftPerformance,
    ) -> AirspaceInterceptSolution {
        if self.intersections.is_empty() {
            return AirspaceInterceptSolution::invalid();
        }
        let mut solution = AirspaceInterceptSolution::invalid();
        for i in &self.intersections {
            let new_solution = as_.intercept(state, perf, &i.0, &i.1);
            if new_solution.is_earlier_than(&solution) {
                solution = new_solution;
            }
        }
        solution
    }
}

pub trait AirspaceIntersectionVisitor: AirspaceVisitor {
    fn base(&mut self) -> &mut IntersectionVisitorBase;

    fn set_intersections(&mut self, p: AirspaceIntersectionVector) -> bool {
        self.base().set_intersections(p)
    }
}
