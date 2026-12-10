// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/IGCFilenameFormatter.cpp
use crate::cfmt::{Arg, sprintf};
use basis_core::time::BrokenDate;

fn num_to_igc_char(num: u32) -> u8 {
    assert!(num <= 35);
    if num < 10 {
        b'1'.wrapping_add(num.wrapping_sub(1) as u8)
    } else {
        b'A' + (num - 10) as u8
    }
}

pub fn format_igc_filename(date: &BrokenDate, manufacturer: u8, logger_id: &[u8], flight_number: u32) -> Vec<u8> {
    assert!(logger_id.len() == 3);
    let cyear = num_to_igc_char(date.year as u32 % 10);
    let cmonth = num_to_igc_char(date.month as u32);
    let cday = num_to_igc_char(date.day as u32);
    let cflight = num_to_igc_char(flight_number);
    sprintf(
        "%c%c%c%c%s%c.igc",
        &[Arg::c(cyear), Arg::c(cmonth), Arg::c(cday), Arg::c(manufacturer), Arg::s(logger_id), Arg::c(cflight)],
    )
}

pub fn format_igc_filename_long(date: &BrokenDate, manufacturer: &[u8], logger_id: &[u8], flight_number: u32) -> Vec<u8> {
    assert!(manufacturer.len() == 3);
    assert!(logger_id.len() == 3);
    sprintf(
        "%04u-%02u-%02u-%s-%s-%02u.igc",
        &[
            Arg::u(date.year as u64),
            Arg::u(date.month as u64),
            Arg::u(date.day as u64),
            Arg::s(manufacturer),
            Arg::s(logger_id),
            Arg::u(flight_number as u64),
        ],
    )
}
