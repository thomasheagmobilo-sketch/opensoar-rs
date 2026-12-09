// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/TaskStore.cpp` / `TaskStore.hpp`: Aufgaben-Verzeichnis zum Durchblättern.
//! Der Datenordner-Scan (`VisitDataFiles` → `ScanDirectories`, rekursiv, ohne Punkt-Namen, `fnmatch`
//! ohne Groß/Klein) ist als `visit_data_files` enthalten; Anzeigetexte (`_()`) sind die Quelltexte.
//! `LogError` entfällt (Fehler überspringen die Datei).

use crate::taskfile::{create, get_list, get_task};
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::task_behaviour::TaskBehaviour;
use engine_trace_wp::waypoint::task_adapter::WaypointsAdapter;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;

/// Größe von `StaticString<256>` des Originals (Zeichen + Abschlussnull)
const NAME_MAX: usize = 256;

/// Eine vom Scan gefundene Datei: vollständiger Pfad und Dateiname (`File::Visitor::Visit`)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataFile {
    pub path: Vec<u8>,
    pub base_name: Vec<u8>,
}

/// `fnmatch("*.ext", name, FNM_CASEFOLD)` für eine Endung (nur ASCII-Groß/Klein)
fn matches_extension(name: &[u8], ext: &[u8]) -> bool {
    name.len() >= ext.len() && name[name.len() - ext.len()..].eq_ignore_ascii_case(ext)
}

/// `Directory::VisitSpecificFiles(dir, "*<ext>", visitor, true)`
pub fn visit_data_files(dir: &Path, ext: &[u8], out: &mut Vec<DataFile>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for ent in rd.flatten() {
        let name = ent.file_name().into_vec();
        // '.', '..' und alles mit Punkt am Anfang auslassen
        if name.first() == Some(&b'.') {
            continue;
        }
        let path = dir.join(ent.file_name());
        let Ok(md) = std::fs::metadata(&path) else { continue };
        if md.is_dir() {
            visit_data_files(&path, ext, out);
        } else if md.is_file() && matches_extension(&name, ext) {
            out.push(DataFile { path: path.into_os_string().into_vec(), base_name: name });
        }
    }
}

/// `StaticString<256>`: Zeichenfolge, auf 255 Byte abgeschnitten, Ende bei erster Null
struct StaticName(Vec<u8>);

impl StaticName {
    fn new(value: &[u8]) -> Self {
        let mut s = StaticName(Vec::new());
        s.append(value);
        s
    }

    /// `append(string_view)` mit `CopyString`: höchstens `capacity - len - 1` Byte
    fn append(&mut self, value: &[u8]) {
        let value = &value[..value.iter().position(|&c| c == 0).unwrap_or(value.len())];
        let room = NAME_MAX - 1 - self.0.len();
        self.0.extend_from_slice(&value[..value.len().min(room)]);
    }
}

/// `TaskStore::Item`
pub struct TaskStoreItem {
    task_name: Vec<u8>,
    filename: Vec<u8>,
    task_index: u32,
    task: Option<OrderedTask>,
    valid: bool,
}

impl TaskStoreItem {
    pub fn new(filename: &[u8], task_name: &[u8], task_index: u32) -> Self {
        Self {
            task_name: task_name.to_vec(),
            filename: filename.to_vec(),
            task_index,
            task: None,
            valid: true,
        }
    }

    pub fn get_name(&self) -> &[u8] {
        &self.task_name
    }

    pub fn get_path(&self) -> &[u8] {
        &self.filename
    }

    pub fn get_task_index(&self) -> u32 {
        self.task_index
    }

    /// `Item::GetTask`: lädt beim ersten Aufruf (Datei nicht lesbar oder keine Aufgabe → `valid = false`).
    pub fn get_task(
        &mut self,
        task_behaviour: &TaskBehaviour,
        waypoints: Option<&WaypointsAdapter>,
    ) -> Option<&OrderedTask> {
        if self.task.is_some() {
            return self.task.as_ref();
        }
        if self.valid {
            let bytes = std::fs::read(Path::new(std::ffi::OsStr::from_bytes(&self.filename))).ok();
            self.task = bytes
                .and_then(|b| get_task(&self.filename, &b, task_behaviour, waypoints, self.task_index).ok().flatten());
        }
        match &mut self.task {
            None => self.valid = false,
            Some(t) => t.update_geometry(),
        }
        self.task.as_ref()
    }
}

/// `TaskStore`
#[derive(Default)]
pub struct TaskStore {
    store: Vec<TaskStoreItem>,
}

