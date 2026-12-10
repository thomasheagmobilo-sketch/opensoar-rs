// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/Logger.hpp + Logger.cpp ohne Mutex und ohne UI (`GUIStartLogger`, `GUIStopLogger`,
//! `GUIToggleLogger`, Meldungsfenster, `ProtectedTaskManager`).

use device_drivers::decl::Declaration;
use nmea::info::NmeaInfo;

use crate::logger_impl::{LoggerEnv, LoggerImpl};
use crate::settings::LoggerSettings;

pub struct Logger {
    logger: LoggerImpl,
}

impl Logger {
    pub fn new() -> Self {
        Self { logger: LoggerImpl::new() }
    }

    pub fn log_point(&mut self, gps_info: &NmeaInfo) {
        self.logger.log_point(gps_info);
    }

    pub fn log_start_event(&mut self, gps_info: &NmeaInfo) {
        self.logger.log_event(gps_info, b"STA");
    }

    pub fn log_finish_event(&mut self, gps_info: &NmeaInfo) {
        self.logger.log_event(gps_info, b"FIN");
    }

    pub fn log_pilot_event(&mut self, gps_info: &NmeaInfo) {
        self.logger.log_event(gps_info, b"PEV");
    }

    pub fn is_logger_active(&self) -> bool {
        self.logger.is_active()
    }

    pub fn logger_note(&mut self, text: &[u8]) {
        self.logger.logger_note(text);
    }

    pub fn clear_buffer(&mut self) {
        self.logger.clear_buffer();
    }

    /// UI-freier Teil von `GUIStartLogger`: Start nur, wenn nicht aktiv und kein Replay
    /// (`gps.replay`). `true`, wenn gestartet wurde (der Aufrufer legt sonst die Meldung an).
    pub fn start_logger(
        &mut self,
        gps_info: &NmeaInfo,
        settings: &LoggerSettings,
        env: &LoggerEnv,
        asset_number: &[u8],
        decl: &Declaration,
    ) -> bool {
        if self.is_logger_active() || gps_info.gps.replay {
            return false;
        }
        self.logger.start_logger(gps_info, settings, env, asset_number, decl);
        true
    }

    /// Zugriff auf das innere `LoggerImpl` (im Original privat; nur für die Vergleichstreiber,
    /// die `LoggerImpl::StartLogger`/`LogEvent` ohne die Wächter von `Logger` aufrufen).
    pub fn impl_mut(&mut self) -> &mut LoggerImpl {
        &mut self.logger
    }

    pub fn stop_logger(&mut self) {
        self.logger.stop_logger();
    }
}

impl Default for Logger {
    fn default() -> Self {
        Self::new()
    }
}
