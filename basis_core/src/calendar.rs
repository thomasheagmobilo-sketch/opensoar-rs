// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::{BrokenDateTime, TimeStamp};
use std::time::{SystemTime, UNIX_EPOCH};

#[allow(clippy::manual_is_multiple_of)] // bitgleich zu C++: Ganzzahlausdruck wie Original
pub const fn is_leap_year(y: u32) -> bool {
    (y % 4) == 0 && ((y % 100) != 0 || (y % 400) == 0)
}

pub const fn days_in_february(year: u32) -> u32 {
    if is_leap_year(year) { 29 } else { 28 }
}

pub const fn days_in_month(month: u32, year: u32) -> u32 {
    if month == 4 || month == 6 || month == 9 || month == 11 {
        30
    } else if month != 2 {
        31
    } else {
        days_in_february(year)
    }
}

pub const fn days_in_year(year: u32) -> u32 {
    if is_leap_year(year) { 366 } else { 365 }
}

pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + if m <= 2 { 1 } else { 0 }, m, d)
}

pub fn day_of_week(days_since_epoch: i64) -> i64 {
    (days_since_epoch + 4).rem_euclid(7)
}

pub trait SystemClock {
    fn now_unix() -> i64;
}

pub struct RealSystemClock;

impl SystemClock for RealSystemClock {
    fn now_unix() -> i64 {
        unix_from_system_time(SystemTime::now())
    }
}

pub fn unix_from_system_time(t: SystemTime) -> i64 {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    }
}

pub fn unix_to_broken(t: i64) -> BrokenDateTime {
    let days = t.div_euclid(86400);
    let sod = t.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    BrokenDateTime::from_parts(
        y as u16,
        m as u8,
        d as u8,
        (sod / 3600) as u8,
        ((sod % 3600) / 60) as u8,
        (sod % 60) as u8,
        day_of_week(days) as i8,
    )
}

pub fn broken_to_unix(dt: &BrokenDateTime) -> i64 {
    // w32: timegm() normalisiert Monate außerhalb 1..12 in das Jahr (Geräte liefern ungeprüfte Datumsfelder);
    // days_from_civil allein rechnet nur für 0..14 wie timegm.
    let m0 = dt.date.month as i64 - 1;
    let days = days_from_civil(dt.date.year as i64 + m0.div_euclid(12), m0.rem_euclid(12) + 1, dt.date.day as i64);
    days * 86400 + dt.time.hour as i64 * 3600 + dt.time.minute as i64 * 60 + dt.time.second as i64
}

pub fn now_utc<C: SystemClock>() -> BrokenDateTime {
    unix_to_broken(C::now_unix())
}

pub fn now_local<C: SystemClock>(utc_offset_seconds: i64) -> BrokenDateTime {
    unix_to_broken(C::now_unix() + utc_offset_seconds)
}

pub fn stamp_from_unix(t: i64) -> TimeStamp {
    TimeStamp::new(t as f64)
}
