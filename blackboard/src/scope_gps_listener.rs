// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ScopeGPSListener.hpp/.cpp: meldet sich im Konstruktor an und im Destruktor (Drop) ab.
use crate::blackboard_listener::{BlackboardListener, ListenerRef};
use crate::interface_blackboard::InterfaceBlackboard;
use crate::ui_settings::UiSettings;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use std::cell::RefCell;
use std::rc::Rc;

struct Inner {
    function: Box<dyn FnMut(&MoreData)>,
}

impl BlackboardListener for Inner {
    fn on_gps_update(&mut self, basic: &MoreData) {
        (self.function)(basic);
    }
    fn on_calculated_update(&mut self, _basic: &MoreData, _calculated: &DerivedInfo) {}
    fn on_computer_settings_update(&mut self, _settings: &ComputerSettings) {}
    fn on_ui_settings_update(&mut self, _settings: &UiSettings) {}
}

pub struct ScopeGpsListener {
    blackboard: Rc<RefCell<InterfaceBlackboard>>,
    me: ListenerRef,
}

impl ScopeGpsListener {
    pub fn new(blackboard: Rc<RefCell<InterfaceBlackboard>>, function: Box<dyn FnMut(&MoreData)>) -> Self {
        let me: ListenerRef = Rc::new(RefCell::new(Inner { function }));
        blackboard.borrow_mut().add_listener(me.clone());
        Self { blackboard, me }
    }
}

impl Drop for ScopeGpsListener {
    fn drop(&mut self) {
        self.blackboard.borrow_mut().remove_listener(&self.me);
    }
}
