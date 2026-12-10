// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Time.cpp.
use crate::data::{InfoBoxData, fmt_i};
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use einheiten::local_time::format_local_time_hhmm;

fn two(v: i64) -> Vec<u8> {
    fmt_i(2, v)
}

/// UpdateInfoBoxTimeLocal
pub fn update_time_local(data: &mut InfoBoxData, basic: &MoreData, settings: &ComputerSettings) {
    if !basic.time_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.value.assign(&format_local_time_hhmm(basic.time, settings.utc_offset));
    data.fmt_comment(&two(basic.date_time_utc.time.second as i64));
}

/// UpdateInfoBoxTimeUTC
pub fn update_time_utc(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.time_available.is_valid() {
        data.set_invalid();
        return;
    }
    let t = basic.date_time_utc.time;
    let mut s = two(t.hour as i64);
    s.push(b':');
    s.extend_from_slice(&two(t.minute as i64));
    data.fmt_value(&s);
    data.fmt_comment(&two(t.second as i64));
}

/// UpdateInfoBoxTimeFlight
pub fn update_time_flight(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if calc.flight.flight_time <= 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines(calc.flight.flight_time as i64);
}
