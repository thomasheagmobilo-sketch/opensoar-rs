// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReaderBase.cpp: `Parse` liest Zeile für Zeile und ruft `ParseLine` (Rückgabe ignoriert)

use crate::buffered_reader::BufferedReader;
use crate::bytes::cstr;
use crate::string_converter::ConvertError;
use engine_trace_wp::waypoint::Waypoints;

pub trait WaypointLineParser {
    /// `line` ist die C-Zeichenkette (bis zum ersten NUL)
    fn parse_line(&mut self, line: &[u8], waypoints: &mut Waypoints) -> Result<bool, ConvertError>;
}

/// WaypointReaderBase::Parse
pub fn parse<P: WaypointLineParser + ?Sized>(
    parser: &mut P,
    waypoints: &mut Waypoints,
    reader: &mut BufferedReader,
) -> Result<(), ConvertError> {
    while let Some(line) = reader.read_line() {
        parser.parse_line(cstr(&line), waypoints)?;
    }
    Ok(())
}
