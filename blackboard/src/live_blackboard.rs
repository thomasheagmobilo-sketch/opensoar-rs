// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! LiveBlackboard.hpp/.cpp (samt FullBlackboard/BaseBlackboard/SettingsBlackboard/ComputerSettingsBlackboard)
use crate::blackboard_listener::ListenerRef;
use crate::ui_settings::UiSettings;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use std::rc::Rc;

/// A blackboard that supports #BlackboardListener.
pub struct LiveBlackboard {
    pub gps_info: MoreData,
    pub calculated_info: DerivedInfo,
    pub computer_settings: ComputerSettings,
    pub ui_settings: UiSettings,
    listeners: Vec<ListenerRef>,
    calling_listeners: bool,
}

impl Default for LiveBlackboard {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveBlackboard {
    pub fn new() -> Self {
        Self {
            gps_info: MoreData::zeroed(),
            calculated_info: DerivedInfo::zeroed(),
            computer_settings: ComputerSettings::zeroed(),
            ui_settings: UiSettings::default(),
            listeners: Vec::new(),
            calling_listeners: false,
        }
    }

    pub fn basic(&self) -> &MoreData {
        &self.gps_info
    }
    pub fn calculated(&self) -> &DerivedInfo {
        &self.calculated_info
    }
    pub fn get_computer_settings(&self) -> &ComputerSettings {
        &self.computer_settings
    }
    pub fn get_ui_settings(&self) -> &UiSettings {
        &self.ui_settings
    }

    pub fn listener_count(&self) -> usize {
        self.listeners.len()
    }

    pub fn add_listener(&mut self, listener: ListenerRef) {
        assert!(!self.calling_listeners);
        // must not be registered already
        assert!(!self.listeners.iter().any(|l| Rc::ptr_eq(l, &listener)));
        self.listeners.push(listener);
    }

    pub fn remove_listener(&mut self, listener: &ListenerRef) {
        assert!(!self.calling_listeners);
        let i = self.listeners.iter().position(|l| Rc::ptr_eq(l, listener));
        let i = i.expect("listener not registered");
        self.listeners.remove(i);
    }

    pub fn broadcast_gps_update(&mut self) {
        self.calling_listeners = true;
        for l in &self.listeners {
            l.borrow_mut().on_gps_update(&self.gps_info);
        }
        self.calling_listeners = false;
    }

    pub fn broadcast_calculated_update(&mut self) {
        self.calling_listeners = true;
        for l in &self.listeners {
            l.borrow_mut().on_calculated_update(&self.gps_info, &self.calculated_info);
        }
        self.calling_listeners = false;
    }

    pub fn broadcast_computer_settings_update(&mut self) {
        self.calling_listeners = true;
        for l in &self.listeners {
            l.borrow_mut().on_computer_settings_update(&self.computer_settings);
        }
        self.calling_listeners = false;
    }

    pub fn broadcast_ui_settings_update(&mut self) {
        self.calling_listeners = true;
        for l in &self.listeners {
            l.borrow_mut().on_ui_settings_update(&self.ui_settings);
        }
        self.calling_listeners = false;
    }
}
