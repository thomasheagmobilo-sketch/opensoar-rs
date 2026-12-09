// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/Settings.hpp + Settings.cpp.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoLogger {
    On,
    StartOnly,
    Off,
}

#[derive(Clone, Debug)]
pub struct LoggerSettings {
    pub enable_flight_logger: bool,
    pub enable_nmea_logger: bool,
    pub time_step_cruise: u32,
    pub time_step_circling: u32,
    pub auto_logger: AutoLogger,
    /// StaticString<32>, Rohbytes ohne NUL
    pub logger_id: Vec<u8>,
    /// StaticString<64>
    pub pilot_name: Vec<u8>,
    /// StaticString<64>
    pub copilot_name: Vec<u8>,
    pub crew_mass_template: u32,
}

impl LoggerSettings {
    /// Entspricht dem nullinitialisierten C++-Objekt vor `SetDefaults()`.
    pub fn zeroed() -> Self {
        Self {
            enable_flight_logger: false,
            enable_nmea_logger: false,
            time_step_cruise: 0,
            time_step_circling: 0,
            auto_logger: AutoLogger::On,
            logger_id: vec![],
            pilot_name: vec![],
            copilot_name: vec![],
            crew_mass_template: 0,
        }
    }

    pub fn set_defaults(&mut self) {
        self.time_step_cruise = 5;
        self.time_step_circling = 1;
        self.auto_logger = AutoLogger::On;
        self.logger_id.clear();
        self.pilot_name.clear();
        self.copilot_name.clear();
        self.crew_mass_template = 90;
        self.enable_flight_logger = false;
        self.enable_nmea_logger = false;
    }
}

impl Default for LoggerSettings {
    fn default() -> Self {
        let mut s = Self::zeroed();
        s.set_defaults();
        s
    }
}
