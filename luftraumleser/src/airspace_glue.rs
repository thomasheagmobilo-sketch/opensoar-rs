// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Airspace/AirspaceGlue.cpp: ReadAirspace (mehrere Quellen laden, zusammenführen).
// Ohne Dateizugriff und Fortschrittsanzeige: der Aufrufer liefert die Textinhalte der drei Quellen
// (Profil AirspaceFile, AdditionalAirspaceFile, "airspace.txt" im Karten-Archiv).

use crate::airspace_parser::{ParseError, parse_airspace_file};
use basis_core::AtmosphericPressure;
use engine_airspace::airspaces::Airspaces;
use profile_core::line_reader::BufferedReader;

/// Inhalt einer Quelle.
pub enum AirspaceSource<'a> {
    /// kein Pfad im Profil bzw. keine "airspace.txt" im Archiv: die Quelle wird übersprungen
    Absent,
    /// Pfad vorhanden, Datei aber nicht lesbar (FileReader/ZipReader wirft): zählt als Fehlschlag
    Unreadable,
    /// gelesener Inhalt
    Text(&'a [u8]),
}

/// Ergebnis einer Quelle: `None` = übersprungen, `Some(Ok)` = geparst, `Some(Err(e))` = Fehler
/// (`e` ist `None` bei unlesbarer Datei).
pub type SourceOutcome = Option<Result<(), Option<ParseError>>>;

/// ParseAirspaceFile(Airspaces &, Path, OperationEnvironment &): true bei Erfolg.
fn parse_source(airspaces: &mut Airspaces, src: &AirspaceSource) -> SourceOutcome {
    match src {
        AirspaceSource::Absent => None,
        AirspaceSource::Unreadable => Some(Err(None)),
        AirspaceSource::Text(bytes) => {
            let mut reader = BufferedReader::new(bytes);
            Some(parse_airspace_file(airspaces, &mut reader).map_err(Some))
        }
    }
}

/// ReadAirspace: liest die Quellen in der gegebenen Reihenfolge; bei mindestens einem Erfolg
/// Optimise() und SetFlightLevels(press), sonst Clear(). Rückgabe: `airspace_ok` und je Quelle
/// das Ergebnis.
pub fn read_airspace(
    airspaces: &mut Airspaces,
    press: AtmosphericPressure,
    sources: &[AirspaceSource],
) -> (bool, Vec<SourceOutcome>) {
    let mut airspace_ok = false;
    let mut outcomes = Vec::with_capacity(sources.len());
    for s in sources {
        let r = parse_source(airspaces, s);
        if let Some(Ok(())) = r {
            airspace_ok = true;
        }
        outcomes.push(r);
    }
    if airspace_ok {
        airspaces.optimise();
        airspaces.set_flight_levels(press);
    } else {
        airspaces.clear();
    }
    (airspace_ok, outcomes)
}
