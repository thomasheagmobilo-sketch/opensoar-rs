// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::rc::Rc;

use geo_core::GeoPoint;
use engine_glide::{AircraftState, GlidePolar, GlideResult, GlideSettings, GlideState, MacCready};

use super::task_mac_cready::{TaskMacCready, TaskMacCreadyKind};
use crate::ordered::OrderedTaskPoint;
use crate::points::TaskPointType;

/// `TaskMacCreadyRemaining` einschließlich der AAT-Zielmethoden.
pub struct TaskMacCreadyRemaining {
    pub base: TaskMacCready,
    include_travel_to_start: bool,
    saved_targets: Vec<Option<GeoPoint>>,
}

impl TaskMacCreadyRemaining {
    /// Dreiargument-Fassung wie C++ (Iteratorpaar plus aktiver Index): beginnt bei `active`.
    pub fn new(
        points: &[Rc<OrderedTaskPoint>],
        active_task_point: usize,
        settings: &GlideSettings,
        gp: &GlidePolar,
        include_travel_to_start: bool,
    ) -> Self {
        let start = active_task_point.min(points.len());
        Self {
            base: TaskMacCready::new(&points[start..], 0, settings, gp),
            include_travel_to_start,
            saved_targets: Vec::new(),
        }
    }

    /// Einzelpunkt-Fassung `TaskMacCreadyRemaining(TaskPoint &tp, ...)`.
    pub fn new_single(tp: &Rc<OrderedTaskPoint>, settings: &GlideSettings, gp: &GlidePolar) -> Self {
        Self {
            base: TaskMacCready::new(std::slice::from_ref(tp), 0, settings, gp),
            include_travel_to_start: true,
            saved_targets: Vec::new(),
        }
    }

    /// `TaskMacCreadyRemaining::has_targets`.
    pub fn has_targets(&self) -> bool {
        self.base
            .points
            .iter()
            .any(|point| point.has_target() && !point.is_target_locked())
    }

    /// `TaskMacCreadyRemaining::set_range`.
    pub fn set_range(&self, tp: f64, force_current: bool) {
        // erst Ziele ohne Rücksicht auf "innen" ändern (außer erzwungen)
        let mut modified = force_current;
        for point in self.base.points.iter() {
            if point.has_target() {
                // `|=` wertet die rechte Seite immer aus
                modified |= point.set_range(tp, false);
            }
        }
        if !force_current && !modified {
            // verbleibende Ziele nicht änderbar: Bewegung auch innen erzwingen
            for point in self.base.points.iter() {
                if point.has_target() && point.set_range(tp, true) {
                    return;
                }
            }
        }
    }

    /// `TaskMacCreadyRemaining::target_save`.
    pub fn target_save(&mut self) {
        self.saved_targets.resize(self.base.points.len(), None);
        for (saved, point) in self.saved_targets.iter_mut().zip(self.base.points.iter()) {
            *saved = if point.has_target() {
                Some(point.get_target())
            } else {
                None
            };
        }
    }

    /// `TaskMacCreadyRemaining::target_restore`.
    pub fn target_restore(&self) {
        for (saved, point) in self.saved_targets.iter().zip(self.base.points.iter()) {
            if let Some(target) = saved {
                point.set_target(*target, true);
            }
        }
    }

    pub fn glide_solution(&mut self, aircraft: &AircraftState) -> GlideResult {
        // Der Hilfszustand (include_travel_to_start) liegt in self, die Basis wird getrennt geliehen.
        let kind = RemainingKind {
            include_travel_to_start: self.include_travel_to_start,
        };
        self.base.glide_solution(&kind, aircraft)
    }

    pub fn glide_sink(&self, aircraft: &AircraftState, s: f64) -> GlideResult {
        self.base.glide_sink(aircraft, s)
    }

    pub fn set_mc(&mut self, mc: f64) {
        self.base.set_mc(mc);
    }

    pub fn get_active_solution(&self) -> &GlideResult {
        self.base.get_active_solution()
    }
}

struct RemainingKind {
    include_travel_to_start: bool,
}

impl RemainingKind {
    fn skip_start(&self, base: &TaskMacCready) -> bool {
        !self.include_travel_to_start
            && base.active_index == 0
            && base.points[0].get_type() == TaskPointType::START
            && !base.points[0].has_entered()
    }
}

impl TaskMacCreadyKind for RemainingKind {
    fn get_min_height(&self, _state: &AircraftState) -> f64 {
        0.0
    }

    fn solve_point(
        &self,
        base: &TaskMacCready,
        tp: &OrderedTaskPoint,
        aircraft: &AircraftState,
        min_h: f64,
    ) -> GlideResult {
        let mut gs = GlideState::remaining(tp, aircraft, min_h);
        // C++ prüft hier den Typ des übergebenen Punkts, nicht points[0].
        if !self.include_travel_to_start
            && base.active_index == 0
            && tp.get_type() == TaskPointType::START
            && !tp.has_entered()
        {
            gs.vector.distance = 0.0;
        }
        MacCready::solve_static(&base.settings, &base.glide_polar, &gs)
    }

    fn get_aircraft_start(&self, base: &TaskMacCready, aircraft: &AircraftState) -> AircraftState {
        if self.skip_start(base) {
            let tp = &base.points[0];
            let mut a2 = *aircraft;
            a2.location = tp.get_location();
            a2.altitude = tp.elevation();
            a2
        } else {
            *aircraft
        }
    }
}
