// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/SaveGlue.cpp und Waypoint/WaypointGlue.cpp (LoadWaypoints).

use crate::cupwriter::{write_cup, write_cup_all};
use crate::factory::{TerrainLookup, WaypointFactory};
use crate::file_output_stream::{BufferedOutputStream, FileOutputStream, Mode};
use crate::io_error::IoError;
use crate::map_file::{
    KEY_ADDITIONAL_WAYPOINT_FILE, KEY_WATCHED_WAYPOINT_FILE, KEY_WAYPOINT_FILE, open_map_file,
};
use crate::progress_reader::ProgressListener;
use crate::reader::{
    ReadError, WaypointFileType, read_waypoint_file_path, read_waypoint_file_path_type, read_waypoint_file_zip,
};
use engine_trace_wp::waypoint::{Waypoint, WaypointOrigin, Waypoints};
use profile_core::ProfileMap;
use profile_core::local_path::local_path;

/// LogFormat / LogString / LogError
pub trait GlueLog {
    fn log_string(&mut self, msg: &[u8]);
    fn log_format(&mut self, msg: &[u8]);
    /// LogError(exception) bzw. LogError(exception, msg)
    fn log_error(&mut self, err: &IoError, msg: Option<&[u8]>);
}

/// WaypointGlue::SaveWaypoints
pub fn save_waypoints(way_points: &Waypoints, log: &mut dyn GlueLog) -> Result<(), IoError> {
    let path = local_path(b"user.cup");
    let mut file = FileOutputStream::new(&path, Mode::Create)?;
    {
        let mut writer = BufferedOutputStream::new(&mut file);
        let mut buf = Vec::new();
        write_cup_all(&mut buf, way_points, WaypointOrigin::User);
        writer.write(&buf)?;
        writer.flush()?;
    }
    file.commit()?;
    let mut m = b"Waypoint file '".to_vec();
    m.extend_from_slice(&path);
    m.extend_from_slice(b"' saved");
    log.log_format(&m);
    Ok(())
}

/// WaypointGlue::SaveWaypoint
pub fn save_waypoint(wp: &Waypoint) -> Result<(), IoError> {
    let path = local_path(b"user.cup");
    let mut file = FileOutputStream::new(&path, Mode::AppendOrCreate)?;
    {
        let mut writer = BufferedOutputStream::new(&mut file);
        let mut buf = Vec::new();
        write_cup(&mut buf, wp);
        writer.write(&buf)?;
        writer.flush()?;
    }
    file.commit()
}

fn failed(log: &mut dyn GlueLog, path: &[u8], e: &ReadError) {
    let mut m = b"Failed to read waypoint file: ".to_vec();
    m.extend_from_slice(path);
    log.log_format(&m);
    log.log_error(&e.to_io_error(), None);
}

fn load_with_type(
    waypoints: &mut Waypoints,
    path: &[u8],
    file_type: WaypointFileType,
    origin: WaypointOrigin,
    terrain: Option<&dyn TerrainLookup>,
    progress: &mut dyn ProgressListener,
    log: &mut dyn GlueLog,
) -> bool {
    match read_waypoint_file_path_type(path, file_type, waypoints, WaypointFactory::new(origin, terrain), progress) {
        Ok(()) => true,
        Err(e) => {
            failed(log, path, &e);
            false
        }
    }
}

fn load_detect(
    waypoints: &mut Waypoints,
    path: &[u8],
    origin: WaypointOrigin,
    terrain: Option<&dyn TerrainLookup>,
    progress: &mut dyn ProgressListener,
    log: &mut dyn GlueLog,
) -> bool {
    match read_waypoint_file_path(path, waypoints, WaypointFactory::new(origin, terrain), progress) {
        Ok(()) => true,
        Err(e) => {
            failed(log, path, &e);
            false
        }
    }
}

/// WaypointGlue::LoadWaypoints
pub fn load_waypoints(
    way_points: &mut Waypoints,
    profile: &ProfileMap,
    terrain: Option<&dyn TerrainLookup>,
    progress: &mut dyn ProgressListener,
    log: &mut dyn GlueLog,
) -> bool {
    let mut found = false;
    way_points.clear();

    if let Some(p) = profile.get_path(KEY_WAYPOINT_FILE) {
        found |= load_detect(way_points, &p, WaypointOrigin::Primary, terrain, progress, log);
    }
    if let Some(p) = profile.get_path(KEY_ADDITIONAL_WAYPOINT_FILE) {
        found |= load_detect(way_points, &p, WaypointOrigin::Additional, terrain, progress, log);
    }
    if let Some(p) = profile.get_path(KEY_WATCHED_WAYPOINT_FILE) {
        found |= load_detect(way_points, &p, WaypointOrigin::Watched, terrain, progress, log);
    }

    if !found {
        match open_map_file(profile) {
            Err(e) => log.log_error(&e, Some(b"Failed to load waypoints from map file")),
            Ok(None) => {}
            Ok(Some(archive)) => {
                for (name, t) in [(&b"waypoints.xcw"[..], WaypointFileType::WinPilot), (&b"waypoints.cup"[..], WaypointFileType::SeeYou)] {
                    match read_waypoint_file_zip(
                        &archive,
                        name,
                        t,
                        way_points,
                        WaypointFactory::new(WaypointOrigin::Map, terrain),
                        progress,
                    ) {
                        Ok(()) => found = true,
                        Err(e) => failed(log, name, &e),
                    }
                }
            }
        }
    }

    let user = local_path(b"user.cup");
    load_with_type(way_points, &user, WaypointFileType::SeeYou, WaypointOrigin::User, terrain, progress, log);

    way_points.optimise();
    found
}
