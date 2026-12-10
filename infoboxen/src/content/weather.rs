// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Weather.cpp: die Update-Funktionen (Luftfeuchte, Temperatur, Wind). NICHT übersetzt: HandleKey der
//! Vorhersagetemperatur, Panel-Zeiger, PaintWindArrow/OnCustomPaint (Zeichnen).
use crate::data::{InfoBoxData, fmt_f, fmt_i};
use basis_core::units::units::{current, to_user_wind_speed};
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use einheiten::angle_fmt::format_bearing;
use einheiten::user_units::format_user_wind_speed;

/// UpdateInfoBoxHumidity
pub fn update_humidity(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.humidity_available {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_i(0, basic.humidity as i32 as i64));
}

/// UpdateInfoBoxTemperature
pub fn update_temperature(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.temperature_available {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(2, 1, basic.temperature.to_user()));
    data.set_value_unit(current().temperature_unit);
}

/// InfoBoxContentTemperatureForecast::Update
pub fn update_temperature_forecast(data: &mut InfoBoxData, settings: &ComputerSettings) {
    data.fmt_value(&fmt_f(2, 1, settings.forecast_temperature.to_user()));
    data.set_value_unit(current().temperature_unit);
}

/// UpdateInfoBoxWindSpeed
pub fn update_wind_speed(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if !calc.wind_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(2, 0, to_user_wind_speed(calc.wind.norm)));
    data.set_value_unit(current().wind_speed_unit);
    data.set_comment_angle(calc.wind.bearing, b"");
}

/// UpdateInfoBoxWindBearing
pub fn update_wind_bearing(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if !calc.wind_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_angle(calc.wind.bearing, b"");
    data.set_comment(&format_user_wind_speed(calc.wind.norm, true, false));
}

/// UpdateInfoBoxInstWindSpeed
pub fn update_inst_wind_speed(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.external_instantaneous_wind_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(2, 0, to_user_wind_speed(basic.external_instantaneous_wind.norm)));
    data.set_value_unit(current().wind_speed_unit);
    data.set_comment_angle(basic.external_instantaneous_wind.bearing, b"");
}

/// UpdateInfoBoxInstWindBearing
pub fn update_inst_wind_bearing(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.external_instantaneous_wind_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_angle(basic.external_instantaneous_wind.bearing, b"");
    data.set_comment(&format_user_wind_speed(basic.external_instantaneous_wind.norm, true, false));
}

/// UpdateInfoBoxHeadWind
pub fn update_head_wind(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if !calc.head_wind_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.fmt_value(&fmt_f(2, 0, to_user_wind_speed(calc.head_wind)));
    data.set_value_unit(current().wind_speed_unit);
}

/// UpdateInfoBoxHeadWindSimplified
pub fn update_head_wind_simplified(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.ground_speed_available.is_valid() || !basic.airspeed_available.is_valid() {
        data.set_invalid();
        return;
    }
    let value = basic.true_airspeed - basic.ground_speed;
    data.fmt_value(&fmt_f(2, 0, to_user_wind_speed(value)));
    data.set_value_unit(current().wind_speed_unit);
}

/// InfoBoxContentWindArrow::Update
pub fn update_wind_arrow(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    if !calc.wind_available.is_valid() || calc.wind.is_zero() {
        data.set_invalid();
        return;
    }
    data.set_custom((calc.wind_available.to_integer() + basic.attitude.heading_available.to_integer()) as u64);
    let speed = format_user_wind_speed(calc.wind.norm, true, false);
    let mut buf = format_bearing(16, calc.wind.bearing, None);
    buf.extend_from_slice(b" / ");
    buf.extend_from_slice(&speed);
    buf.truncate(35);
    data.set_comment(&buf);
}
