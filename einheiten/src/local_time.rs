// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/LocalTimeFormatter.cpp
use crate::time_fmt::format_signed_time_hhmm;
use basis_core::time::local_time::time_local;
use basis_core::time::{RoughTimeDelta, TimeStamp};

/// FormatLocalTimeHHMM(buffer, time, utc_offset) = FormatTimeHHMM(TimeLocal(...)), also Cast<seconds>
pub fn format_local_time_hhmm(time: TimeStamp, utc_offset: RoughTimeDelta) -> Vec<u8> {
    format_signed_time_hhmm(time_local(time, utc_offset).cast_seconds())
}
