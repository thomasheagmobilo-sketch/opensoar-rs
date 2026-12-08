// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Aufgezeichnete Ereignisse statt Seiteneffekten: im Original rufen die Rechner
//! `Message::AddMessage`, `InputEvents::processGlideComputer` (GCE_*) und den `Logger`
//! (LogStartEvent/LogPoint) auf. Hier landen diese Aufrufe in einer Liste, die der
//! Differenztest gegen die C++-Attrappen vergleicht.

use crate::settings::ComputerSettings;
use crate::state::{DerivedInfo, MoreData};
use nmea::validity::Validity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gce {
    FlightmodeFinalglideAbove,
    FlightmodeFinalglideBelow,
    FlightmodeFinalglideTerrain,
    LandableUnreachable,
    AirspaceNear,
    AirspaceEnter,
    ArmReady,
    TaskNextWaypoint,
    TaskStart,
    TaskFinish,
    Takeoff,
    Landing,
    FlightmodeClimb,
    FlightmodeCruise,
    FlightmodeFinalglide,
    FlarmTraffic,
    FlarmNoTraffic,
    FlarmNewTraffic,
    TeamPosReached,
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
                Gce::ArmReady => 16,
                Gce::TaskNextWaypoint => 17,
                Gce::TaskStart => 18,
                Gce::TaskFinish => 19,
                Gce::Takeoff => 30,
                Gce::Landing => 31,
                Gce::FlightmodeClimb => 32,
                Gce::FlightmodeCruise => 33,
                Gce::FlightmodeFinalglide => 34,
                Gce::FlarmTraffic => 35,
                Gce::FlarmNoTraffic => 36,
                Gce::FlarmNewTraffic => 37,
                Gce::TeamPosReached => 38,
            },
            Event::LogStart => 20,
            Event::LogPoint => 21,
        }
    }
}

/// `GlideComputerEvents` (Computer/Events.cpp): hoert im Original auf die Live-Blackboard-Aenderungen
/// und erzeugt GCE-Ereignisse (Start/Landung, Steigen/Gleiten, FLARM-Verkehr, Teamflug, Endanflug).
#[derive(Clone, Debug)]
pub struct GlideComputerEvents {
    enable_team: bool,
    last_teammate_in_sector: bool,
    last_flying: bool,
    last_circling: bool,
    last_final_glide: bool,
    last_traffic: u32,
    last_new_traffic: Validity,
}

impl Default for GlideComputerEvents {
    fn default() -> Self {
        Self::new()
    }
}

impl GlideComputerEvents {
    /// Konstruktor des Originals setzt nur `enable_team = false`; `Reset()` setzt den Rest
    pub fn new() -> Self {
        let mut e = Self {
            enable_team: false,
            last_teammate_in_sector: false,
            last_flying: false,
            last_circling: false,
            last_final_glide: false,
            last_traffic: 0,
            last_new_traffic: Validity::default(),
        };
        e.reset();
        e
    }

    pub fn reset(&mut self) {
        self.last_flying = false;
        self.last_circling = false;
        self.last_final_glide = false;
        self.last_traffic = 0;
        self.last_new_traffic.clear();
        self.last_teammate_in_sector = false;
    }

    pub fn on_calculated_update(&mut self, basic: &MoreData, calculated: &DerivedInfo, events: &mut Vec<Event>) {
        /* check for take-off and landing */
        if calculated.flight.flying != self.last_flying {
            self.last_flying = calculated.flight.flying;
            events.push(Event::Gce(if calculated.flight.flying { Gce::Takeoff } else { Gce::Landing }));
        }

        /* check the climb state */
        if calculated.circling_info.circling != self.last_circling {
            self.last_circling = calculated.circling_info.circling;
            events.push(Event::Gce(if calculated.circling_info.circling { Gce::FlightmodeClimb } else { Gce::FlightmodeCruise }));
        }

        /* check for new traffic */
        let flarm = &basic.flarm;
        if flarm.status.available.is_valid() {
            if flarm.status.rx > 0 && self.last_traffic == 0 {
                // traffic has appeared..
                events.push(Event::Gce(Gce::FlarmTraffic));
            } else if flarm.status.rx == 0 && self.last_traffic > 0 {
                // traffic has disappeared..
                events.push(Event::Gce(Gce::FlarmNoTraffic));
            }
            self.last_traffic = flarm.status.rx as u32;

            if flarm.traffic.new_traffic.modified(&self.last_new_traffic) {
                // new traffic has appeared
                self.last_new_traffic = flarm.traffic.new_traffic;
                events.push(Event::Gce(Gce::FlarmNewTraffic));
            }
        } else {
            self.last_traffic = 0;
        }

        /* check team mate */
        if self.enable_team {
            // Hysteresis for GlideComputerEvent
            // If (closer than 100m to the teammates last position and "event" not reset)
            if calculated.team.teammate_vector.distance < 100.0 && !self.last_teammate_in_sector {
                self.last_teammate_in_sector = true;
                // Raise GCE_TEAM_POS_REACHED event
                events.push(Event::Gce(Gce::TeamPosReached));
            } else if calculated.team.teammate_vector.distance > 300.0 {
                // Reset "event" when distance is greater than 300m again
                self.last_teammate_in_sector = false;
            }
        }

        /* check for final glide */
        let final_glide = calculated.task_stats.flight_mode_final_glide;
        if final_glide != self.last_final_glide {
            self.last_final_glide = final_glide;
            events.push(Event::Gce(if final_glide { Gce::FlightmodeFinalglide } else { Gce::FlightmodeCruise }));
        }
    }

    pub fn on_computer_settings_update(&mut self, settings: &ComputerSettings) {
        self.enable_team = settings.team_code.team_flarm_id != 0 || settings.team_code.team_code.is_defined();
    }
}

#[cfg(test)]
mod tests_k15 {
    use super::*;

    #[test]
    fn default_ist_new_und_codes() {
        let _ = GlideComputerEvents::default();
        // Zahlencodes aller Ereignisse (Spiegel der C++-Attrappe vergleich/k13_common.hpp)
        let tab = [
            (Event::Gce(Gce::FlightmodeFinalglideAbove), 10),
            (Event::Gce(Gce::FlightmodeFinalglideBelow), 11),
            (Event::Gce(Gce::FlightmodeFinalglideTerrain), 12),
            (Event::Gce(Gce::LandableUnreachable), 13),
            (Event::Gce(Gce::AirspaceNear), 14),
            (Event::Gce(Gce::AirspaceEnter), 15),
            (Event::Gce(Gce::ArmReady), 16),
            (Event::Gce(Gce::TaskNextWaypoint), 17),
            (Event::Gce(Gce::TaskStart), 18),
            (Event::Gce(Gce::TaskFinish), 19),
            (Event::LogStart, 20),
            (Event::LogPoint, 21),
            (Event::Gce(Gce::Takeoff), 30),
            (Event::Gce(Gce::Landing), 31),
            (Event::Gce(Gce::FlightmodeClimb), 32),
            (Event::Gce(Gce::FlightmodeCruise), 33),
            (Event::Gce(Gce::FlightmodeFinalglide), 34),
            (Event::Gce(Gce::FlarmTraffic), 35),
            (Event::Gce(Gce::FlarmNoTraffic), 36),
            (Event::Gce(Gce::FlarmNewTraffic), 37),
            (Event::Gce(Gce::TeamPosReached), 38),
            (Event::Message(MSG_AAT_TIME), 1),
            (Event::Message(MSG_SUNSET), 2),
            (Event::Message(MSG_WIND), 3),
        ];
        for (e, c) in tab {
            assert_eq!(e.code(), c);
        }
    }
}
