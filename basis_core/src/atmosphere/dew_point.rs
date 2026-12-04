// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::atmosphere::Temperature;

pub fn calculate_dew_point(temperature: Temperature, humidity_percent: f64) -> Temperature {
    let c = temperature.to_celsius();
    let log_ex = 7.5 * c / (237.3 + c) + (humidity_percent.log10() - 2.0);
    Temperature::from_celsius(log_ex * 237.3 / (7.5 - log_ex))
}