impl TaskStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskFileVisitor::Visit`: Einträge einer Datei anlegen. Dateien unbekannter Art und Dateien,
    /// deren Liste eine Ausnahme auslöst, bleiben ohne Eintrag.
    pub fn visit(&mut self, file: &DataFile, contents: Option<&[u8]>) {
        if create(&file.path).is_none() {
            return;
        }
        // die Liste öffnet die Datei; nicht lesbar = Ausnahme (nur .tsk liest nichts)
        let list = match get_list(&file.path, contents.unwrap_or(&[])) {
            Ok(Some(l)) => l,
            _ => return,
        };
        if contents.is_none() && !matches_extension(&file.path, b".tsk") {
            return;
        }
        let count = list.len();
        for (i, saved_name) in list.iter().enumerate() {
            // Dateiname als Aufgabenname
            let mut name = StaticName::new(&file.base_name);
            // Zusatz bei mehreren Aufgaben oder benannter Aufgabe
            let saved = &saved_name[..saved_name.iter().position(|&c| c == 0).unwrap_or(saved_name.len())];
            if !saved.is_empty() {
                name.append(b": ");
                name.append(saved);
            } else if count > 1 {
                // `AppendFormat(": %s #%d", _("Task"), i + 1)`
                name.append(format!(": Task #{}", i + 1).as_bytes());
            }
            let task_name = if name.0.is_empty() { file.path.clone() } else { name.0 };
            self.store.push(TaskStoreItem::new(&file.path, &task_name, i as u32));
        }
    }

    /// `Clear()`
    pub fn clear(&mut self) {
        self.store.clear();
    }

    /// `Scan(extra)` über die Datenordner (`VisitDataFiles`): "*.tsk", mit `extra` auch "*.cup", "*.igc".
    pub fn scan(&mut self, data_paths: &[&Path], extra: bool) {
        self.clear();
        let mut exts: Vec<&[u8]> = vec![b".tsk"];
        if extra {
            exts.push(b".cup");
            exts.push(b".igc");
        }
        for ext in exts {
            for dir in data_paths {
                let mut files = Vec::new();
                visit_data_files(dir, ext, &mut files);
                for f in &files {
                    let contents = std::fs::read(Path::new(std::ffi::OsStr::from_bytes(&f.path))).ok();
                    self.visit(f, contents.as_deref());
                }
            }
        }
        self.store.sort_by(|a, b| a.task_name.cmp(&b.task_name));
    }

    pub fn size(&self) -> usize {
        self.store.len()
    }

    pub fn get_name(&self, index: usize) -> &[u8] {
        self.store[index].get_name()
    }

    pub fn get_path(&self, index: usize) -> &[u8] {
        self.store[index].get_path()
    }

    pub fn get_task(
        &mut self,
        index: usize,
        task_behaviour: &TaskBehaviour,
        waypoints: Option<&WaypointsAdapter>,
    ) -> Option<&OrderedTask> {
        self.store[index].get_task(task_behaviour, waypoints)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leerer_dateiname_nimmt_den_pfad() {
        let mut st = TaskStore::new();
        let f = DataFile { path: b"/x/a.tsk".to_vec(), base_name: Vec::new() };
        st.visit(&f, Some(b"<Task/>"));
        assert_eq!(st.size(), 1);
        assert_eq!(st.get_name(0), b"/x/a.tsk");
    }

    #[test]
    fn nicht_lesbare_datei_wird_als_unbrauchbar_gemerkt() {
        let mut it = TaskStoreItem::new(b"/nicht/da/x.tsk", b"x", 0);
        let tb = TaskBehaviour::default();
        assert!(it.valid);
        assert!(it.get_task(&tb, None).is_none());
        assert!(!it.valid);
        assert!(it.get_task(&tb, None).is_none());
        assert_eq!(it.get_task_index(), 0);
    }

    #[test]
    fn name_wird_auf_255_byte_gekuerzt() {
        let mut s = StaticName::new(&[b'a'; 300]);
        assert_eq!(s.0.len(), 255);
        s.append(b"zz");
        assert_eq!(s.0.len(), 255);
        let t = StaticName::new(b"ab\0cd");
        assert_eq!(t.0, b"ab");
    }

    #[test]
    fn unbekannte_endung_und_clear() {
        let mut st = TaskStore::new();
        st.visit(&DataFile { path: b"/x/a.txt".to_vec(), base_name: b"a.txt".to_vec() }, Some(b"x"));
        assert_eq!(st.size(), 0);
        st.visit(&DataFile { path: b"/x/a.tsk".to_vec(), base_name: b"a.tsk".to_vec() }, Some(b"<Task/>"));
        assert_eq!(st.size(), 1);
        st.clear();
        assert_eq!(st.size(), 0);
    }

    #[test]
    fn nicht_lesbare_oder_kaputte_dateien_ohne_eintrag() {
        let mut st = TaskStore::new();
        // .cup nicht lesbar (Inhalt None): Ausnahme im Original, kein Eintrag
        st.visit(&DataFile { path: b"/x/a.cup".to_vec(), base_name: b"a.cup".to_vec() }, None);
        // .igc mit Muell: kein Eintrag, auch ohne Inhalt
        st.visit(&DataFile { path: b"/x/a.igc".to_vec(), base_name: b"a.igc".to_vec() }, None);
        assert_eq!(st.size(), 0);
        // .tsk liest die Liste nicht: eine Datei mit Muell bekommt einen Eintrag (GetTask liefert dann nullptr)
        st.visit(&DataFile { path: b"/x/b.tsk".to_vec(), base_name: b"b.tsk".to_vec() }, Some(b"kein xml"));
        assert_eq!(st.size(), 1);
    }
}
