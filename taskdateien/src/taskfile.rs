// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/TaskFile.cpp` (`TaskFile::Create` nach Dateiendung, `GetTask`) und der
//! `GetList`-Funktionen der vier Dateiarten. Die Dateiinhalte kommen als Bytes (das Original
//! öffnet den Pfad; Dateizugriff selbst ist nicht Teil der Übersetzung).
//!
//! `TaskStore` (Verzeichnis-Scan über `VisitDataFiles`/`LocalPath`, Anzeigenamen mit `_()`,
//! Zwischenspeicher je Eintrag) ist NICHT übersetzt, siehe Bericht.

use crate::cup::{seeyou_get_list, seeyou_get_task};
use crate::fehler::Fehler;
use crate::igc::{igc_get_list, igc_get_task};
use crate::tsk::xcsoar_get_task;
use crate::xctrack::xctrack_get_task;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::task_behaviour::TaskBehaviour;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;

/// Art der Aufgabendatei (`TaskFileXCSoar`, `TaskFileSeeYou`, `TaskFileIGC`, `XCTrackTaskFile`)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskFileKind {
    XcSoar,
    SeeYou,
    Igc,
    XcTrack,
}

/// `Path::EndsWithIgnoreCase` (nur ASCII-Groß-/Kleinschreibung, wie `strcasecmp` im C-Gebietsschema)
fn ends_with_ignore_case(path: &[u8], suffix: &[u8]) -> bool {
    path.len() >= suffix.len() && path[path.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
}

/// `TaskFile::Create(path)`: `None` = unbekannte Dateiart (nullptr)
pub fn create(path: &[u8]) -> Option<TaskFileKind> {
    if ends_with_ignore_case(path, b".tsk") {
        return Some(TaskFileKind::XcSoar);
    }
    if ends_with_ignore_case(path, b".cup") {
        return Some(TaskFileKind::SeeYou);
    }
    if ends_with_ignore_case(path, b".igc") {
        return Some(TaskFileKind::Igc);
    }
    if ends_with_ignore_case(path, b".xctsk") {
        return Some(TaskFileKind::XcTrack);
    }
    None
}

/// `TaskFile::GetTask(path, ...)`: `Ok(None)` = nullptr, `Err` = Ausnahme (nur XCTrack lässt welche durch).
pub fn get_task(
    path: &[u8],
    bytes: &[u8],
    task_behaviour: &TaskBehaviour,
    waypoints: Option<&WaypointsAdapter>,
    index: u32,
) -> Result<Option<OrderedTask>, Fehler> {
    let Some(kind) = create(path) else { return Ok(None) };
    match kind {
        TaskFileKind::XcSoar => Ok(xcsoar_get_task(bytes, task_behaviour, waypoints)),
        TaskFileKind::SeeYou => Ok(seeyou_get_task(bytes, task_behaviour, waypoints, index)),
        TaskFileKind::Igc => Ok(igc_get_task(bytes, task_behaviour)),
        TaskFileKind::XcTrack => xctrack_get_task(bytes, task_behaviour).map(Some),
    }
}

/// `TaskFile::GetList()`: `Ok(None)` = unbekannte Dateiart; `Err` = Ausnahme (.cup: Namensumwandlung)
pub fn get_list(path: &[u8], bytes: &[u8]) -> Result<Option<Vec<Vec<u8>>>, String> {
    let Some(kind) = create(path) else { return Ok(None) };
    Ok(Some(match kind {
        TaskFileKind::XcSoar | TaskFileKind::XcTrack => vec![Vec::new()],
        TaskFileKind::SeeYou => seeyou_get_list(bytes)?,
        TaskFileKind::Igc => igc_get_list(bytes).into_iter().map(String::into_bytes).collect(),
    }))
}
