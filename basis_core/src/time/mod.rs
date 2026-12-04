// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod stamp;
pub mod broken_date;
pub mod broken_time;
pub mod broken_date_time;
pub mod date_time;
pub mod delta_time;
pub mod gps_clock;
pub mod replay_clock;
pub mod period_clock;
pub mod rough_time;
pub mod local_time;
pub mod wrap_clock;

pub use stamp::{TimeStamp, fdim};
pub use broken_date::BrokenDate;
pub use broken_time::BrokenTime;
pub use broken_date_time::BrokenDateTime;
pub use delta_time::DeltaTime;
pub use gps_clock::GpsClock;
pub use replay_clock::ReplayClock;
pub use period_clock::{PeriodClock, RealSteadyClock, SteadyClock, TimeoutClock};
pub use rough_time::{RoughTime, RoughTimeDelta, RoughTimeSpan, rough_time_minus, rough_time_plus};
pub use local_time::time_local;
pub use wrap_clock::WrapClock;

/// Auflösung von std::chrono::system_clock auf der Zielplattform Android (NDK, libc++): Mikrosekunden.
/// libstdc++/glibc (Linux, Pi) zählt in Nanosekunden – dort weichen Zählwerte und Überläufe ab.
/// Belegt 30.11.2026: Android-C++-Referenz auf dem Poco F5 gegen Rust.
pub const SYSTEM_CLOCK_TICKS_PER_SEC: i64 = 1_000_000;
