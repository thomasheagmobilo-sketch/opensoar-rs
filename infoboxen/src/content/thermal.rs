// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Thermal.cpp: die Update-Funktionen. NICHT übersetzt: ThermalAssistant/ClimbPercent
//! (OnCustomPaint und Renderer-Anbindung), Panels.
use crate::data::{InfoBoxData, fmt_i};
use basis_core::units::units::current;
use computer::settings::{ComputerSettings, TriState};
use computer::state::{DerivedInfo, MoreData};
use einheiten::user_units::{format_small_user_distance, format_user_vertical_speed};
use math_core::Angle;

/// SetVSpeed (statisch in Thermal.cpp und MacCready.cpp)
pub fn set_vspeed(data: &mut InfoBoxData, value: f64) {
    let s = format_user_vertical_speed(value, false, false);
    let s: &[u8] = if s.first() == Some(&b'+') { &s[1..] } else { &s };
    data.set_value(s);
    data.set_value_unit(current().vertical_speed_unit);
}

/// UpdateInfoBoxVario
pub fn update_vario(data: &mut InfoBoxData, basic: &MoreData) {
    set_vspeed(data, basic.brutto_vario);
}

/// UpdateInfoBoxVarioNetto
pub fn update_vario_netto(data: &mut InfoBoxData, basic: &MoreData) {
    set_vspeed(data, basic.netto_vario);
}

/// UpdateInfoBoxThermal30s
pub fn update_thermal_30s(data: &mut InfoBoxData, calc: &DerivedInfo) {
    set_vspeed(data, calc.vario.average);
    data.set_value_color(if 2.0 * calc.vario.average < calc.common_stats.current_risk_mc { 1 } else { 0 });
    data.set_comment_from_vertical_speed(calc.climb.current_thermal.lift_rate, true);
}

/// UpdateInfoBoxThermalLastAvg
pub fn update_thermal_last_avg(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.climb.last_thermal;
    if !t.is_defined() {
        data.set_invalid();
        return;
    }
    set_vspeed(data, t.lift_rate);
}

/// UpdateInfoBoxThermalLastGain
pub fn update_thermal_last_gain(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.climb.last_thermal;
    if !t.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(t.gain);
    data.set_comment_from_vertical_speed(t.lift_rate, true);
}

/// UpdateInfoBoxThermalLastTime
pub fn update_thermal_last_time(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.climb.last_thermal;
    if !t.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines(t.duration as i64);
}

/// UpdateInfoBoxThermalAllAvg
pub fn update_thermal_all_avg(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if calc.circling_info.time_circling <= 0.0 {
        data.set_invalid();
        return;
    }
    set_vspeed(data, calc.circling_info.total_height_gain / calc.circling_info.time_circling);
}

/// UpdateInfoBoxThermalAvg
pub fn update_thermal_avg(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.climb.current_thermal;
    if !t.is_defined() {
        data.set_invalid();
        return;
    }
    set_vspeed(data, t.lift_rate);
    data.set_value_color(if t.lift_rate * 1.5 < calc.common_stats.current_risk_mc { 1 } else { 0 });
}

/// UpdateInfoBoxThermalGain
pub fn update_thermal_gain(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.climb.current_thermal;
    if !t.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(t.gain);
}

/// UpdateInfoBoxThermalTime
pub fn update_thermal_time(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.climb.current_thermal;
    if !t.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines(t.duration as i64);
}

/// UpdateInfoBoxThermalRatio
pub fn update_thermal_ratio(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if calc.circling_info.circling_percentage < 0.0 {
        data.set_invalid();
    } else {
        data.set_value_from_percent(calc.circling_info.circling_percentage);
        data.set_comment_from_percent(calc.circling_info.circling_climb_percentage);
    }
}

/// UpdateInfoBoxNonCirclingClimbRatio
pub fn update_non_circling_climb_ratio(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if calc.circling_info.noncircling_climb_percentage < 0.0 {
        data.set_invalid();
    } else {
        data.set_value_from_percent(calc.circling_info.noncircling_climb_percentage);
    }
}

/// UpdateInfoBoxVarioDistance
pub fn update_vario_distance(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if !calc.task_stats.task_valid {
        data.set_invalid();
        return;
    }
    let v = calc.task_stats.total.vario.get_value();
    set_vspeed(data, v);
    data.set_value_color(if v < 0.0 { 1 } else { 0 });
}

/// UpdateInfoBoxNextLegEqThermal
pub fn update_next_leg_eq_thermal(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if calc.next_leg_eq_thermal < 0.0 {
        data.set_invalid();
        return;
    }
    set_vspeed(data, calc.next_leg_eq_thermal);
}

/// UpdateInfoBoxSTFSwitch
pub fn update_stf_switch(data: &mut InfoBoxData, settings: &ComputerSettings) {
    if !settings.stf_switch.is_valid() {
        data.set_invalid();
        data.set_value(b"Unknown");
        return;
    }
    match settings.stf_switch.stf_mode {
        TriState::False => data.set_value(b"Vario"),
        TriState::True => data.set_value(b"STF"),
        TriState::Unknown => data.set_value(b"Unknown"),
    }
}

/// UpdateInfoBoxCircleDiameter
pub fn update_circle_diameter(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    if !basic.airspeed_available.is_valid() {
        data.set_invalid();
        return;
    }
    let turn_rate = calc.circling_info.turn_rate_heading_smoothed.absolute();
    if turn_rate < Angle::degrees(1.0) {
        data.set_invalid();
        return;
    }
    let circle_diameter = basic.true_airspeed / turn_rate.radians_value() * 2.0;
    if circle_diameter > 2000.0 {
        data.set_invalid();
        return;
    }
    let (s, unit) = format_small_user_distance(circle_diameter, false, 0);
    data.set_value(&s);
    data.set_value_unit(unit);
    let circle_duration = Angle::full_circle().native_value() / turn_rate.native_value();
    let mut c = fmt_i(0, circle_duration as i32 as i64);
    c.extend_from_slice(b" s");
    data.set_comment(&c);
}
