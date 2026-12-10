// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/FlightLogger.hpp + FlightLogger.cpp: Start und Landung in ein Flugbuch schreiben.
//!
//! Weggelassen: `LogError` bei Schreibfehlern (nur Protokolldatei); der Fehler wird wie im
//! Original verschluckt. `GlueFlightLogger` (Blackboard-Listener) ist nicht übersetzt.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use basis_core::TimeStamp;
use basis_core::time::BrokenDateTime;
use nmea::info::NmeaInfo;

/// Der von `Tick` benutzte Ausschnitt aus `DerivedInfo::flight` (`FlyingState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlightFlags {
    pub flying: bool,
    pub on_ground: bool,
}

pub struct FlightLogger {
    path: PathBuf,
    last_time: TimeStamp,
    seen_on_ground: bool,
    seen_flying: bool,
    start_time: BrokenDateTime,
    landing_time: BrokenDateTime,
}

impl FlightLogger {
    pub fn new() -> Self {
        let mut s = Self {
            path: PathBuf::new(),
            last_time: TimeStamp::undefined(),
            seen_on_ground: false,
            seen_flying: false,
            start_time: BrokenDateTime::invalid(),
            landing_time: BrokenDateTime::invalid(),
        };
        s.reset();
        s
    }

    pub fn set_path(&mut self, path: PathBuf) {
        self.path = path;
    }

    pub fn reset(&mut self) {
        self.last_time = TimeStamp::undefined();
        self.seen_on_ground = false;
        self.seen_flying = false;
        self.start_time = BrokenDateTime::invalid();
        self.landing_time = BrokenDateTime::invalid();
    }

    fn log_event(&self, date_time: &BrokenDateTime, kind: &str) {
        let line = format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02} {}\n",
            date_time.date.year as u32,
            date_time.date.month as u32,
            date_time.date.day as u32,
            date_time.time.hour as u32,
            date_time.time.minute as u32,
            date_time.time.second as u32,
            kind
        );
        // APPEND_OR_CREATE; Fehler werden verschluckt (LogError im Original)
        if let Ok(mut f) = OpenOptions::new().append(true).create(true).open(&self.path) {
            let _ = f.write_all(line.as_bytes());
        }
    }

    fn tick_internal(&mut self, basic: &NmeaInfo, flight: FlightFlags) {
        if self.seen_on_ground && flight.flying {
            /* store preliminary start time */
            self.start_time = basic.date_time_utc;

            if !flight.on_ground {
                /* start was confirmed (not on ground anymore): log it */
                self.seen_on_ground = false;
                let t = self.start_time;
                self.log_event(&t, "start");
                self.start_time = BrokenDateTime::invalid();
            }
        }

        if self.seen_flying && flight.on_ground {
            /* store preliminary landing time */
            self.landing_time = basic.date_time_utc;

            if !flight.flying {
                /* landing was confirmed (not on ground anymore): log it */
                self.seen_flying = false;
                let t = self.landing_time;
                self.log_event(&t, "landing");
                self.landing_time = BrokenDateTime::invalid();
            }
        }

        if flight.flying && !flight.on_ground {
            self.seen_flying = true;
        }

        if !flight.flying && flight.on_ground {
            self.seen_on_ground = true;
        }
    }

    pub fn tick(&mut self, basic: &NmeaInfo, flight: FlightFlags) {
        if basic.gps.replay || basic.gps.simulator {
            return;
        }

        if !basic.time_available.is_valid() || !basic.date_time_utc.is_date_plausible() {
            /* can't work without these */
            return;
        }

        if self.last_time.is_defined() {
            let time_delta = basic.time - self.last_time;
            #[allow(clippy::manual_range_contains)] // NaN muss wie im Original false ergeben
            let jump = time_delta < 0.0 || time_delta > 300.0;
            if jump {
                /* reset on time warp (positive or negative) */
                self.reset();
            } else if time_delta < 0.5 {
                /* not enough time has passed since the last call: ignore this
                   GPS fix, don't update last_time, just return */
                return;
            } else {
                self.tick_internal(basic, flight);
            }
        }

        self.last_time = basic.time;
    }
}

impl Default for FlightLogger {
    fn default() -> Self {
        Self::new()
    }
}
