// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ScopeCalculatedListener.hpp/.cpp: meldet sich im Konstruktor an und im Destruktor (Drop) ab.
use crate::blackboard_listener::{BlackboardListener, ListenerRef};
use crate::interface_blackboard::InterfaceBlackboard;
use crate::ui_settings::UiSettings;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use std::cell::RefCell;
use std::rc::Rc;

/// Rückruf mit Messdaten und berechneten Daten
pub type CalculatedFn = Box<dyn FnMut(&MoreData, &DerivedInfo)>;

struct Inner {
    function: CalculatedFn,
}

impl BlackboardListener for Inner {
    fn on_gps_update(&mut self, _basic: &MoreData) {}
    fn on_calculated_update(&mut self, basic: &MoreData, calculated: &DerivedInfo) {
        (self.function)(basic, calculated);
    }
    fn on_computer_settings_update(&mut self, _settings: &ComputerSettings) {}
    fn on_ui_settings_update(&mut self, _settings: &UiSettings) {}
}

pub struct ScopeCalculatedListener {
    blackboard: Rc<RefCell<InterfaceBlackboard>>,
    me: ListenerRef,
}

impl ScopeCalculatedListener {
    pub fn new(
        blackboard: Rc<RefCell<InterfaceBlackboard>>,
        function: CalculatedFn,
    ) -> Self {
        let me: ListenerRef = Rc::new(RefCell::new(Inner { function }));
        blackboard.borrow_mut().add_listener(me.clone());
        Self { blackboard, me }
    }
}

impl Drop for ScopeCalculatedListener {
    fn drop(&mut self) {
        self.blackboard.borrow_mut().remove_listener(&self.me);
    }
}
