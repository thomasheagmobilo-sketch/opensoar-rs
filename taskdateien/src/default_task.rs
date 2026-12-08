// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/DefaultTask.cpp` (`LoadDefaultTask`).

use crate::tsk::load_task;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::task_behaviour::TaskBehaviour;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use std::path::Path;

/// `default_task_path`
pub const DEFAULT_TASK_PATH: &str = "Default.tsk";

/// `LoadDefaultTask` mit dem Inhalt von `Default.tsk` (`None` = Datei fehlt oder nicht lesbar). Jeder Fehler
/// (`catch (...)`) ergibt eine leere Aufgabe mit dem Standard-Aufgabentyp der Voreinstellung.
pub fn load_default_task_bytes(
    bytes: Option<&[u8]>,
    task_behaviour: &TaskBehaviour,
    waypoints: Option<&WaypointsAdapter>,
) -> OrderedTask {
    if let Some(Ok(task)) = bytes.map(|b| load_task(b, task_behaviour, waypoints)) {
        return task;
    }
    let mut task = OrderedTask::new(task_behaviour);
    task.set_factory(task_behaviour.task_type_default);
    task
}

/// `LoadDefaultTask`: liest `Default.tsk` aus dem Datenordner (`LocalPath(default_task_path)`).
pub fn load_default_task(
    data_dir: &Path,
    task_behaviour: &TaskBehaviour,
    waypoints: Option<&WaypointsAdapter>,
) -> OrderedTask {
    let bytes = std::fs::read(data_dir.join(DEFAULT_TASK_PATH)).ok();
    load_default_task_bytes(bytes.as_deref(), task_behaviour, waypoints)
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_task::ordered::task_factory_type::TaskFactoryType;

    #[test]
    fn fehlt_oder_kaputt_ergibt_leere_standardaufgabe() {
        let tb = TaskBehaviour { task_type_default: TaskFactoryType::AAT, ..Default::default() };
        for b in [None, Some(&b"muell"[..]), Some(&b"<Other/>"[..])] {
            let t = load_default_task_bytes(b, &tb, None);
            assert_eq!(t.get_factory_type(), TaskFactoryType::AAT);
            assert_eq!(t.task_size(), 0);
        }
        let ok = load_default_task_bytes(Some(b"<Task type=\"MAT\"/>"), &tb, None);
        assert_eq!(ok.get_factory_type(), TaskFactoryType::MAT);
    }

    #[test]
    fn aus_datenordner_lesen() {
        let d = std::env::temp_dir().join(format!("k16_def_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let tb = TaskBehaviour::default();
        assert_eq!(load_default_task(&d, &tb, None).task_size(), 0);
        std::fs::write(d.join(DEFAULT_TASK_PATH), b"<Task type=\"Touring\"/>").unwrap();
        assert_eq!(load_default_task(&d, &tb, None).get_factory_type(), TaskFactoryType::TOURING);
        std::fs::remove_file(d.join(DEFAULT_TASK_PATH)).unwrap();
        std::fs::remove_dir(&d).unwrap();
    }
}
