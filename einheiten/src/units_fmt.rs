// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/Units.cpp vollständig. Ausgabe als Bytes (ohne NUL); der Puffer des Originals ist unbegrenzt
//! (`StringFormatUnsafe`/`sprintf`).
use crate::cfmt::{Arg, iround_c, sprintf};
use basis_core::units::descriptor::get_unit_name;
use basis_core::units::system::to_user_unit;
use basis_core::{AtmosphericPressure, Unit};

fn name(unit: Unit) -> &'static [u8] {
    get_unit_name(unit).as_bytes()
}

/// static FormatInteger
fn format_integer(value: f64, unit: Unit, include_unit: bool, include_sign: bool) -> Vec<u8> {
    let uvalue = to_user_unit(value, unit);
    let ivalue = iround_c(uvalue) as i64;

    if include_unit {
        sprintf(if include_sign { "%+d %s" } else { "%d %s" }, &[Arg::i(ivalue), Arg::s(name(unit))])
    } else {
        sprintf(if include_sign { "%+d" } else { "%d" }, &[Arg::i(ivalue)])
    }
}

pub fn format_mass(value: f64, unit: Unit, include_unit: bool) -> Vec<u8> {
    format_integer(value, unit, include_unit, false)
}

pub fn format_wing_loading(value: f64, unit: Unit, include_unit: bool) -> Vec<u8> {
    let uvalue = to_user_unit(value, unit);
    let precision = if uvalue > 20.0 { 0 } else { 1 };

    if include_unit {
        sprintf("%.*f %s", &[Arg::i(precision), Arg::f(uvalue), Arg::s(name(unit))])
    } else {
        sprintf("%.*f", &[Arg::i(precision), Arg::f(uvalue)])
    }
}

pub fn format_altitude(value: f64, unit: Unit, include_unit: bool) -> Vec<u8> {
    format_integer(value, unit, include_unit, false)
}

pub fn format_relative_altitude(value: f64, unit: Unit, include_unit: bool) -> Vec<u8> {
    format_integer(value, unit, include_unit, true)
}

/// FormatDistance(buffer, value, unit, include_unit, precision)
pub fn format_distance(value: f64, unit: Unit, include_unit: bool, precision: i32) -> Vec<u8> {
    let value = to_user_unit(value, unit);

    if include_unit {
        sprintf("%.*f %s", &[Arg::i(precision as i64), Arg::f(value), Arg::s(name(unit))])
    } else {
        sprintf("%.*f", &[Arg::i(precision as i64), Arg::f(value)])
    }
}

/// GetSmallerDistanceUnit
fn get_smaller_distance_unit(unit: Unit) -> Unit {
    match unit {
        Unit::Kilometer => Unit::Meter,
        Unit::NauticalMiles | Unit::StatuteMiles => Unit::Feet,
        _ => unit,
    }
}

/// FormatSmallDistance: Text und gewählte (kleinere) Einheit
pub fn format_small_distance(value: f64, unit: Unit, include_unit: bool, precision: i32) -> (Vec<u8>, Unit) {
    let unit = get_smaller_distance_unit(unit);
    let value = to_user_unit(value, unit);

    let s = if include_unit {
        sprintf("%.*f %s", &[Arg::i(precision as i64), Arg::f(value), Arg::s(name(unit))])
    } else {
        sprintf("%.*f", &[Arg::i(precision as i64), Arg::f(value)])
    };
    (s, unit)
}

/// GetBestDistanceUnit(value, unit, threshold)
fn get_best_distance_unit(value: f64, unit: Unit, threshold: f64) -> Unit {
    let small_unit = get_smaller_distance_unit(unit);
    if small_unit == unit {
        return unit;
    }

    let small_value = to_user_unit(value, small_unit);
    if small_value > threshold { unit } else { small_unit }
}

/// GetBestDistancePrecision(value, unit, threshold)
fn get_best_distance_precision(value: f64, unit: Unit, threshold: f64) -> i32 {
    let value = to_user_unit(value, unit);
    if value >= threshold {
        0
    } else if value > threshold / 10. {
        1
    } else {
        2
    }
}

