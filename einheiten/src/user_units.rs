// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/UserUnits.cpp vollständig (Benutzereinheiten aus basis_core::units::units::current()).
use crate::units_fmt::*;
use basis_core::units::units::{
    current, get_user_altitude_unit, get_user_distance_unit, get_user_mass_unit, get_user_pressure_unit,
    get_user_speed_unit, get_user_task_speed_unit, get_user_temperature_unit, get_user_vertical_speed_unit,
    get_user_wind_speed_unit, get_user_wing_loading_unit,
};
use basis_core::{AtmosphericPressure, Unit};

pub fn format_user_wing_loading(value: f64, include_unit: bool) -> Vec<u8> {
    format_wing_loading(value, get_user_wing_loading_unit(), include_unit)
}

pub fn format_user_mass(value: f64, include_unit: bool) -> Vec<u8> {
    format_mass(value, get_user_mass_unit(), include_unit)
}

pub fn format_user_altitude(value: f64, include_unit: bool) -> Vec<u8> {
    format_altitude(value, get_user_altitude_unit(), include_unit)
}

/// GetAlternateAltitudeUnit
fn get_alternate_altitude_unit(unit: Unit) -> Unit {
    match unit {
        Unit::Meter => Unit::Feet,
        Unit::Feet => Unit::Meter,
        _ => unit,
    }
}

pub fn format_alternate_user_altitude(value: f64, include_unit: bool) -> Vec<u8> {
    format_altitude(value, get_alternate_altitude_unit(get_user_altitude_unit()), include_unit)
}

pub fn format_relative_user_altitude(value: f64, include_unit: bool) -> Vec<u8> {
    format_relative_altitude(value, get_user_altitude_unit(), include_unit)
}

pub fn format_user_distance(value: f64, include_unit: bool, precision: i32) -> Vec<u8> {
    format_distance(value, get_user_distance_unit(), include_unit, precision)
}

pub fn format_small_user_distance(value: f64, include_unit: bool, precision: i32) -> (Vec<u8>, Unit) {
    format_small_distance(value, get_user_distance_unit(), include_unit, precision)
}

/// FormatUserDistanceSmart(value, include_unit, small_unit_threshold, precision_threshold)
pub fn format_user_distance_smart(
    value: f64,
    include_unit: bool,
    small_unit_threshold: f64,
    precision_threshold: f64,
) -> Vec<u8> {
    format_user_distance_smart_unit(value, include_unit, small_unit_threshold, precision_threshold).0
}

/// Wie das Original mit Rückgabe der gewählten Einheit.
pub fn format_user_distance_smart_unit(
    value: f64,
    include_unit: bool,
    small_unit_threshold: f64,
    precision_threshold: f64,
) -> (Vec<u8>, Unit) {
    format_distance_smart(value, get_user_distance_unit(), include_unit, small_unit_threshold, precision_threshold)
}

pub fn format_user_map_scale(value: f64, include_unit: bool) -> (Vec<u8>, Unit) {
    format_distance_smart(value, get_user_distance_unit(), include_unit, 1000.0, 9.999)
}

pub fn format_user_speed(value: f64, include_unit: bool, precision: bool) -> Vec<u8> {
    format_speed(value, get_user_speed_unit(), include_unit, precision)
}

/// FormatUserWindSpeed(value, include_unit, precision)
pub fn format_user_wind_speed(value: f64, include_unit: bool, precision: bool) -> Vec<u8> {
    format_speed(value, get_user_wind_speed_unit(), include_unit, precision)
}

pub fn format_user_task_speed(value: f64, include_unit: bool, precision: bool) -> Vec<u8> {
    format_speed(value, get_user_task_speed_unit(), include_unit, precision)
}

pub fn get_user_vertical_speed_format(include_unit: bool, include_sign: bool) -> &'static str {
    get_vertical_speed_format(get_user_vertical_speed_unit(), include_unit, include_sign)
}

pub fn get_user_vertical_speed_step() -> f64 {
    get_vertical_speed_step(get_user_vertical_speed_unit())
}

pub fn format_user_vertical_speed(value: f64, include_unit: bool, include_sign: bool) -> Vec<u8> {
    format_vertical_speed(value, get_user_vertical_speed_unit(), include_unit, include_sign)
}

/// FormatUserTemperature(value, include_unit)
pub fn format_user_temperature(value: f64, include_unit: bool) -> Vec<u8> {
    format_temperature(value, get_user_temperature_unit(), include_unit)
}

/// FormatUserPressure(pressure, include_unit)
pub fn format_user_pressure(pressure: AtmosphericPressure, include_unit: bool) -> Vec<u8> {
    format_pressure(pressure, get_user_pressure_unit(), include_unit)
}

pub fn get_user_pressure_format(include_unit: bool) -> &'static str {
    get_pressure_format(get_user_pressure_unit(), include_unit)
}

pub fn get_user_pressure_step() -> f64 {
    get_pressure_step(current().pressure_unit)
}
