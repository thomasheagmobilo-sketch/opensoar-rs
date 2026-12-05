// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `TaskAdvance` (abstrakte Basis) und `SmartTaskAdvance`.
//! C++-Vererbung wird als Trait mit Basiszustand (`AdvanceBase`) nachgebildet.

use engine_glide::AircraftState;

use super::ordered_task_point::OrderedTaskPoint;
use crate::points::TaskPointType;

/// `TaskAdvance::State`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum AdvanceState {
    MANUAL = 0,
    AUTO,
    START_ARMED,
    START_DISARMED,
    TURN_ARMED,
    TURN_DISARMED,
}

/// Gemeinsame Felder der C++-Klasse `TaskAdvance`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AdvanceBase {
    pub armed: bool,
    pub request_armed: bool,
}

pub trait TaskAdvance {
    fn base(&self) -> &AdvanceBase;
    fn base_mut(&mut self) -> &mut AdvanceBase;

    fn get_state(&self) -> AdvanceState;

    fn check_ready_to_advance(
        &mut self,
        tp: &OrderedTaskPoint,
        state: &AircraftState,
        x_enter: bool,
        x_exit: bool,
    ) -> bool;

    fn update_state(&mut self);

    /// `TaskAdvance::Reset`.
    fn reset(&mut self) {
        let b = self.base_mut();
        b.armed = false;
        b.request_armed = false;
    }

    fn is_armed(&self) -> bool {
        self.base().armed
    }

    fn need_to_arm(&self) -> bool {
        self.base().request_armed
    }

    /// `TaskAdvance::SetArmed`.
    fn set_armed(&mut self, do_armed: bool) {
        let b = self.base_mut();
        b.armed = do_armed;
        b.request_armed = false;
        self.update_state();
    }

    /// `TaskAdvance::ToggleArmed`.
    fn toggle_armed(&mut self) -> bool {
        let b = self.base_mut();
        b.armed = !b.armed;
        if b.armed {
            b.request_armed = false;
        }
        self.update_state();
        self.base().armed
    }

    /// `TaskAdvance::IsAATStateReady` (virtuell).
    fn is_aat_state_ready(&self, has_entered: bool, _close_to_target: bool) -> bool {
        has_entered
    }

    /// `TaskAdvance::IsStateReady`.
    fn is_state_ready(
        &self,
        tp: &OrderedTaskPoint,
        state: &AircraftState,
        _x_enter: bool,
        x_exit: bool,
    ) -> bool {
        match tp.get_type() {
            TaskPointType::UNORDERED => unreachable!("UNORDERED in TaskAdvance"),
            TaskPointType::START => {
                if tp.start_score_exit() {
                    x_exit
                } else {
                    tp.has_entered()
                }
            }
            TaskPointType::AAT => {
                self.is_aat_state_ready(tp.has_entered(), tp.is_close_to_target(state, 0.0))
            }
            TaskPointType::AST => {
                if tp.get_score_exit() {
                    x_exit
                } else {
                    tp.has_entered()
                }
            }
            TaskPointType::FINISH => false,
        }
    }
}

/// `SmartTaskAdvance`.
#[derive(Clone, Copy, Debug)]
pub struct SmartTaskAdvance {
    base: AdvanceBase,
    state: AdvanceState,
}


impl SmartTaskAdvance {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            base: AdvanceBase::default(),
            state: AdvanceState::MANUAL,
        }
    }
}

impl TaskAdvance for SmartTaskAdvance {
    fn base(&self) -> &AdvanceBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut AdvanceBase {
        &mut self.base
    }

    fn get_state(&self) -> AdvanceState {
        self.state
    }

    /// `SmartTaskAdvance::CheckReadyToAdvance`.
    fn check_ready_to_advance(
        &mut self,
        tp: &OrderedTaskPoint,
        aircraft: &AircraftState,
        x_enter: bool,
        x_exit: bool,
    ) -> bool {
        let state_ready = self.is_state_ready(tp, aircraft, x_enter, x_exit);
        if self.base.armed {
            self.base.request_armed = false;
        }
        match tp.get_type() {
            TaskPointType::UNORDERED => unreachable!("UNORDERED in TaskAdvance"),
            TaskPointType::START => {
                if tp.start_does_require_arm() {
                    if self.base.armed {
                        self.state = AdvanceState::START_ARMED;
                    } else {
                        self.state = AdvanceState::START_DISARMED;
                        if tp.is_in_sector(aircraft) {
                            self.base.request_armed = true;
                        }
                    }
                    self.base.armed && state_ready
                } else {
                    self.state = AdvanceState::AUTO;
                    state_ready
                }
            }
            TaskPointType::AAT => {
                if self.base.armed {
                    self.state = AdvanceState::TURN_ARMED;
                } else {
                    self.state = AdvanceState::TURN_DISARMED;
                    if state_ready {
                        self.base.request_armed = true;
                    }
                }
                self.base.armed && state_ready
            }
            TaskPointType::AST => {
                self.state = AdvanceState::AUTO;
                state_ready
            }
            TaskPointType::FINISH => false,
        }
    }

    /// `SmartTaskAdvance::UpdateState`.
    fn update_state(&mut self) {
        match self.state {
            AdvanceState::START_ARMED => {
                if !self.base.armed {
                    self.state = AdvanceState::START_DISARMED;
                }
            }
            AdvanceState::START_DISARMED => {
                if self.base.armed {
                    self.state = AdvanceState::START_ARMED;
                }
            }
            AdvanceState::TURN_ARMED => {
                if !self.base.armed {
                    self.state = AdvanceState::TURN_DISARMED;
                }
            }
            AdvanceState::TURN_DISARMED
                if self.base.armed => {
                    self.state = AdvanceState::TURN_ARMED;
                }
            _ => {}
        }
    }
}
