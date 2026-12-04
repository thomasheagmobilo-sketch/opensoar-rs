// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::calendar::{SystemClock, unix_to_broken};

pub fn now() -> i64 {
    <crate::calendar::RealSystemClock as SystemClock>::now_unix()
}

pub fn time_raster(t: i64, raster: i64, offset: u16) -> i64 {
    (((t - 1) / raster) + offset as i64) * raster
}

pub fn time_str(t: i64, fmt: &str) -> String {
    let dt = unix_to_broken(t);
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('%') => out.push('%'),
            Some('Y') => out.push_str(&format!("{:04}", dt.date.year)),
            Some('y') => out.push_str(&format!("{:02}", dt.date.year % 100)),
            Some('m') => out.push_str(&format!("{:02}", dt.date.month)),
            Some('d') => out.push_str(&format!("{:02}", dt.date.day)),
            Some('H') => out.push_str(&format!("{:02}", dt.time.hour)),
            Some('M') => out.push_str(&format!("{:02}", dt.time.minute)),
            Some('S') => out.push_str(&format!("{:02}", dt.time.second)),
            Some('w') => out.push_str(&format!("{}", dt.date.day_of_week)),
            Some(other) => out.push(other),
            None => out.push('%'),
        }
    }
    out
}

pub fn str_now(fmt: &str) -> String {
    time_str(now(), fmt)
}
