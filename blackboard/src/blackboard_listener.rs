// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! BlackboardListener.hpp/.cpp
use crate::ui_settings::UiSettings;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};

/// This class can be registered to receive GPS updates and other changes.
pub trait BlackboardListener {
    /// New GPS data has been received, but calculations results have not been updated yet.
    fn on_gps_update(&mut self, basic: &MoreData);
    /// New GPS data has been received and calculations results have been updated.
    fn on_calculated_update(&mut self, basic: &MoreData, calculated: &DerivedInfo);
    /// The user has modified the computer settings.
    fn on_computer_settings_update(&mut self, settings: &ComputerSettings);
    /// The user has modified the UI settings.
    fn on_ui_settings_update(&mut self, settings: &UiSettings);
}

/// A dummy class that implements all abstract methods as no-ops (NullBlackboardListener).
#[derive(Default)]
pub struct NullBlackboardListener;

impl BlackboardListener for NullBlackboardListener {
    fn on_gps_update(&mut self, _basic: &MoreData) {}
    fn on_calculated_update(&mut self, _basic: &MoreData, _calculated: &DerivedInfo) {}
    fn on_computer_settings_update(&mut self, _settings: &ComputerSettings) {}
    fn on_ui_settings_update(&mut self, _settings: &UiSettings) {}
}

pub type ListenerRef = std::rc::Rc<std::cell::RefCell<dyn BlackboardListener>>;
