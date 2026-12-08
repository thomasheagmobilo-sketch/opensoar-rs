// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Logger/NMEALogger.hpp + NMEALogger.cpp (ohne Mutex).
//!
//! `DateTime::str_now("%Y%m%d-%H%M%S")` (UTC) liefert der Aufrufer als Zeichenkette in `Start`.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct NmeaLogger {
    file: Option<File>,
    enabled: bool,
}

impl NmeaLogger {
    pub fn new() -> Self {
        Self { file: None, enabled: false }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn toggle_enabled(&mut self) {
        self.enabled = !self.enabled;
    }

    /// `Start`: legt `<logs>/<stamp>.nmea` an (APPEND_OR_CREATE), falls noch keine Datei offen ist.
    fn start(&mut self, logs_path: &Path, stamp: &str) -> std::io::Result<File> {
        match self.file.take() {
            Some(f) => Ok(f),
            None => {
                let mut p = PathBuf::from(logs_path);
                p.push(format!("{stamp}.nmea"));
                OpenOptions::new().append(true).create(true).open(p)
            }
        }
    }

    /// `Log`: Zeile plus '\n'; Fehler werden verschluckt.
    pub fn log(&mut self, logs_path: &Path, stamp: &str, text: &[u8]) {
        if !self.enabled {
            return;
        }
        // MakeLocalPath("logs") legt das Verzeichnis an
        let _ = std::fs::create_dir_all(logs_path);
        let Ok(mut f) = self.start(logs_path, stamp) else {
            return;
        };
        // WriteLine: Text, dann Zeilenumbruch; schlägt der Text fehl, entfällt der Umbruch (Ausnahme, verschluckt)
        let _ = f.write_all(text).and_then(|()| f.write_all(b"\n"));
        self.file = Some(f);
    }
}

impl Default for NmeaLogger {
    fn default() -> Self {
        Self::new()
    }
}
