#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Crate `wiedergabe`: Übersetzung von `src/Replay` (AbstractReplay, IgcReplay, NmeaReplay, DemoReplay,
//! DemoReplayGlue, AircraftSim, TaskAutoPilot, TaskAccessor, CatmullRomInterpolator, Replay).
//!
//! NICHT übersetzt (Oberfläche, Threads, Zeitgeber): `UI::Timer` samt `OnTimer` (Zeitplan der
//! nächsten Aktualisierung), `DeviceBlackboard`-Sperre (`mutex`), `Logger`, `ProtectedTaskManager`-Lease.
//! Die Zeit zwischen zwei `Replay::update`-Aufrufen gibt der Aufrufer als `elapsed_ns` vor
//! (`PeriodClock::ElapsedUpdate` des Originals), das Ergebnis liefert `update` als Rückgabe statt
//! über den Blackboard.

pub mod abstract_replay;
pub mod aircraft_sim;
pub mod catmull_rom;
pub mod demo_replay;
pub mod demo_replay_glue;
pub mod igc_replay;
pub mod line_reader;
pub mod nmea_replay;
pub mod replay;
pub mod task_accessor;
pub mod task_auto_pilot;
