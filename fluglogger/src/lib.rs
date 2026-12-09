#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `src/Logger` (ohne UI, Threads, Mutex/Blackboard) und
//! `Formatter/IGCFilenameFormatter`. GRecord, IGCWriter und LoggerEPE kommen aus dem Crate `igc`.

pub mod external_logger;
pub mod f_record;
pub mod flight_logger;
pub mod flight_parser;
pub mod igc_filename;
pub mod logger;
pub mod logger_impl;
pub mod nmea_logger;
pub mod ring_buffer;
pub mod settings;
