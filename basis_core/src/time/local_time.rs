// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::time::{RoughTimeDelta, TimeStamp};

pub fn time_local(time: TimeStamp, utc_offset: RoughTimeDelta) -> TimeStamp {
    let mut result = TimeStamp::new(time.value + utc_offset.as_seconds() as f64);
    if result.value < 0.0 {
        result.value += 24.0 * 3600.0;
    }
    result
}
