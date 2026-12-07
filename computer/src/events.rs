// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Aufgezeichnete Ereignisse statt Seiteneffekten: im Original rufen die Rechner
//! `Message::AddMessage`, `InputEvents::processGlideComputer` (GCE_*) und den `Logger`
//! (LogStartEvent/LogPoint) auf. Hier landen diese Aufrufe in einer Liste, die der
//! Differenztest gegen die C++-Attrappen vergleicht.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gce {
    FlightmodeFinalglideAbove,
    FlightmodeFinalglideBelow,
    FlightmodeFinalglideTerrain,
    LandableUnreachable,
    AirspaceNear,
    AirspaceEnter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Message::AddMessage(_("..."))
    Message(&'static str),
    /// InputEvents::processGlideComputer(GCE_*)
    Gce(Gce),
    /// Logger::LogStartEvent
    LogStart,
    /// Logger::LogPoint
    LogPoint,
}

pub const MSG_AAT_TIME: &str = "Expect early task arrival";
pub const MSG_SUNSET: &str = "Expect arrival past sunset";
pub const MSG_WIND: &str = "Significant wind change";

impl Event {
    /// Zahlencode wie im C++-Treiber (vergleich/ref/k11_stub).
    pub fn code(&self) -> u32 {
        match self {
            Event::Message(m) => match *m {
                MSG_AAT_TIME => 1,
                MSG_SUNSET => 2,
                _ => 3,
            },
            Event::Gce(g) => match g {
                Gce::FlightmodeFinalglideAbove => 10,
                Gce::FlightmodeFinalglideBelow => 11,
                Gce::FlightmodeFinalglideTerrain => 12,
                Gce::LandableUnreachable => 13,
                Gce::AirspaceNear => 14,
                Gce::AirspaceEnter => 15,
            },
            Event::LogStart => 20,
            Event::LogPoint => 21,
        }
    }
}
