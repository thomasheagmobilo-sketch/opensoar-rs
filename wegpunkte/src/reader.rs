// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReader.cpp (ReadWaypointFile über einen BufferedReader) und WaypointFileType.cpp

use crate::buffered_reader::BufferedReader;
use crate::compegps::WaypointReaderCompeGPS;
use crate::factory::WaypointFactory;
use crate::fs::WaypointReaderFS;
use crate::ozi::WaypointReaderOzi;
use crate::reader_base::{WaypointLineParser, parse};
use crate::seeyou::{ParseError, parse_see_you};
use crate::string_converter::ConvertError;
use crate::winpilot::WaypointReaderWinPilot;
use crate::zander::WaypointReaderZander;
use engine_trace_wp::waypoint::Waypoints;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WaypointFileType {
    Unknown,
    WinPilot,
    SeeYou,
    Zander,
    OziExplorer,
    Fs,
    CompeGps,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// std::runtime_error{"Unrecognised waypoint file"}
    Unrecognised,
    Parse(ParseError),
    Convert(ConvertError),
}

impl From<ParseError> for ReadError {
    fn from(e: ParseError) -> Self {
        ReadError::Parse(e)
    }
}

impl From<ConvertError> for ReadError {
    fn from(e: ConvertError) -> Self {
        ReadError::Convert(e)
    }
}

/// ReadWaypointFile(Reader &, type, ...) ohne ProgressReader (reicht nur durch)
pub fn read_waypoint_file(
    reader: &mut BufferedReader,
    file_type: WaypointFileType,
    waypoints: &mut Waypoints,
    factory: WaypointFactory,
) -> Result<(), ReadError> {
    match file_type {
        WaypointFileType::SeeYou => {
            parse_see_you(&factory, waypoints, reader)?;
        }
        WaypointFileType::WinPilot => parse(&mut WaypointReaderWinPilot::new(factory), waypoints, reader)?,
        WaypointFileType::Zander => parse(&mut WaypointReaderZander::new(factory), waypoints, reader)?,
        WaypointFileType::Fs => parse(&mut WaypointReaderFS::new(factory), waypoints, reader)?,
        WaypointFileType::OziExplorer => parse(&mut WaypointReaderOzi::new(factory), waypoints, reader)?,
        WaypointFileType::CompeGps => parse(&mut WaypointReaderCompeGPS::new(factory), waypoints, reader)?,
        WaypointFileType::Unknown => return Err(ReadError::Unrecognised),
    }
    Ok(())
}

/// Path::EndsWithIgnoreCase
fn ends_with_ignore_case(path: &[u8], suffix: &[u8]) -> bool {
    path.len() >= suffix.len() && crate::bytes::eq_ignore_case(&path[path.len() - suffix.len()..], suffix)
}

/// DetermineWaypointFileType; `head` liefert für ".wpt" die ersten bis zu 4096 Bytes der Datei
/// (None = Datei nicht lesbar -> Unknown)
pub fn determine_waypoint_file_type<F: FnOnce() -> Option<Vec<u8>>>(path: &[u8], head: F) -> WaypointFileType {
    if ends_with_ignore_case(path, b".dat") || ends_with_ignore_case(path, b".xcw") {
        return WaypointFileType::WinPilot;
    }
    if ends_with_ignore_case(path, b".cup") {
        return WaypointFileType::SeeYou;
    }
    if ends_with_ignore_case(path, b".wpz") {
        return WaypointFileType::Zander;
    }
    if ends_with_ignore_case(path, b".wpt") {
        if let Some(contents) = head() {
            if WaypointReaderFS::verify_format(&contents) {
                return WaypointFileType::Fs;
            }
            if WaypointReaderOzi::verify_format(&contents) {
                return WaypointFileType::OziExplorer;
            }
            if WaypointReaderCompeGPS::verify_format(&contents) {
                return WaypointFileType::CompeGps;
            }
        }
        return WaypointFileType::Unknown;
    }
    WaypointFileType::Unknown
}

/// Parser-Merkmal wird hier nur für die generische Fassung gebraucht
#[allow(dead_code)]
fn _assert_parser<P: WaypointLineParser>() {}
