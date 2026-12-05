// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Airspace/AirspaceWarning.{hpp,cpp}

use crate::abstract_airspace::AbstractAirspace;
use crate::airspace::AirspacePtr;
use crate::intercept_solution::AirspaceInterceptSolution;

/// `std::chrono::duration<unsigned>`: Sekunden als vorzeichenloser 32-Bit-Wert.
pub type Duration = u32;

/// `AirspaceWarning::null_acktime = Duration::max()`
pub const NULL_ACKTIME: Duration = u32::MAX;

/// enum State : uint8_t (Reihenfolge wie im Original, Vergleiche über die Zahl).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum WarningState {
    /// No warning active
    Clear = 0,
    /// Warning that task intersects airspace
    Task = 1,
    /// Warning that filtered state intersects airspace
    Filter = 2,
    /// Warning that short-term glide intersects airspace
    Glide = 3,
    /// Warning that aircraft is currently inside airspace
    Inside = 4,
}

#[derive(Clone)]
pub struct AirspaceWarning {
    airspace: AirspacePtr,
    state: WarningState,
    state_last: WarningState,
    solution: AirspaceInterceptSolution,
    acktime_warning: Duration,
    acktime_inside: Duration,
    debounce_time: Duration,
    ack_day: bool,
    expired: bool,
    expired_last: bool,
}

impl AirspaceWarning {
    pub fn new(airspace: AirspacePtr) -> Self {
        Self {
            airspace,
            state: WarningState::Clear,
            state_last: WarningState::Clear,
            solution: AirspaceInterceptSolution::invalid(),
            acktime_warning: 0,
            acktime_inside: 0,
            debounce_time: 60,
            ack_day: false,
            expired: true,
            expired_last: true,
        }
    }

    pub fn save_state(&mut self) {
        self.state_last = self.state;
        self.state = WarningState::Clear;
        self.expired_last = self.expired;
    }

    pub fn update_solution(&mut self, state: WarningState, solution: &AirspaceInterceptSolution) {
        if self.is_state_accepted(state) {
            self.state = state;
            self.solution = *solution;
        }
    }

    pub fn is_state_accepted(&self, state: WarningState) -> bool {
        state >= self.state
    }

    pub fn changed_state(&self) -> bool {
        if self.expired & !self.expired_last {
            return true;
        }
        if self.state_last == WarningState::Clear && self.state > WarningState::Clear {
            return self.is_ack_expired();
        }
        if self.state_last < WarningState::Inside && self.state == WarningState::Inside {
            return self.is_ack_expired();
        }
        false
    }

    pub fn get_airspace(&self) -> std::cell::Ref<'_, AbstractAirspace> {
        self.airspace.borrow()
    }

    pub fn get_airspace_ptr(&self) -> AirspacePtr {
        self.airspace.clone()
    }

    pub fn get_warning_state(&self) -> WarningState {
        self.state
    }

    pub fn is_warning(&self) -> bool {
        self.state > WarningState::Clear
    }

    pub fn is_inside(&self) -> bool {
        self.state == WarningState::Inside
    }

    pub fn is_active(&self) -> bool {
        self.expired
    }

    pub fn warning_live(&mut self, ack_time: Duration, dt: Duration) -> bool {
        // propagate settings from manager
        if self.acktime_warning == NULL_ACKTIME {
            self.acktime_warning = ack_time;
        }
        if self.acktime_inside == NULL_ACKTIME {
            self.acktime_inside = ack_time;
        }

        if self.state != WarningState::Clear
            && self.state < self.state_last
            && self.state_last == WarningState::Inside
        {
            // if inside was acknowledged, consider warning to be acknowledged
            self.acktime_warning = std::cmp::max(self.acktime_warning, self.acktime_inside);
        }

        if self.acktime_warning > dt {
            self.acktime_warning -= dt;
        } else {
            self.acktime_warning = 0;
        }

        if self.acktime_inside > dt {
            self.acktime_inside -= dt;
        } else {
            self.acktime_inside = 0;
        }

        if self.debounce_time > dt {
            self.debounce_time -= dt;
        } else {
            self.debounce_time = 0;
        }

        self.expired = self.is_ack_expired();

        if self.state == WarningState::Clear {
            return !self.expired;
        }
        true
    }

    pub fn get_solution(&self) -> &AirspaceInterceptSolution {
        &self.solution
    }

    pub fn is_ack_expired(&self) -> bool {
        if self.ack_day {
            // these ones persist
            return false;
        }
        match self.state {
            WarningState::Clear => true,
            WarningState::Task | WarningState::Filter | WarningState::Glide => self.acktime_warning == 0,
            WarningState::Inside => self.acktime_inside == 0,
        }
    }

    pub fn get_ack_day(&self) -> bool {
        self.ack_day
    }

    pub fn acknowledge(&mut self) {
        if self.state == WarningState::Inside {
            self.acktime_inside = NULL_ACKTIME;
        } else if self.state != WarningState::Clear {
            self.acktime_warning = NULL_ACKTIME;
        }
    }

    pub fn acknowledge_warning(&mut self, set: bool) {
        self.acktime_warning = if set { NULL_ACKTIME } else { 0 };
    }

    pub fn acknowledge_inside(&mut self, set: bool) {
        self.acktime_inside = if set { NULL_ACKTIME } else { 0 };
    }

    pub fn acknowledge_day(&mut self, set: bool) {
        self.ack_day = set;
    }

    // Zusätze für Tests/Treiber (private Felder des Originals)
    pub fn acktime_warning(&self) -> Duration {
        self.acktime_warning
    }
    pub fn acktime_inside(&self) -> Duration {
        self.acktime_inside
    }
    pub fn debounce_time(&self) -> Duration {
        self.debounce_time
    }
    pub fn expired_last(&self) -> bool {
        self.expired_last
    }
    pub fn get_state_last(&self) -> WarningState {
        self.state_last
    }

    /// `operator<`: abgelaufene Quittierung zuerst, dann höherer Zustand, dann kleinere Zeit.
    pub fn less(&self, other: &AirspaceWarning) -> bool {
        if self.is_ack_expired() != other.is_ack_expired() {
            // least expired top
            return self.is_ack_expired() & !other.is_ack_expired();
        }
        if self.get_warning_state() != other.get_warning_state() {
            // most severe top
            return self.get_warning_state() > other.get_warning_state();
        }
        // state and ack equal, compare time to intersect
        self.get_solution().elapsed_time < other.get_solution().elapsed_time
    }
}
