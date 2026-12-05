// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Settings.hpp / Settings.cpp

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[allow(non_camel_case_types)] // Namen 1:1 zu C++-Enum
pub enum Contest {
    OLC_SPRINT = 0,
    OLC_FAI,
    OLC_CLASSIC,
    OLC_LEAGUE,
    OLC_PLUS,
    XCONTEST,
    DHV_XC,
    SIS_AT,
    NET_COUPE,
    DMST,
    WEGLIDE_FREE,
    WEGLIDE_DISTANCE,
    WEGLIDE_FAI,
    WEGLIDE_OR,
    CHARRON,
    NONE,
}

impl Contest {
    /// Umkehrung der Enum-Nummer (für den Treiber); Werte >= 16 gibt es nicht
    pub fn from_index(i: u32) -> Option<Contest> {
        use Contest::*;
        Some(match i {
            0 => OLC_SPRINT,
            1 => OLC_FAI,
            2 => OLC_CLASSIC,
            3 => OLC_LEAGUE,
            4 => OLC_PLUS,
            5 => XCONTEST,
            6 => DHV_XC,
            7 => SIS_AT,
            8 => NET_COUPE,
            9 => DMST,
            10 => WEGLIDE_FREE,
            11 => WEGLIDE_DISTANCE,
            12 => WEGLIDE_FAI,
            13 => WEGLIDE_OR,
            14 => CHARRON,
            15 => NONE,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContestSettings {
    /// Whether to do online contest optimisation
    pub enable: bool,
    /// For the contest score, predict that the aircraft will reach the next turn point?
    pub predict: bool,
    /// Rule set to scan for in contest
    pub contest: Contest,
    /// Handicap factor
    pub handicap: u32,
}

impl ContestSettings {
    /// Im Original ein trivialer Typ ohne Konstruktor; hier mit den Werten von SetDefaults
    pub fn new() -> Self {
        let mut s = Self { enable: false, predict: false, contest: Contest::NONE, handicap: 0 };
        s.set_defaults();
        s
    }

    pub fn set_defaults(&mut self) {
        self.enable = true;
        self.predict = false;
        self.contest = Contest::WEGLIDE_FREE;
        self.handicap = 100;
    }
}

impl Default for ContestSettings {
    fn default() -> Self {
        Self::new()
    }
}
