// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project): src/Input/InputLookup.cpp
//
// Statt des Funktionszeigers (pt2Event) liefert findEvent den Index in TEXT2EVENT; der Name der
// Funktion steht in tabellen.rs. Index und Name genügen: die Ereignisfunktionen selbst sind Oberfläche.

use crate::tabellen::{TEXT2EVENT, TEXT2GCE, TEXT2NE};

/// Anzahl GCE_COUNT (InputQueue.hpp)
pub const GCE_COUNT: usize = 28;
/// NE_COUNT (InputQueue.hpp): 132, "Increased arbitrarily"; die Tabelle Text2NE hat nur 131 Einträge
pub const NE_COUNT: usize = 132;

/// findEvent(): Index in TEXT2EVENT oder None (= nullptr)
pub fn find_event(name: &[u8]) -> Option<usize> {
    TEXT2EVENT.iter().position(|(n, _)| name == n.as_bytes())
}

/// findGCE(): Index oder -1
pub fn find_gce(data: &[u8]) -> i32 {
    for (i, n) in TEXT2GCE.iter().enumerate().take(GCE_COUNT) {
        if data == n.as_bytes() {
            return i as i32;
        }
    }
    -1
}

/// findNE(): Index oder -1.
/// Das Original läuft bis NE_COUNT=132 über ein Feld mit 131 Namen und dem Abschluss nullptr: ein unbekannter
/// Name führt dort zu StringIsEqual(data, nullptr), also strcmp mit NULL = Absturz. Hier: -1 (kein Absturz).
pub fn find_ne(data: &[u8]) -> i32 {
    for (i, n) in TEXT2NE.iter().enumerate() {
        if data == n.as_bytes() {
            return i as i32;
        }
    }
    -1
}
