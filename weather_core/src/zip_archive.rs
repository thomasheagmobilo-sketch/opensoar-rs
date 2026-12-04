// SPDX-License-Identifier: GPL-2.0-or-later
// Prüfstütze für io/ZipArchive.hpp (Original: zzip-Zugriff auf die RASP-Datei)

//! Das Original liest das Zip-Verzeichnis der RASP-Datei. Hier ersetzt eine Prüfstütze NUR die Datenquelle:
//! Die Namensliste kommt aus einer vorgegebenen Liste (wie `ref/zip_stub/io/ZipArchive.hpp` im C++-Zweig).
//! `RaspStore` bleibt über das Merkmal `ZipArchive` unabhängig von der Quelle.

use std::cell::{Cell, RefCell};

/// Fehler beim Öffnen (im Original: Ausnahme im Konstruktor)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipError;

/// Die vom RaspStore benutzten Teile von class ZipArchive
pub trait ZipArchive: Sized {
    /// ZipArchive(Path): wirft im Original bei einer fehlenden oder ungültigen Datei
    fn open(path: &[u8]) -> Result<Self, ZipError>;

    /// Exists(name)
    fn exists(&self, name: &[u8]) -> bool;

    /// NextName(): nächster Eintrag des Verzeichnisses, am Ende ein leerer Name
    fn next_name(&mut self) -> Vec<u8>;
}

thread_local! {
    static NAMES: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    static MISSING: Cell<bool> = const { Cell::new(false) };
    static LAST_PATH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LOG_ERRORS: Cell<u32> = const { Cell::new(0) };
}

/// LogError(...): die Prüfstütze zählt nur (im Original Protokolldatei)
pub fn log_error(_message: &[u8]) {
    LOG_ERRORS.set(LOG_ERRORS.get() + 1);
}

/// Anzahl der LogError-Aufrufe
pub fn stub_log_count() -> u32 {
    LOG_ERRORS.get()
}

/// Namensliste der Prüfstütze setzen
pub fn stub_set_names(names: Vec<Vec<u8>>) {
    NAMES.with_borrow_mut(|n| *n = names);
}

/// true = die Datei fehlt, `open` schlägt fehl
pub fn stub_set_missing(missing: bool) {
    MISSING.set(missing);
}

/// Pfad, mit dem `open` zuletzt aufgerufen wurde
pub fn stub_last_path() -> Vec<u8> {
    LAST_PATH.with_borrow(|p| p.clone())
}

/// Prüfstütze: Zip-Verzeichnis aus einer Liste
pub struct StubArchive {
    pos: usize,
}

impl ZipArchive for StubArchive {
    fn open(path: &[u8]) -> Result<Self, ZipError> {
        LAST_PATH.with_borrow_mut(|p| *p = path.to_vec());
        if MISSING.get() {
            return Err(ZipError);
        }
        Ok(StubArchive { pos: 0 })
    }

    fn exists(&self, name: &[u8]) -> bool {
        NAMES.with_borrow(|n| n.iter().any(|e| e.as_slice() == name))
    }

    fn next_name(&mut self) -> Vec<u8> {
        NAMES.with_borrow(|n| match n.get(self.pos) {
            Some(e) => {
                self.pos += 1;
                e.clone()
            }
            None => Vec::new(),
        })
    }
}
