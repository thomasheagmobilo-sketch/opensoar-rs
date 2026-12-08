// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profil-Schlüssel der Wegpunkt-Glue und io/ConfiguredFile.cpp, io/MapFile.cpp.

use crate::file_reader::FileReader;
use crate::io_error::IoError;
use crate::zzip::{ZipArchive, ZipReader};
use profile_core::ProfileMap;

pub const KEY_HOME_WAYPOINT: &[u8] = b"HomeWaypoint";
pub const KEY_HOME_LOCATION: &[u8] = b"HomeLocation";
pub const KEY_TEAMCODE_REF_WAYPOINT: &[u8] = b"TeamcodeRefWaypoint";
pub const KEY_WAYPOINT_FILE: &[u8] = b"WPFile";
pub const KEY_ADDITIONAL_WAYPOINT_FILE: &[u8] = b"AdditionalWPFile";
pub const KEY_WATCHED_WAYPOINT_FILE: &[u8] = b"WatchedWPFile";
pub const KEY_MAP_FILE: &[u8] = b"MapFile";

/// OpenConfiguredFile: Ok(None) ohne Pfad im Profil
pub fn open_configured_file(profile: &ProfileMap, key: &[u8]) -> Result<Option<FileReader>, IoError> {
    match profile.get_path(key) {
        None => Ok(None),
        Some(p) => FileReader::open(&p).map(Some),
    }
}

/// OpenMapFile: Ok(None) ohne Pfad im Profil
pub fn open_map_file(profile: &ProfileMap) -> Result<Option<ZipArchive>, IoError> {
    match profile.get_path(KEY_MAP_FILE) {
        None => Ok(None),
        Some(p) => ZipArchive::open(&p).map(Some),
    }
}

/// OpenInMapFile: öffnet Archiv und Eintrag und ruft `f` mit dem Leser auf
pub fn open_in_map_file<R>(
    profile: &ProfileMap,
    filename: &[u8],
    f: impl FnOnce(&mut ZipReader) -> R,
) -> Result<Option<R>, IoError> {
    let Some(archive) = open_map_file(profile)? else {
        return Ok(None);
    };
    let mut r = ZipReader::new(&archive, filename)?;
    Ok(Some(f(&mut r)))
}
