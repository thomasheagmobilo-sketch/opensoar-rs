// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/Generator.hpp / IGC/Generator.cpp.
//! Alle Funktionen liefern den C-String-Inhalt ohne abschließendes NUL.

use basis_core::time::BrokenDateTime;
use geo_core::GeoPoint;
use math_core::uround;

use crate::cscan::cstr;

/// `IGCMakeTaskTakeoff`: IGC GNSS specification 3.6.3
pub const fn igc_make_task_takeoff() -> &'static [u8] {
    b"C0000000N00000000ETAKEOFF"
}

pub const fn igc_make_task_landing() -> &'static [u8] {
    b"C0000000N00000000ELANDING"
}

/// `FormatIGCTaskTimestamp`: IGC GNSS specification 3.6.1
pub fn format_igc_task_timestamp(date_time: &BrokenDateTime, number_of_turnpoints: u32) -> Vec<u8> {
    assert!(date_time.date.is_plausible() && date_time.time.is_plausible());

    format!(
        "C{:02}{:02}{:02}{:02}{:02}{:02}0000000000{:02}",
        date_time.date.day as u32,
        date_time.date.month as u32,
        date_time.date.year as u32 % 100,
        date_time.time.hour as u32,
        date_time.time.minute as u32,
        date_time.time.second as u32,
        number_of_turnpoints.wrapping_sub(2)
    )
    .into_bytes()
}

/// `FormatIGCLocation`: hängt die Position an `buffer` an.
pub fn format_igc_location(buffer: &mut Vec<u8>, location: &GeoPoint) {
    let latitude_suffix = if location.latitude.is_negative() { 'S' } else { 'N' };
    let latitude = uround((location.latitude.degrees_value() * 60000.0).abs());

    let longitude_suffix = if location.longitude.is_negative() { 'W' } else { 'E' };
    let longitude = uround((location.longitude.degrees_value() * 60000.0).abs());

    buffer.extend_from_slice(
        format!(
            "{:02}{:05}{}{:03}{:05}{}",
            latitude / 60000,
            latitude % 60000,
            latitude_suffix,
            longitude / 60000,
            longitude % 60000,
            longitude_suffix
        )
        .as_bytes(),
    );
}

/// `CopyASCIIUpper`: ohne Nicht-ASCII-Zeichen, höchstens `dest_size` Bytes.
fn copy_ascii_upper(out: &mut Vec<u8>, dest_size: usize, src: &[u8]) {
    let mut n = 0usize;
    for &ch in src {
        if ch >= 0x80 {
            continue;
        }
        if n == dest_size {
            break;
        }
        out.push(ch.to_ascii_uppercase());
        n += 1;
    }
}

/// `FormatIGCTaskTurnPoint` mit `dest` von `dest_size` Bytes (Aufrufer: 64).
pub fn format_igc_task_turn_point(dest_size: usize, location: &GeoPoint, name: &[u8]) -> Vec<u8> {
    let mut out = vec![b'C'];
    format_igc_location(&mut out, location);
    assert!(out.len() < dest_size);
    let room = dest_size - out.len() - 1;
    copy_ascii_upper(&mut out, room, cstr(name));
    out
}