/// FormatDistanceSmart: liefert Text und gewählte Einheit
pub fn format_distance_smart(
    value: f64,
    unit: Unit,
    include_unit: bool,
    small_unit_threshold: f64,
    precision_threshold: f64,
) -> (Vec<u8>, Unit) {
    let unit = get_best_distance_unit(value, unit, small_unit_threshold);
    let precision = get_best_distance_precision(value, unit, precision_threshold);
    (format_distance(value, unit, include_unit, precision), unit)
}

/// FormatSpeed(buffer, value, unit, include_unit, precision)
pub fn format_speed(value: f64, unit: Unit, include_unit: bool, precision: bool) -> Vec<u8> {
    let value = to_user_unit(value, unit);

    let prec = (precision && value < 100.) as i64;
    if include_unit {
        sprintf("%.*f %s", &[Arg::i(prec), Arg::f(value), Arg::s(name(unit))])
    } else {
        sprintf("%.*f", &[Arg::i(prec), Arg::f(value)])
    }
}

/// GetVerticalSpeedFormat(unit, include_unit, include_sign)
pub fn get_vertical_speed_format(unit: Unit, include_unit: bool, include_sign: bool) -> &'static str {
    const FORMAT: [[[&str; 2]; 2]; 2] = [
        [["%.1f", "%+.1f"], ["%.1f %s", "%+.1f %s"]],
        [["%.0f", "%+.0f"], ["%.0f %s", "%+.0f %s"]],
    ];
    FORMAT[(unit == Unit::FeetPerMinute) as usize][include_unit as usize][include_sign as usize]
}

/// GetVerticalSpeedStep(unit)
pub fn get_vertical_speed_step(unit: Unit) -> f64 {
    match unit {
        Unit::FeetPerMinute => 10.0,
        Unit::Knots => 0.2,
        _ => 0.1,
    }
}

/// FormatVerticalSpeed(buffer, value, unit, include_unit, include_sign)
pub fn format_vertical_speed(value: f64, unit: Unit, include_unit: bool, include_sign: bool) -> Vec<u8> {
    let value = to_user_unit(value, unit);
    let fmt = get_vertical_speed_format(unit, include_unit, include_sign);

    if include_unit {
        sprintf(fmt, &[Arg::f(value), Arg::s(name(unit))])
    } else {
        sprintf(fmt, &[Arg::f(value)])
    }
}

/// FormatTemperature(buffer, value, unit, include_unit)
pub fn format_temperature(value: f64, unit: Unit, include_unit: bool) -> Vec<u8> {
    let value = to_user_unit(value, unit);

    if include_unit {
        sprintf("%.0f %s", &[Arg::f(value), Arg::s(name(unit))])
    } else {
        sprintf("%.0f", &[Arg::f(value)])
    }
}

/// GetPressureFormat(unit, include_unit)
pub fn get_pressure_format(unit: Unit, include_unit: bool) -> &'static str {
    if include_unit {
        if unit == Unit::InchMercury { "%.2f %s" } else { "%.f %s" }
    } else if unit == Unit::InchMercury {
        "%.2f"
    } else {
        "%.f"
    }
}

/// GetPressureStep(unit)
pub fn get_pressure_step(unit: Unit) -> f64 {
    if unit == Unit::InchMercury { 0.01 } else { 1. }
}

/// FormatPressure(buffer, pressure, unit, include_unit)
pub fn format_pressure(pressure: AtmosphericPressure, unit: Unit, include_unit: bool) -> Vec<u8> {
    let p = to_user_unit(pressure.get_hecto_pascal(), unit);
    let fmt = get_pressure_format(unit, include_unit);

    if include_unit {
        sprintf(fmt, &[Arg::f(p), Arg::s(name(unit))])
    } else {
        sprintf(fmt, &[Arg::f(p)])
    }
}
