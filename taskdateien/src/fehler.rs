// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Ausnahmearten des Originals, die die Task-Leser an den Aufrufer geben.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fehler {
    /// `boost::system::system_error` aus dem JSON-Parser (`Json::Parse`)
    JsonParse,
    /// `boost::system::system_error` aus `value::as_object()` & Co. (falsche Wertart)
    Wertart,
    /// `std::out_of_range` aus `object::at()` (Schluessel fehlt)
    SchluesselFehlt,
    /// `std::invalid_argument{Text}`
    UngueltigesArgument(String),
    /// `std::runtime_error{Text}`
    Laufzeit(String),
}

impl Fehler {
    pub fn ungueltig(t: &str) -> Self {
        Fehler::UngueltigesArgument(t.to_string())
    }
}
