// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! ProxyBlackboardListener.hpp/.cpp: leitet alle Aufrufe an einen anderen Listener weiter.
use crate::blackboard_listener::{BlackboardListener, ListenerRef};
use crate::ui_settings::UiSettings;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};

pub struct ProxyBlackboardListener {
    pub next: ListenerRef,
}

impl ProxyBlackboardListener {
    pub fn new(next: ListenerRef) -> Self {
        Self { next }
    }
}

impl BlackboardListener for ProxyBlackboardListener {
    fn on_gps_update(&mut self, basic: &MoreData) {
        self.next.borrow_mut().on_gps_update(basic);
    }
    fn on_calculated_update(&mut self, basic: &MoreData, calculated: &DerivedInfo) {
        self.next.borrow_mut().on_calculated_update(basic, calculated);
    }
    fn on_computer_settings_update(&mut self, settings: &ComputerSettings) {
        self.next.borrow_mut().on_computer_settings_update(settings);
    }
    fn on_ui_settings_update(&mut self, settings: &UiSettings) {
        self.next.borrow_mut().on_ui_settings_update(settings);
    }
}
