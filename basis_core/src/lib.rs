#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

pub mod calendar;
pub mod time;
pub mod units;
pub mod atmosphere;
pub mod polar;
pub mod rough;
pub mod team_code;
pub mod escape_backslash;
pub mod system_load;

pub use calendar::{days_from_civil, days_in_month, days_in_year, days_in_february, is_leap_year};
pub use time::{
    BrokenDate, BrokenDateTime, BrokenTime, DeltaTime, GpsClock, PeriodClock, ReplayClock,
    RoughTime, RoughTimeDelta, RoughTimeSpan, SteadyClock, TimeStamp, TimeoutClock, WrapClock,
};
pub use units::{Unit, UnitGroup, UnitSetting};
pub use atmosphere::{AtmosphericPressure, Temperature};
pub use polar::{PolarCoefficients, PolarInfo, PolarPoint, PolarShape};
pub use geo_core::AltitudeReference;
pub use team_code::TeamCode;
pub use rough::{RoughAltitude, RoughAngle, RoughDistance, RoughSpeed, RoughVSpeed};
