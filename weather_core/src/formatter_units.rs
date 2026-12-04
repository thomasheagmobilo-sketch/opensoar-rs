// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/Units.cpp und Formatter/UserUnits.cpp, soweit der NOAAFormatter sie braucht:
//! FormatDistance, FormatDistanceSmart (mit GetSmallerDistanceUnit/GetBestDistanceUnit/
//! GetBestDistancePrecision), FormatSpeed, FormatTemperature, FormatPressure, GetPressureFormat sowie
//! FormatUserDistanceSmart, FormatUserWindSpeed, FormatUserTemperature, FormatUserPressure.
//! Die übrigen Funktionen der beiden Dateien (Masse, Höhe, Flächenbelastung, Steigen, Kartenmaßstab usw.)
//! werden vom Wetter nicht benutzt und sind nicht übersetzt.
//! Ausgabe als Bytes; `%.*f` entspricht Rusts `{:.*}` (exakte Dezimalrundung, ties-to-even, "-0").

use basis_core::units::descriptor::get_unit_name;
use basis_core::units::system::to_user_unit;
use basis_core::units::units::{
    get_user_distance_unit, get_user_pressure_unit, get_user_temperature_unit, get_user_wind_speed_unit,
};
use basis_core::{AtmosphericPressure, Unit};

/// printf("%.*f", precision, value)
fn fmt_f(precision: i32, value: f64) -> String {
    format!("{:.*}", precision as usize, value)
}

/// FormatDistance(buffer, value, unit, include_unit, precision)
pub fn format_distance(value: f64, unit: Unit, include_unit: bool, precision: i32) -> Vec<u8> {
    let value = to_user_unit(value, unit);

    let mut s = fmt_f(precision, value).into_bytes();
    if include_unit {
        s.push(b' ');
        s.extend_from_slice(get_unit_name(unit).as_bytes());
    }
    s
}

/// GetSmallerDistanceUnit
fn get_smaller_distance_unit(unit: Unit) -> Unit {
    match unit {
        Unit::Kilometer => Unit::Meter,
        Unit::NauticalMiles | Unit::StatuteMiles => Unit::Feet,
        _ => unit,
    }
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

    let prec = (precision && value < 100.) as i32;
    let mut s = fmt_f(prec, value).into_bytes();
    if include_unit {
        s.push(b' ');
        s.extend_from_slice(get_unit_name(unit).as_bytes());
    }
    s
}

/// FormatTemperature(buffer, value, unit, include_unit)
pub fn format_temperature(value: f64, unit: Unit, include_unit: bool) -> Vec<u8> {
    let value = to_user_unit(value, unit);

    let mut s = fmt_f(0, value).into_bytes();
    if include_unit {
        s.push(b' ');
        s.extend_from_slice(get_unit_name(unit).as_bytes());
    }
    s
}

/// GetPressureFormat(unit, include_unit): "%.2f %s", "%.f %s", "%.2f", "%.f" als (Nachkommastellen, mit Einheit)
pub fn get_pressure_format(unit: Unit) -> i32 {
    if unit == Unit::InchMercury { 2 } else { 0 }
}

/// FormatPressure(buffer, pressure, unit, include_unit)
pub fn format_pressure(pressure: AtmosphericPressure, unit: Unit, include_unit: bool) -> Vec<u8> {
    let p = to_user_unit(pressure.get_hecto_pascal(), unit);

    let mut s = fmt_f(get_pressure_format(unit), p).into_bytes();
    if include_unit {
        s.push(b' ');
        s.extend_from_slice(get_unit_name(unit).as_bytes());
    }
    s
}

/// FormatUserDistanceSmart(value, include_unit, small_unit_threshold, precision_threshold)
pub fn format_user_distance_smart(
    value: f64,
    include_unit: bool,
    small_unit_threshold: f64,
    precision_threshold: f64,
) -> Vec<u8> {
    format_distance_smart(value, get_user_distance_unit(), include_unit, small_unit_threshold, precision_threshold).0
}

/// FormatUserWindSpeed(value, include_unit, precision)
pub fn format_user_wind_speed(value: f64, include_unit: bool, precision: bool) -> Vec<u8> {
    format_speed(value, get_user_wind_speed_unit(), include_unit, precision)
}

/// FormatUserTemperature(value, include_unit)
pub fn format_user_temperature(value: f64, include_unit: bool) -> Vec<u8> {
    format_temperature(value, get_user_temperature_unit(), include_unit)
}

/// FormatUserPressure(pressure, include_unit)
pub fn format_user_pressure(pressure: AtmosphericPressure, include_unit: bool) -> Vec<u8> {
    format_pressure(pressure, get_user_pressure_unit(), include_unit)
}
