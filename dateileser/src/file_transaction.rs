// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/FileTransaction.cpp (POSIX): temporäre Datei `<Pfad>.tmp`, `Commit` ersetzt die Zieldatei per rename.
//! Der Destruktor löscht die temporäre Datei, solange weder Commit noch Abandon gelaufen sind.
//! Commit/Abandon nach Commit/Abandon (assert im Original) sind nicht definiert und werden nicht nachgebildet.

use crate::file_io::{delete, replace, FileError};

pub struct FileTransaction {
    final_path: Vec<u8>,
    temporary_path: Option<Vec<u8>>,
}

fn make_temporary_path(path: &[u8]) -> Vec<u8> {
    let mut v = path.to_vec();
    v.extend_from_slice(b".tmp");
    v
}

impl FileTransaction {
    pub fn new(path: &[u8]) -> Self {
        let t = make_temporary_path(path);
        /* ensure the temporary file doesn't exist already */
        delete(&t);
        FileTransaction { final_path: path.to_vec(), temporary_path: Some(t) }
    }

    pub fn set_path(&mut self, path: &[u8]) {
        self.final_path = path.to_vec();
    }

    pub fn temporary_path(&self) -> &[u8] {
        self.temporary_path.as_deref().expect("Transaktion offen")
    }

    /// Wirft bei Fehler `Failed to commit %s: <strerror>` (das %s bleibt im Original wörtlich stehen,
    /// weil die Meldung mit fmt-Platzhaltern formatiert wird, nicht mit printf).
    pub fn commit(&mut self) -> Result<(), FileError> {
        let t = self.temporary_path.as_ref().expect("Transaktion offen");
        if let Err(code) = replace(t, &self.final_path) {
            return Err(FileError::Errno { code, msg: "Failed to commit %s".to_string() });
        }
        self.temporary_path = None;
        Ok(())
    }

    pub fn abandon(&mut self) {
        self.temporary_path = None;
    }
}

impl Drop for FileTransaction {
    fn drop(&mut self) {
        if let Some(t) = &self.temporary_path {
            delete(t);
        }
    }
}
