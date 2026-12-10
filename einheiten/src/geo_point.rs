// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/GeoPointFormatter.cpp und UserGeoPointFormatter.cpp (alle Formate inkl. UTM).
//! Die Puffer werden wie im Original als Bytefeld mit Größe `size` nachgebildet.
use crate::cfmt::{Arg, cstr, snprintf_into};
use geo_core::{CoordinateFormat, GeoPoint};
use geo_core::utm::UTM;
use math_core::Angle;
use std::sync::atomic::{AtomicU8, Ordering};

const DEG: &str = "\u{b0}";

fn format_one(angle: Angle, buf: &mut [u8], size: usize, format: CoordinateFormat, signs: (u8, u8), lon: bool) -> bool {
    let sign = if angle.is_negative() { signs.0 } else { signs.1 };
    let mut m = angle.absolute_degrees();
    let (dd_fmt, ddd_fmt) = if lon { ("%03d", "%09.5f") } else { ("%02d", "%08.5f") };
    match format {
        CoordinateFormat::DDMMSS => {
            let mut dd = m as i32;
            m = (m - dd as f64) * 60.0;
            let mut mm = m as i32;
            m = (m - mm as f64) * 60.0;
            let mut ss = (m + 0.5) as i32;
            if ss >= 60 {
                mm += 1;
                ss -= 60;
            }
            if mm >= 60 {
                dd += 1;
                mm -= 60;
            }
            let f = format!("{dd_fmt}{DEG}%02d'%02d\" %c");
            snprintf_into(buf, size, &f, &[Arg::i(dd as i64), Arg::i(mm as i64), Arg::i(ss as i64), Arg::c(sign)]);
        }
        CoordinateFormat::DDMMSS_S => {
            let dd = m as i32;
            m = (m - dd as f64) * 60.0;
            let mm = m as i32;
            m = (m - mm as f64) * 60.0;
            let f = format!("{dd_fmt}{DEG}%02d'%04.1f\" %c");
            snprintf_into(buf, size, &f, &[Arg::i(dd as i64), Arg::i(mm as i64), Arg::f(m), Arg::c(sign)]);
        }
        CoordinateFormat::DDMM_MMM => {
            let dd = m as i32;
            m = (m - dd as f64) * 60.0;
            let f = format!("{dd_fmt}{DEG}%06.3f' %c");
            snprintf_into(buf, size, &f, &[Arg::i(dd as i64), Arg::f(m), Arg::c(sign)]);
        }
        CoordinateFormat::DD_DDDDD => {
            let f = format!("{ddd_fmt}{DEG} %c");
            snprintf_into(buf, size, &f, &[Arg::f(m), Arg::c(sign)]);
        }
        CoordinateFormat::UTM => return false,
    }
    true
}

/// FormatLongitude(longitude, buffer, size, format); false bei UTM (Puffer unverändert).
pub fn format_longitude(longitude: Angle, buf: &mut [u8], size: usize, format: CoordinateFormat) -> bool {
    format_one(longitude, buf, size, format, (b'W', b'E'), true)
}

/// FormatLatitude(latitude, buffer, size, format); false bei UTM (Puffer unverändert).
pub fn format_latitude(latitude: Angle, buf: &mut [u8], size: usize, format: CoordinateFormat) -> bool {
    format_one(latitude, buf, size, format, (b'S', b'N'), false)
}

/// FormatUTM: `"%u%c%c%.0f%c%.0f"`
fn format_utm(location: GeoPoint, buf: &mut [u8], size: usize, separator: u8) {
    let utm = UTM::from_geo_point(location);
    snprintf_into(
        buf,
        size,
        "%u%c%c%.0f%c%.0f",
        &[
            Arg::u(utm.zone_number as u64),
            Arg::c(utm.zone_letter as u32 as u8),
            Arg::c(separator),
            Arg::f(utm.easting),
            Arg::c(separator),
            Arg::f(utm.northing),
        ],
    );
}

/// FormatGeoPoint(location, buffer, size, format, separator): `false` entspricht nullptr.
/// `buf` muss größer als `size` und mit Nullen vorbelegt sein (wie im Treiber des Originals).
pub fn format_geo_point(location: GeoPoint, buf: &mut [u8], size: usize, format: CoordinateFormat, separator: u8) -> bool {
    if format == CoordinateFormat::UTM {
        format_utm(location, buf, size, separator);
        return true;
    }

    // GeoPointFormatter.cpp:181-184: FormatLatitude liefert nur bei UTM false, und UTM ist oben erledigt (unerreichbar).
    let _ = format_latitude(location.latitude, buf, size, format);

    let p = cstr(buf).len();
    if p >= size {
        return false;
    }
    buf[p] = separator;
    let p = p + 1;
    format_longitude(location.longitude, &mut buf[p..], size - p, format)
}

// ---- UserGeoPointFormatter.cpp ----

static USER_COORDINATE_FORMAT: AtomicU8 = AtomicU8::new(CoordinateFormat::DDMMSS as u8);

fn user_format() -> CoordinateFormat {
    match USER_COORDINATE_FORMAT.load(Ordering::Relaxed) {
        0 => CoordinateFormat::DDMMSS,
        1 => CoordinateFormat::DDMMSS_S,
        2 => CoordinateFormat::DDMM_MMM,
        3 => CoordinateFormat::DD_DDDDD,
        _ => CoordinateFormat::UTM,
    }
}

pub fn set_user_coordinate_format(fmt: CoordinateFormat) {
    USER_COORDINATE_FORMAT.store(fmt as u8, Ordering::Relaxed);
}

pub fn format_user_longitude(longitude: Angle, buf: &mut [u8], size: usize) -> bool {
    format_longitude(longitude, buf, size, user_format())
}

pub fn format_user_latitude(latitude: Angle, buf: &mut [u8], size: usize) -> bool {
    format_latitude(latitude, buf, size, user_format())
}

pub fn format_user_geo_point(location: GeoPoint, buf: &mut [u8], size: usize, separator: u8) -> bool {
    format_geo_point(location, buf, size, user_format(), separator)
}
