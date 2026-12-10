// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/NameFile.cpp: Namensdatei "<HEX-ID>=<Name>" lesen und schreiben.
use crate::id;
use crate::name_database::FlarmNameDatabase;
use profile_core::cstr::c_str;
use profile_core::line_reader::BufferedReader;
use wegpunkte::string_converter::{Charset, ConvertError, StringConverter};

/// LoadFlarmNameFile: bei ungültigem UTF-8 wirft das Original (std::runtime_error) -> hier Err; die bis dahin
/// gesetzten Einträge bleiben in `db`.
pub fn load_flarm_name_file(data: &[u8], db: &mut FlarmNameDatabase) -> Result<(), ConvertError> {
    let mut converter = StringConverter::new(Charset::Utf8);
    let mut reader = BufferedReader::new(data);
    while let Some(raw) = reader.read_line() {
        let line = c_str(&raw);
        let (fid, end) = id::parse(line, 0);
        if !id::is_defined(fid) {
            continue;
        }
        if end > 0 && end < line.len() && line[end] == b'=' && end + 1 < line.len() {
            let mut name = &line[end + 1..];
            while let Some((&last, rest)) = name.split_last() {
                if last <= 0x20 {
                    name = rest;
                } else {
                    break;
                }
            }
            let converted = converter.convert_cstr(name)?;
            if !db.set(fid, &converted) {
                break;
            }
        }
    }
    Ok(())
}

/// SaveFlarmNameFile
pub fn save_flarm_name_file(db: &FlarmNameDatabase) -> Vec<u8> {
    let mut out = Vec::new();
    for r in db.iter() {
        out.extend_from_slice(&id::format(r.id));
        out.push(b'=');
        out.extend_from_slice(r.name.as_bytes());
        out.push(b'\n');
    }
    out
}
