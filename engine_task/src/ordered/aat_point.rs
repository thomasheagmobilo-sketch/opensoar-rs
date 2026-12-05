// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `AATPoint` (Engine/Task/Ordered/Points/AATPoint.cpp/.hpp). Der AAT-Zustand
//! (Zielort, Sperre) liegt in `OrderedTaskPoint::aat`; dieses Modul enthält die
//! typspezifischen Methoden und `RangeAndRadial`.

use std::rc::Rc;

use engine_glide::AircraftState;
use geo_core::flat::{FlatLine, FlatPoint, FlatProjection};
use geo_core::GeoPoint;
use math_core::Angle;

use super::ordered_task_point::{ActiveState, OrderedTaskPoint};
use crate::points::TaskPointType;
use crate::task_behaviour::TaskBehaviour;
use crate::waypoint::WaypointPtr;
use crate::observation_zones::ObservationZonePoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeAndRadial {
    /// Vorzeichenbehafteter Bereich [-1,1] von der nahen Randstelle durch die Mitte zur fernen Seite.
    pub range: f64,
    /// Peilung des Ziels.
    pub radial: Angle,
}

impl RangeAndRadial {
}

impl OrderedTaskPoint {
    /// `AATPoint::AATPoint`: Zwischenpunkt Typ AAT, gewertet, Ziel = Waypoint-Ort, entsperrt.
    pub fn new_aat(
        oz: Box<dyn ObservationZonePoint>,
        waypoint: WaypointPtr,
        behaviour: &TaskBehaviour,
    ) -> Rc<Self> {
        Self::new(TaskPointType::AAT, oz, waypoint, behaviour, true)
    }

    /// `ASTPoint::ASTPoint`: Zwischenpunkt Typ AST, Austritt nicht gewertet.
    pub fn new_ast(
        oz: Box<dyn ObservationZonePoint>,
        waypoint: WaypointPtr,
        behaviour: &TaskBehaviour,
        boundary_scored: bool,
    ) -> Rc<Self> {
        Self::new(TaskPointType::AST, oz, waypoint, behaviour, boundary_scored)
    }

    /// `TaskPoint::HasTarget` (Typ AAT).
    pub fn has_target(&self) -> bool {
        self.task_point_type == TaskPointType::AAT
    }

    pub fn lock_target(&self, do_lock: bool) {
        if let Some(aat) = &self.aat {
            aat.target_locked.set(do_lock);
        }
    }

    pub fn is_target_locked(&self) -> bool {
        self.aat.as_ref().is_some_and(|a| a.target_locked.get())
    }

    pub fn get_target(&self) -> GeoPoint {
        self.aat.as_ref().expect("kein AAT-Punkt").target_location.get()
    }

    pub fn get_target_location(&self) -> GeoPoint {
        self.get_target()
    }

    /// `AATPoint::SetTarget(loc, override_lock)`.
    pub fn set_target(&self, loc: GeoPoint, override_lock: bool) {
        let aat = self.aat.as_ref().expect("kein AAT-Punkt");
        if override_lock || !aat.target_locked.get() {
            aat.target_location.set(loc);
        }
    }

    /// `AATPoint::SetTarget(RangeAndRadial, projection)`.
    pub fn set_target_range_radial(&self, rar: RangeAndRadial, proj: &FlatProjection) {
        let previous = self.get_previous().expect("kein Vorgänger");
        let fprev = proj.project_float(&previous.get_location_remaining());
        let floc = proj.project_float(&self.get_location());
        let flb = FlatLine::new(fprev, floc);
        let fradius = FlatLine::new(
            floc,
            proj.project_float(&if rar.range < 0.0 {
                self.get_location_min()
            } else {
                self.get_location_max()
            }),
        );
        let radius = fradius.distance() * rar.range.abs();

        let angle = rar.radial - flb.get_angle();
        let (angle_sin, angle_cos) = angle.sin_cos();
        let ftarget1 = FlatPoint::new(radius * angle_cos, radius * -angle_sin);

        let ftarget2 = FlatPoint::new(floc.x + ftarget1.x, floc.y + ftarget1.y);
        let target_g = proj.unproject_float(ftarget2);

        self.set_target(target_g, true);
    }

    /// `AATPoint::GetTargetRangeRadial`.
    #[allow(clippy::manual_clamp)] // bitgleich zu C++: NaN/-0.0 wie std::min/max
    pub fn get_target_range_radial(&self, oldrange: f64) -> RangeAndRadial {
        let previous = self.get_previous().expect("kein Vorgänger");
        let fprev = previous.get_location_remaining();
        let floc = self.get_location();
        let target = self.get_target_location();
        let radialraw = (floc.bearing(&target) - fprev.bearing(&floc)).as_bearing();
        let mut radial = radialraw.as_delta();

        let mut d = floc.distance(&target);
        if radial < -Angle::quarter_circle() || radial > Angle::quarter_circle() {
            d = -d;
        }

        let radius = if d < 0.0 {
            floc.distance(&self.get_location_min())
        } else {
            floc.distance(&self.get_location_max())
        };
        // std::clamp(d / radius, -1., 1.)
        let q = d / radius;
        let range = if q < -1.0 {
            -1.0
        } else if 1.0 < q {
            1.0
        } else {
            q
        };

        if oldrange == 0.0 && range == 0.0 {
            radial = Angle::zero();
        }

        RangeAndRadial { range, radial }
    }

    /// `IntermediateTaskPoint::valid`.
    pub fn valid(&self) -> bool {
        self.get_previous().is_some() && self.get_next().is_some()
    }

    /// `AATPoint::IsCloseToTarget`.
    pub fn is_close_to_target(&self, state: &AircraftState, threshold: f64) -> bool {
        if !self.valid() {
            return false;
        }
        self.double_leg_distance(&state.location)
            - self.double_leg_distance(&self.get_target_location())
            > -threshold
    }

    /// `AATPoint::SetRange`.
    pub fn set_range(&self, p: f64, force_if_current: bool) -> bool {
        let aat = self.aat.as_ref().expect("kein AAT-Punkt");
        if aat.target_locked.get() {
            return false;
        }
        match self.get_active_state() {
            ActiveState::BEFORE_ACTIVE => false,
            ActiveState::CURRENT_ACTIVE => {
                if !self.has_entered() || force_if_current {
                    aat.target_location.set(self.interpolate_location_min_max(p));
                    true
                } else {
                    false
                }
            }
            ActiveState::AFTER_ACTIVE => {
                aat.target_location.set(self.interpolate_location_min_max(p));
                true
            }
        }
    }

    /// `AATPoint::CheckTarget`.
    pub(crate) fn check_target(&self, state: &AircraftState, known_outside: bool) -> bool {
        if self.is_current() && self.is_target_locked() {
            return false;
        }
        if !known_outside && self.is_in_sector(state) {
            self.check_target_inside(state)
        } else {
            // CheckTargetOutside: false
            false
        }
    }

    /// `AATPoint::CheckTargetInside`.
    fn check_target_inside(&self, state: &AircraftState) -> bool {
        if !self.is_close_to_target(state, 0.0) {
            return false;
        }
        if self.double_leg_distance(&state.location)
            > self.double_leg_distance(&self.get_location_max())
        {
            return false;
        }
        self.aat
            .as_ref()
            .expect("kein AAT-Punkt")
            .target_location
            .set(state.location);
        true
    }
}
