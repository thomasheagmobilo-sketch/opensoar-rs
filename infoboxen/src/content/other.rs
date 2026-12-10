// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Other.cpp (nur die Update-Teile; Zeichnen und Panel-Verweis gehören nicht dazu).
//! Fremddienst-Zweige (siehe AGENTS.md) fehlen absichtlich.
//! Systemgrößen (CPU-Last, Batterie des Geräts, Seitenliste) kommen als Parameter statt aus globalen Zuständen.
use crate::data::{InfoBoxData, fmt_f, fmt_i};
use computer::state::MoreData;

/// Power::ExternalInfo::Status
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalPower {
    Unknown,
    Off,
    On,
}

/// Power::global_info (nur mit HAVE_BATTERY): externe Versorgung und Akku-Prozent
#[derive(Clone, Copy, Debug)]
pub struct PowerInfo {
    pub external: ExternalPower,
    pub remaining_percent: Option<u8>,
}

/// PageLayout::Main
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageMain {
    Map,
    FlarmRadar,
    ThermalAssistant,
    Horizon,
    Max,
}

/// UpdateInfoBoxHeartRate
pub fn update_heart_rate(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.heart_rate_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_i(0, basic.heart_rate as i64));
}

/// UpdateInfoBoxGLoad
pub fn update_g_load(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.acceleration.available {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(2, 2, basic.acceleration.g_load));
}

/// UpdateInfoBoxBattery, Zweig mit HAVE_BATTERY (Android, Kobo, SDL)
pub fn update_battery(data: &mut InfoBoxData, basic: &MoreData, power: &PowerInfo) {
    let mut display_supply_voltage_as_value = false;
    match power.external {
        ExternalPower::Off => {
            if basic.battery_level_available.is_valid() {
                let mut s = b"AC Off; ".to_vec();
                s.extend_from_slice(&fmt_i(0, basic.battery_level as i32 as i64));
                s.push(b'%');
                data.fmt_comment(&s);
            } else {
                data.set_comment(b"AC Off");
            }
        }
        ExternalPower::On => {
            if !basic.voltage_available.is_valid() {
                data.set_comment(b"AC ON");
            } else {
                display_supply_voltage_as_value = true;
                data.set_value_from_voltage(basic.voltage);
            }
        }
        ExternalPower::Unknown => data.set_comment_invalid(),
    }

    if let Some(p) = power.remaining_percent {
        if !display_supply_voltage_as_value {
            data.set_value_from_percent(p as f64);
        } else {
            data.set_comment_from_percent(p as f64);
        }
    } else if !display_supply_voltage_as_value {
        data.set_value_invalid();
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxBattery, Zweig ohne HAVE_BATTERY
pub fn update_battery_ohne_geraeteinfo(data: &mut InfoBoxData, basic: &MoreData) {
    if basic.voltage_available.is_valid() {
        data.set_value_from_voltage(basic.voltage);
        return;
    } else if basic.battery_level_available.is_valid() {
        data.set_value_from_percent(basic.battery_level);
        return;
    }
    data.set_invalid();
}

/// UpdateInfoBoxExperimental1 und UpdateInfoBoxExperimental2
pub fn update_experimental(data: &mut InfoBoxData) {
    data.set_invalid();
}

/// UpdateInfoBoxCPULoad; `percent_load` ist das Ergebnis von SystemLoadCPU()
pub fn update_cpu_load(data: &mut InfoBoxData, percent_load: Option<u8>) {
    if let Some(p) = percent_load {
        data.set_value_from_percent(p as f64);
    } else {
        data.set_invalid();
    }
}

/// UpdateInfoBoxFreeRAM (im Original nur ein Überbleibsel aus WinCE)
pub fn update_free_ram(data: &mut InfoBoxData) {
    data.set_invalid();
}

/// InfoBoxContentHorizon::Update
pub fn update_horizon(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.attitude.bank_angle_available.is_valid() && !basic.attitude.pitch_angle_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_custom(
        basic
            .attitude
            .bank_angle_available
            .to_integer()
            .wrapping_add(basic.attitude.pitch_angle_available.to_integer()) as u64,
    );
}

/// GetGPSStatus
fn gps_status(basic: &MoreData) -> &'static str {
    if !basic.alive.is_valid() {
        "Disconnected"
    } else if !basic.location_available.is_valid() {
        "Fix invalid"
    } else if !basic.gps_altitude_available.is_valid() {
        "2D fix"
    } else {
        "3D fix"
    }
}

/// UpdateInfoBoxNbrSat
pub fn update_nbr_sat(data: &mut InfoBoxData, basic: &MoreData) {
    let gps = &basic.gps;
    data.set_comment(gps_status(basic).as_bytes());

    if !basic.alive.is_valid() {
        data.set_comment(b"No GPS");
    } else if gps.satellites_used_available.is_valid() {
        data.fmt_value(&fmt_i(0, gps.satellites_used as i64));
    } else {
        data.set_value_invalid();
    }
}

/// UpdateInfoBoxPageIndex; `main` ist `settings.pages[state.current_index].main`
pub fn update_page_index(data: &mut InfoBoxData, main: PageMain, current_index: u32, n_pages: u32) {
    let text: &[u8] = match main {
        PageMain::Map => b"Map",
        PageMain::FlarmRadar => b"FLARM radar",
        PageMain::ThermalAssistant => b"Thermal assistant",
        PageMain::Horizon => b"Horizon",
        PageMain::Max => b"unknown",
    };
    data.set_comment(text);

    let mut s = fmt_i(0, current_index.wrapping_add(1) as i64);
    s.extend_from_slice(b" / ");
    s.extend_from_slice(&fmt_i(0, n_pages as i64));
    data.fmt_value(&s);
}
