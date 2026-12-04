// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/TraceManager.{hpp,cpp}
//! Der Master-Trace (im Original Referenz-Member) wird jeder Methode als `&Trace` übergeben.
//! Das virtuelle `Reset()` in SetPredicted bleibt beim Aufrufer (siehe `PredictedStep`).

use engine_trace_wp::trace::{Trace, TracePoint, TracePointerVector};
use engine_trace_wp::util::serial::Serial;

pub const PREDICTED_INDEX: u32 = 0xffff;

/// Ergebnis des ersten Teils von SetPredicted
pub enum PredictedStep {
    /// Frühe Rückkehr mit false (predicted wurde bereits gesetzt)
    Done,
    /// Aufrufer muss Reset() ausführen, dann `finish_predicted(n)` und true liefern
    NeedReset(TracePoint),
    /// Aufrufer ruft `finish_predicted(n)` und liefert false
    Plain(TracePoint),
}

#[derive(Clone, Debug)]
pub struct TraceManager {
    append_serial: Serial,
    modify_serial: Serial,
    pub trace: TracePointerVector,
    pub n_points: u32,
    pub predicted: TracePoint,
    pub trace_dirty: bool,
}

impl TraceManager {
    /// Im Original bleiben n_points/trace_dirty bis zum ersten Reset() uninitialisiert; die App
    /// ruft Reset sofort, hier der Zustand nach ClearTrace.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            append_serial: Serial::new(),
            modify_serial: Serial::new(),
            trace: TracePointerVector::new(),
            n_points: 0,
            predicted: TracePoint::invalid(),
            trace_dirty: true,
        }
    }

    pub fn set_predicted_begin(&mut self, master: &Trace, predicted_in: &TracePoint) -> PredictedStep {
        let mut n = *predicted_in;
        if n.is_defined() && !master.empty() {
            n.project(&master.get_projection().projection);
        }
        if self.predicted.is_defined() && self.n_points > 0 {
            if n.is_defined() && !master.empty() && n.flat_location == self.predicted.flat_location {
                self.predicted = n;
                return PredictedStep::Done;
            }
            return PredictedStep::NeedReset(n);
        }
        PredictedStep::Plain(n)
    }

    pub fn finish_predicted(&mut self, n: TracePoint) {
        self.predicted = n;
    }

    pub fn clear_trace(&mut self) {
        self.append_serial = Serial::new();
        self.modify_serial = Serial::new();
        self.trace_dirty = true;
        self.trace.0.clear();
        self.n_points = 0;
        self.predicted = TracePoint::invalid();
    }

    pub fn update_trace_full(&mut self, master: &Trace) {
        self.trace.0.reserve(master.get_max_size() as usize);
        master.get_points_pointer(&mut self.trace);
        self.n_points = self.trace.0.len() as u32;
        if self.n_points > 0 && self.predicted.is_defined() {
            self.predicted.project(&master.get_projection().projection);
        }
        self.append_serial = *master.get_append_serial();
        self.modify_serial = *master.get_modify_serial();
    }

    pub fn update_trace_tail(&mut self, master: &Trace) -> bool {
        assert!(self.modify_serial == *master.get_modify_serial());
        if !master.sync_points(&mut self.trace) {
            return false;
        }
        self.n_points = self.trace.0.len() as u32;
        if self.n_points > 0 && self.predicted.is_defined() {
            self.predicted.project(&master.get_projection().projection);
        }
        self.append_serial = *master.get_append_serial();
        true
    }

    pub fn get_point(&self, i: u32) -> &TracePoint {
        assert!(i < self.n_points);
        &self.trace.0[i as usize]
    }

    pub fn is_master_updated(&self, master: &Trace, continuous: bool) -> bool {
        if self.check_master_serial(master) {
            return true;
        }
        if continuous {
            return false;
        }
        if self.trace.0.is_empty() {
            return true;
        }
        let threshold_delta_t_trace = master.get_average_delta_time();
        let threshold_distance_trace = master.get_average_delta_distance();
        let last_master = master.back();
        let last_point = self.trace.0.last().unwrap();
        last_master.get_time() > last_point.get_time().wrapping_add(threshold_delta_t_trace)
            && last_master.flat_distance_to(last_point) > threshold_distance_trace
    }

    pub fn check_master_serial(&self, master: &Trace) -> bool {
        self.modify_serial != *master.get_modify_serial()
    }

    pub fn is_master_appended(&self, master: &Trace) -> bool {
        self.append_serial == *master.get_append_serial()
    }
}

