// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/Units.cpp und Formatter/UserUnits.cpp, soweit der NOAAFormatter sie braucht.
//! Welle k6: die Umsetzung liegt jetzt vollständig im Crate `einheiten` (printf-Nachbau `cfmt`,
//! Differenzmodul k6_units/k6_format); diese Datei reicht die früher hier liegenden Namen nur durch,
//! damit weather_core, der NOAAFormatter und drv_weather unverändert bleiben (Differenzmodul weather bleibt SUMME 0).

pub use einheiten::units_fmt::{format_distance, format_distance_smart, format_pressure, format_speed, format_temperature};
pub use einheiten::user_units::{
    format_user_distance_smart, format_user_pressure, format_user_temperature, format_user_wind_speed,
};
