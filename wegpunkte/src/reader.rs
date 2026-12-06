// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointReader.cpp (ReadWaypointFile über einen BufferedReader) und WaypointFileType.cpp

use crate::buffered_reader::{BufferedReader, ByteSource};
use crate::file_reader::FileReader;
use crate::io_error::IoError;
use crate::progress_reader::{ProgressListener, ProgressReader};
use crate::zzip::{ZipArchive, ZipReader};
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
    /// Lesefehler der Quelle (std::system_error / std::runtime_error)
    Io(IoError),
}

impl ReadError {
    /// Ausnahmeart und Meldung wie im Original (alle übrigen sind `std::runtime_error`)
    pub fn to_io_error(&self) -> IoError {
        match self {
            ReadError::Unrecognised => IoError::runtime(b"Unrecognised waypoint file"),
            ReadError::Parse(ParseError::Csv(e)) => IoError::runtime(e.0.as_bytes()),
            ReadError::Parse(ParseError::Convert(e)) => IoError::runtime(e.0.as_bytes()),
            ReadError::Convert(e) => IoError::runtime(e.0.as_bytes()),
            ReadError::Io(e) => e.clone(),
        }
    }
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
    let r: Result<(), ReadError> = (|| {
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
    })();
    match reader.take_error() {
        Some(e) => Err(ReadError::Io(e)),
        None => r,
    }
}

/// ReadWaypointFile(Reader &, type, total_size, ...): ProgressReader (Bereich 1024) vor dem BufferedReader
pub fn read_waypoint_source(
    src: &mut dyn ByteSource,
    total_size: u64,
    file_type: WaypointFileType,
    waypoints: &mut Waypoints,
    factory: WaypointFactory,
    listener: &mut dyn ProgressListener,
) -> Result<(), ReadError> {
    let mut pr = ProgressReader::new(src, total_size, listener);
    let mut br = BufferedReader::new(&mut pr);
    read_waypoint_file(&mut br, file_type, waypoints, factory)
}

/// ReadWaypointFile(Path, type, ...)
pub fn read_waypoint_file_path_type(
    path: &[u8],
    file_type: WaypointFileType,
    waypoints: &mut Waypoints,
    factory: WaypointFactory,
    listener: &mut dyn ProgressListener,
) -> Result<(), ReadError> {
    let mut fr = FileReader::open(path).map_err(ReadError::Io)?;
    let size = fr.get_size();
    read_waypoint_source(&mut fr, size, file_type, waypoints, factory, listener)
}

/// DetermineWaypointFileType(Path): bei ".wpt" ein einziges Read von bis zu 4096 Bytes
pub fn determine_waypoint_file_type_path(path: &[u8]) -> WaypointFileType {
    determine_waypoint_file_type(path, || {
        let mut fr = FileReader::open(path).ok()?;
        let mut buf = vec![0u8; 4096];
        let n = fr.read(&mut buf);
        if fr.take_error().is_some() {
            return None;
        }
        buf.truncate(n);
        Some(buf)
    })
}

/// ReadWaypointFile(Path, ...): Dateiart aus Endung/Inhalt
pub fn read_waypoint_file_path(
    path: &[u8],
    waypoints: &mut Waypoints,
    factory: WaypointFactory,
    listener: &mut dyn ProgressListener,
) -> Result<(), ReadError> {
    let t = determine_waypoint_file_type_path(path);
    read_waypoint_file_path_type(path, t, waypoints, factory, listener)
}

/// ReadWaypointFile(zzip_dir *, path, type, ...)
pub fn read_waypoint_file_zip(
    archive: &ZipArchive,
    path: &[u8],
    file_type: WaypointFileType,
    waypoints: &mut Waypoints,
    factory: WaypointFactory,
    listener: &mut dyn ProgressListener,
) -> Result<(), ReadError> {
    let mut zr = ZipReader::new(archive, path).map_err(ReadError::Io)?;
    let size = zr.get_size();
    read_waypoint_source(&mut zr, size, file_type, waypoints, factory, listener)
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
