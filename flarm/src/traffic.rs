// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Traffic.hpp/.cpp: Zugriffsfunktionen und Typ-Texte (Datensatz selbst: nmea::flarm::FlarmTraffic).
use math_core::Angle;
use nmea::flarm::FlarmTraffic;

const AC_TYPES: [&str; 16] = [
    "Unknown",
    "Glider",
    "TowPlane",
    "Helicopter",
    "Parachute",
    "DropPlane",
    "HangGlider",
    "ParaGlider",
    "PoweredAircraft",
    "JetAircraft",
    "FlyingSaucer",
    "Balloon",
    "Airship",
    "UAV",
    "Unknown",
    "StaticObject",
];

/// GetTypeString: None = NULL (Index außerhalb der Tabelle)
pub fn type_string(type_: u8) -> Option<&'static str> {
    AC_TYPES.get(type_ as usize).copied()
}

pub fn has_alarm(t: &FlarmTraffic) -> bool {
    t.alarm_level != 0
}

pub fn has_name(t: &FlarmTraffic) -> bool {
    !t.name.is_empty()
}

pub fn bearing(t: &FlarmTraffic) -> Angle {
    Angle::from_xy(t.relative_north, t.relative_east)
}

/// IsPowered: weder GLIDER (1), HANG_GLIDER (6) noch PARA_GLIDER (7)
pub fn is_powered(t: &FlarmTraffic) -> bool {
    t.type_ != 1 && t.type_ != 6 && t.type_ != 7
}

/// IsPassive: `speed < 4` vergleicht RoughSpeed (als double) mit 4
pub fn is_passive(t: &FlarmTraffic) -> bool {
    is_powered(t) || t.speed.as_double() < 4.0
}
