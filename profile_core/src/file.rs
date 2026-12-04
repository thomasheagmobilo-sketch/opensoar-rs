// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Profile/File.cpp: LoadFile und SaveFile.

use crate::cstr::string_is_equal_n;
use crate::key_value_file::{kv_write, KeyValueFileReader};
use crate::line_reader::BufferedReader;
use crate::profile_map::ProfileMap;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

fn to_path(path: &[u8]) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(crate::cstr::c_str(path)))
}

/// Profile::LoadFile: Err entspricht dem std::runtime_error des Originals. Markiert die Map als unverändert.
pub fn load_file(map: &mut ProfileMap, path: &[u8]) -> Result<(), String> {
    let bytes = fs::read(to_path(path)).map_err(|e| e.to_string())?;
    let mut reader = BufferedReader::new(&bytes);
    let mut kv = KeyValueFileReader::new(&mut reader);
    while let Some(pair) = kv.read(b'=') {
        // "Vega*"-Werte werden ignoriert
        if !string_is_equal_n(&pair.key, b"Vega", 4) {
            map.set(&pair.key, &pair.value);
        }
    }
    map.set_modified(false);
    Ok(())
}

/// Der Inhalt, den SaveFile schreibt (alle Einträge in Map-Ordnung als key="value")
pub fn profile_bytes(map: &ProfileMap) -> Vec<u8> {
    let mut out = Vec::new();
    for (k, v) in map.iter() {
        kv_write(&mut out, k, v);
    }
    out
}

/// Profile::SaveFile: schreibt in `path`.tmp und benennt um (FileOutputStream::Commit); Err bei Fehlern.
/// Wie im Original (FileOutputStream.cxx, kein O_TMPFILE): `tmp_path` bleibt auch dann gesetzt, wenn die
/// tmp-Datei nicht angelegt werden konnte und auf die Zieldatei ausgewichen wurde; Commit benennt dann eine
/// nicht vorhandene tmp-Datei um und schlägt fehl (die Zieldatei enthält die Daten trotzdem).
/// Nicht nachgebildet: fsync (auf den Inhalt ohne Wirkung).
pub fn save_file(map: &mut ProfileMap, path: &[u8]) -> Result<(), String> {
    let data = profile_bytes(map);
    let p = to_path(path);
    let mut tmp_name = p.as_os_str().as_bytes().to_vec();
    tmp_name.extend_from_slice(b".tmp");
    let tmp = PathBuf::from(OsStr::from_bytes(&tmp_name));
    let _ = fs::remove_file(&tmp);
    match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
        Ok(mut f) => {
            let r = f.write_all(&data).and_then(|_| f.flush());
            drop(f);
            if let Err(e) = r {
                let _ = fs::remove_file(&tmp);
                return Err(e.to_string());
            }
        }
        Err(_) => {
            // Rückfall wie im Original: Zieldatei direkt anlegen
            fs::write(&p, &data).map_err(|e| e.to_string())?;
        }
    }
    if let Err(e) = fs::rename(&tmp, &p) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    map.set_modified(false);
    Ok(())
}
