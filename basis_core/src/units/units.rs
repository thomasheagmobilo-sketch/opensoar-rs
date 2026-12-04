// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::sync::Mutex;

use crate::atmosphere::{AtmosphericPressure, Temperature};
use crate::units::{
    Unit, UnitGroup, UnitSetting, descriptor::get_unit_name, system::{to_sys_unit, to_user_unit},
};

static CURRENT: Mutex<UnitSetting> = Mutex::new(UnitSetting::new(
    Unit::Kilometer,
    Unit::Meter,
    Unit::DegreesCelcius,
    Unit::KilometerPerHour,
    Unit::MeterPerSecond,
    Unit::KilometerPerHour,
    Unit::KilometerPerHour,
    Unit::Hectopascal,
    Unit::KgPerM2,
    Unit::Kg,
    Unit::Undefined,
));

pub fn current() -> UnitSetting {
    *CURRENT.lock().unwrap()
}

pub fn set_config(new_config: UnitSetting) {
    *CURRENT.lock().unwrap() = new_config;
}

pub fn get_user_wing_loading_unit() -> Unit {
    current().wing_loading_unit
}

pub fn get_user_mass_unit() -> Unit {
    current().mass_unit
}

pub fn get_user_distance_unit() -> Unit {
    current().distance_unit
}

pub fn get_user_altitude_unit() -> Unit {
    current().altitude_unit
}

pub fn get_user_temperature_unit() -> Unit {
    current().temperature_unit
}

pub fn get_user_speed_unit() -> Unit {
    current().speed_unit
}

pub fn get_user_task_speed_unit() -> Unit {
    current().task_speed_unit
}

pub fn get_user_vertical_speed_unit() -> Unit {
    current().vertical_speed_unit
}

pub fn get_user_wind_speed_unit() -> Unit {
    current().wind_speed_unit
}

pub fn get_user_pressure_unit() -> Unit {
    current().pressure_unit
}

pub fn get_user_unit_by_group(group: UnitGroup) -> Unit {
    current().get_by_group(group)
}

pub fn get_speed_name() -> &'static str {
    get_unit_name(get_user_speed_unit())
}

pub fn get_vertical_speed_name() -> &'static str {
    get_unit_name(get_user_vertical_speed_unit())
}

pub fn get_wind_speed_name() -> &'static str {
    get_unit_name(get_user_wind_speed_unit())
}

pub fn get_distance_name() -> &'static str {
    get_unit_name(get_user_distance_unit())
}

pub fn get_altitude_name() -> &'static str {
    get_unit_name(get_user_altitude_unit())
}

pub fn get_temperature_name() -> &'static str {
    get_unit_name(get_user_temperature_unit())
}

pub fn get_task_speed_name() -> &'static str {
    get_unit_name(get_user_task_speed_unit())
}

pub fn get_pressure_name() -> &'static str {
    get_unit_name(get_user_pressure_unit())
}

pub fn to_user_altitude(value: f64) -> f64 {
    to_user_unit(value, current().altitude_unit)
}

pub fn to_sys_altitude(value: f64) -> f64 {
    to_sys_unit(value, current().altitude_unit)
}

pub fn to_user_distance(value: f64) -> f64 {
    to_user_unit(value, current().distance_unit)
}

pub fn to_sys_distance(value: f64) -> f64 {
    to_sys_unit(value, current().distance_unit)
}

pub fn to_user_speed(value: f64) -> f64 {
    to_user_unit(value, current().speed_unit)
}

pub fn to_sys_speed(value: f64) -> f64 {
    to_sys_unit(value, current().speed_unit)
}

pub fn to_user_vspeed(value: f64) -> f64 {
    to_user_unit(value, current().vertical_speed_unit)
}

pub fn to_sys_vspeed(value: f64) -> f64 {
    to_sys_unit(value, current().vertical_speed_unit)
}

pub fn to_user_task_speed(value: f64) -> f64 {
    to_user_unit(value, current().task_speed_unit)
}

pub fn to_sys_task_speed(value: f64) -> f64 {
    to_sys_unit(value, current().task_speed_unit)
}

pub fn to_user_wind_speed(value: f64) -> f64 {
    to_user_unit(value, current().wind_speed_unit)
}

pub fn to_sys_wind_speed(value: f64) -> f64 {
    to_sys_unit(value, current().wind_speed_unit)
}

pub fn to_user_pressure_double(value: f64) -> f64 {
    to_user_unit(value, current().pressure_unit)
}

pub fn to_user_pressure(value: AtmosphericPressure) -> f64 {
    to_user_pressure_double(value.get_hecto_pascal())
}

pub fn to_sys_pressure(value: f64) -> f64 {
    to_sys_unit(value, current().pressure_unit)
}

pub fn from_user_pressure(value: f64) -> AtmosphericPressure {
    AtmosphericPressure::hecto_pascal(to_sys_pressure(value))
}

pub fn to_user_mass(value: f64) -> f64 {
    to_user_unit(value, current().mass_unit)
}

pub fn to_sys_mass(value: f64) -> f64 {
    to_sys_unit(value, current().mass_unit)
}

pub fn to_user_rotation(value: f64) -> f64 {
    to_user_unit(value, current().rotation_unit)
}

pub fn to_sys_rotation(value: f64) -> f64 {
    to_sys_unit(value, current().rotation_unit)
}

pub fn temperature_from_user(value: f64) -> Temperature {
    Temperature::from_kelvin(to_sys_unit(value, get_user_temperature_unit()))
}

pub fn temperature_to_user(t: Temperature) -> f64 {
    to_user_unit(t.to_kelvin(), get_user_temperature_unit())
}
