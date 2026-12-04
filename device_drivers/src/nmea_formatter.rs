// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Formatter/NMEAFormatter.cpp: nur FormatGPRMC und seine Hilfen (von CaiLNav benutzt).
// NICHT ÜBERSETZT: FormatGPGGA, FormatGPGSA, FormatPGRMZ (kein Aufrufer in den übersetzten Treibern).
use basis_core::units::system::to_user_unit;
use basis_core::Unit;
use basis_core::time::broken_date_time::BrokenDateTime;
use math_core::Angle;
use nmea::info::NmeaInfo;

/// snprintf(buffer, size, ...): schneidet auf size-1 Bytes ab (nur ASCII-Ausgaben; size ist stets eine Konstante >= 20).
pub fn snprintf_trunc(mut s: String, size: usize) -> String {
    if s.len() > size - 1 {
        s.truncate(size - 1);
    }
    s
}

/// printf("%0<width>.1f"): nichtendliche Werte werden von printf nie mit Nullen aufgefüllt.
pub fn pf_zero_1(width: usize, v: f64) -> String {
    if v.is_nan() {
        format!("{:>w$}", "nan", w = width)
    } else if v.is_infinite() {
        format!("{:>w$}", if v < 0.0 { "-inf" } else { "inf" }, w = width)
    } else {
        format!("{:0w$.1}", v, w = width)
    }
}

pub fn format_latitude(latitude: Angle) -> String {
    let d = latitude.to_dmm();
    snprintf_trunc(
        format!("{:02}{:02}.{:03},{}", d.degrees, d.minutes, d.decimal_minutes, if latitude.is_negative() { 'S' } else { 'N' }),
        20,
    )
}

pub fn format_longitude(longitude: Angle) -> String {
    let d = longitude.to_dmm();
    snprintf_trunc(
        format!("{:03}{:02}.{:03},{}", d.degrees, d.minutes, d.decimal_minutes, if longitude.is_negative() { 'W' } else { 'E' }),
        20,
    )
}

pub fn format_variation(variation: Angle) -> String {
    snprintf_trunc(
        format!("{},{}", pf_zero_1(5, variation.absolute_degrees()), if variation.is_negative() { 'W' } else { 'E' }),
        20,
    )
}

pub fn format_time(t: &BrokenDateTime) -> String {
    snprintf_trunc(format!("{:02}{:02}{:02}.00", t.time.hour, t.time.minute, t.time.second), 20)
}

pub fn format_date(t: &BrokenDateTime) -> String {
    snprintf_trunc(format!("{:02}{:02}{:02}", t.date.day, t.date.month, t.date.year % 100), 20)
}

/// FormatGPRMC(buffer, buffer_size, info): Ergebnis ohne NUL, auf buffer_size-1 abgeschnitten.
pub fn format_gprmc(buffer_size: usize, info: &NmeaInfo) -> Vec<u8> {
    let lat = format_latitude(info.location.latitude);
    let lon = format_longitude(info.location.longitude);
    let var = format_variation(info.variation);
    let time = format_time(&info.date_time_utc);
    let date = format_date(&info.date_time_utc);

    let s = if info.time_available.is_valid() && info.location_available.is_valid() {
        format!(
            "GPRMC,{},A,{},{},{},{},{},{}",
            time,
            lat,
            lon,
            pf_zero_1(5, to_user_unit(info.ground_speed, Unit::Knots)),
            pf_zero_1(5, info.track.degrees_value()),
            date,
            if info.variation_available.is_valid() { var.as_str() } else { "," }
        )
    } else {
        "GPRMC,,V,,,,,,,,,".to_string()
    };
    snprintf_trunc(s, buffer_size).into_bytes()
}
