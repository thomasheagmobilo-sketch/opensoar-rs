// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/IGCFilenameFormatter.cpp.

use basis_core::time::BrokenDate;

/// `NumToIGCChar` (static): 0 ergibt durch den vorzeichenlosen Überlauf '0', 1..9 '1'..'9', 10..35 'A'..'Z'.
fn num_to_igc_char(num: u32) -> u8 {
    assert!(num <= 35);
    if num < 10 {
        b'1'.wrapping_add(num.wrapping_sub(1) as u8)
    } else {
        b'A' + (num - 10) as u8
    }
}

/// `FormatIGCFilename`: kurze Form `YMDXLLLF.igc`.
pub fn format_igc_filename(date: &BrokenDate, manufacturer: u8, logger_id: &[u8], flight_number: u32) -> Vec<u8> {
    assert_eq!(logger_id.len(), 3);
    let mut v = vec![
        num_to_igc_char(date.year as u32 % 10),
        num_to_igc_char(date.month as u32),
        num_to_igc_char(date.day as u32),
        manufacturer,
    ];
    v.extend_from_slice(logger_id);
    v.push(num_to_igc_char(flight_number));
    v.extend_from_slice(b".igc");
    v
}

/// `FormatIGCFilenameLong`: `2003-12-31-XYZ-987-01.igc`
pub fn format_igc_filename_long(date: &BrokenDate, manufacturer: &[u8], logger_id: &[u8], flight_number: u32) -> Vec<u8> {
    assert_eq!(manufacturer.len(), 3);
    assert_eq!(logger_id.len(), 3);
    let mut v = format!("{:04}-{:02}-{:02}-", date.year as u32, date.month as u32, date.day as u32).into_bytes();
    v.extend_from_slice(manufacturer);
    v.push(b'-');
    v.extend_from_slice(logger_id);
    v.extend_from_slice(format!("-{:02}.igc", flight_number).as_bytes());
    v
}
