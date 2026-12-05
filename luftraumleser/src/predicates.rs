// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Airspace/ActivePredicate.cpp und Airspace/AirspaceVisibility.cpp (ohne UI).
//! Die Einstellungs-Typen (Renderer/AirspaceRendererSettings.hpp, Teil von AirspaceComputerSettings) gibt es in den
//! übrigen Crates nicht; hier nur die von der Sichtbarkeitsprüfung gelesenen Felder.

use engine_airspace::AirspacePtr;
use engine_airspace::AirspaceClass;
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_glide::AltitudeState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AirspaceDisplayMode {
    ALLON = 0,
    CLIP = 1,
    AUTO = 2,
    ALLBELOW = 3,
    INSIDE = 4,
    ALLOFF = 5,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AirspaceClassRendererSettings {
    pub display: bool,
}

#[derive(Clone, Debug)]
pub struct AirspaceRendererSettings {
    pub classes: Vec<AirspaceClassRendererSettings>,
    pub altitude_mode: AirspaceDisplayMode,
    pub clip_altitude: u32,
}

/// Nur `warnings.altitude_warning_margin` aus AirspaceComputerSettings
#[derive(Clone, Copy, Debug)]
pub struct AirspaceComputerSettings {
    pub altitude_warning_margin: u32,
}

/// ActiveAirspacePredicate::operator(): mit Warnmanager dessen IsActive, sonst `airspace.IsActive()`.
pub fn active_airspace_predicate(warnings: Option<&AirspaceWarningManager>, airspace: &AirspacePtr) -> bool {
    match warnings {
        Some(w) => w.is_active(airspace),
        None => airspace.borrow().is_active(),
    }
}

pub fn is_airspace_type_visible(airspace: &AirspacePtr, renderer_settings: &AirspaceRendererSettings) -> bool {
    let c: AirspaceClass = airspace.borrow().get_class_or_type();
    renderer_settings.classes[c as usize].display
}

pub fn is_airspace_altitude_visible(
    airspace: &AirspacePtr,
    state: &AltitudeState,
    computer_settings: &AirspaceComputerSettings,
    renderer_settings: &AirspaceRendererSettings,
) -> bool {
    let a = airspace.borrow();
    let margin = computer_settings.altitude_warning_margin as f64;
    match renderer_settings.altitude_mode {
        AirspaceDisplayMode::ALLON => true,
        AirspaceDisplayMode::CLIP => a.get_base().get_altitude(state) <= renderer_settings.clip_altitude as f64,
        AirspaceDisplayMode::AUTO => a.get_base().is_below(state, margin) && a.get_top().is_above(state, margin),
        AirspaceDisplayMode::ALLBELOW => a.get_base().is_below(state, margin),
        AirspaceDisplayMode::INSIDE => a.get_base().is_below(state, 0.0) && a.get_top().is_above(state, 0.0),
        AirspaceDisplayMode::ALLOFF => false,
    }
}

/// AirspaceVisibility::operator()
pub fn airspace_visibility(
    airspace: &AirspacePtr,
    state: &AltitudeState,
    computer_settings: &AirspaceComputerSettings,
    renderer_settings: &AirspaceRendererSettings,
) -> bool {
    is_airspace_type_visible(airspace, renderer_settings)
        && is_airspace_altitude_visible(airspace, state, computer_settings, renderer_settings)
}
