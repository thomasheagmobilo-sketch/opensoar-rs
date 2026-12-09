// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Speed.cpp (ohne HandleKey).
use crate::data::InfoBoxData;
use computer::state::{DerivedInfo, MoreData};
use computer::settings::ComputerSettings;
use einheiten::user_units::format_user_wind_speed;

/// InfoBoxContentSpeedGround::Update
pub fn update_speed_ground(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    if !basic.ground_speed_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_speed(basic.ground_speed, true);
    if !calc.head_wind_available.is_valid() {
        data.set_comment_invalid();
        return;
    }
    data.set_comment(&format_user_wind_speed(-calc.head_wind, true, false));
}

/// UpdateInfoBoxSpeedIndicated
pub fn update_speed_indicated(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.airspeed_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_speed(basic.indicated_airspeed, false);
}

/// UpdateInfoBoxSpeed
pub fn update_speed(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.airspeed_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_speed(basic.true_airspeed, false);
}

/// UpdateInfoBoxSpeedMacCready
pub fn update_speed_mac_cready(data: &mut InfoBoxData, calc: &DerivedInfo) {
    data.set_value_from_speed(calc.common_stats.v_block, false);
}

/// UpdateInfoBoxSpeedDolphin
pub fn update_speed_dolphin(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    data.set_value_from_speed(calc.v_stf, false);
    if settings.features.block_stf_enabled {
        data.set_comment(b"BLOCK");
    } else {
        data.set_comment(b"DOLPHIN");
    }
}
