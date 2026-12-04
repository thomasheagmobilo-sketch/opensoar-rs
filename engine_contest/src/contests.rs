// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Solvers/Contests.hpp / Contests.cpp

use crate::settings::Contest;

static CONTEST_TO_STRING: [&str; 16] = [
    "OLC Sprint",
    "OLC FAI",
    "OLC Classic",
    "OLC League",
    "OLC Plus",
    "XContest",
    "DHV-XC",
    "SIS-AT",
    "FFVV NetCoupe",
    "DMSt",
    "WeGlide FREE",
    "WeGlide Distance",
    "WeGlide FAI",
    "WeGlide O&R",
    "Charron",
    "None",
];

/// ContestToString: im Original nullptr für Werte außerhalb der Tabelle (hier unerreichbar, da enum)
pub fn contest_to_string(contest: Contest) -> Option<&'static str> {
    contest_index_to_string(contest as u32)
}

/// Wie ContestToString über die rohe Nummer (unsigned i = (unsigned)contest)
pub fn contest_index_to_string(i: u32) -> Option<&'static str> {
    CONTEST_TO_STRING.get(i as usize).copied()
}
