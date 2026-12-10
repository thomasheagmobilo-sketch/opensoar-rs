// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/FlarmNetRecord, FlarmNetDatabase, FlarmNetReader. Die Datei wird als rohe Bytes gelesen (jedes Byte
//! zwei Hex-Zeichen, Latin-1 nach UTF-8); keine Zeichensatzprüfung der Zeile.
use crate::id;
use nmea::c_parse::strtoul;
use nmea::flarm::StaticString;
use profile_core::cstr::{c_str, string_is_equal};
use profile_core::line_reader::BufferedReader;
use profile_core::utf8::latin1_to_utf8_char;
use std::collections::BTreeMap;

/// Puffergrößen = LatinBufferSize(n) = n * 3 / 2 + 1 des Originals für n = 7, 22, 22, 22, 8, 4, 8
#[derive(Clone, Debug, Default)]
pub struct FlarmNetRecord {
    pub id: StaticString<11>,
    pub pilot: StaticString<34>,
    pub airfield: StaticString<34>,
    pub plane_type: StaticString<34>,
    pub registration: StaticString<13>,
    pub callsign: StaticString<7>,
    pub frequency: StaticString<13>,
}

impl FlarmNetRecord {
    /// GetId: FlarmId::Parse(id, NULL)
    pub fn get_id(&self) -> u32 {
        id::parse(self.id.as_bytes(), 0).0
    }
}

#[derive(Clone, Debug, Default)]
pub struct FlarmNetDatabase {
    map: BTreeMap<u32, FlarmNetRecord>,
}

impl FlarmNetDatabase {
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Insert: Id 0 wird verworfen, ein vorhandener Eintrag bleibt (std::map::insert überschreibt nicht)
    pub fn insert(&mut self, record: &FlarmNetRecord) {
        let id = record.get_id();
        if !id::is_defined(id) {
            return;
        }
        self.map.entry(id).or_insert_with(|| record.clone());
    }

    pub fn find_record_by_id(&self, id: u32) -> Option<&FlarmNetRecord> {
        self.map.get(&id)
    }

    pub fn find_first_record_by_call_sign(&self, cn: &[u8]) -> Option<&FlarmNetRecord> {
        let cn = c_str(cn);
        self.map.values().find(|r| string_is_equal(r.callsign.as_bytes(), cn))
    }

    /// FindRecordsByCallSign: Treffer in Id-Reihenfolge, höchstens `size`
    pub fn find_records_by_call_sign(&self, cn: &[u8], size: u32) -> Vec<&FlarmNetRecord> {
        let cn = c_str(cn);
        let mut out = Vec::new();
        for r in self.map.values() {
            if string_is_equal(r.callsign.as_bytes(), cn) {
                if out.len() as u32 >= size {
                    break;
                }
                out.push(r);
            }
        }
        out
    }

    pub fn find_ids_by_call_sign(&self, cn: &[u8], size: u32) -> Vec<u32> {
        let cn = c_str(cn);
        let mut out = Vec::new();
        for (id, r) in self.map.iter() {
            if string_is_equal(r.callsign.as_bytes(), cn) {
                if out.len() as u32 >= size {
                    break;
                }
                out.push(*id);
            }
        }
        out
    }

    pub fn iter(&self) -> impl Iterator<Item = (&u32, &FlarmNetRecord)> {
        self.map.iter()
    }
}

/// StripRight(char *): am Zeichenkettenende (strlen) alle Bytes <= 0x20 abschneiden
fn strip_right(buf: &mut [u8]) {
    // LoadString endet mit p <= N - 1 (limit = N - 2, ein Zeichen schreibt höchstens 2 Bytes) und setzt dort die 0:
    // das Terminatorbyte liegt immer im Puffer (FlarmNetReader.cpp:24-47), ein voller Puffer ohne 0 ist unmöglich
    let mut len = buf.iter().position(|&c| c == 0).unwrap_or_default();
    while len > 0 && buf[len - 1] <= 0x20 {
        len -= 1;
    }
    buf[len] = 0;
}

/// LoadString(bytes, length, res, res_size): `length` Bytes, je zwei Hex-Zeichen, Latin-1 -> UTF-8
fn load_string<const N: usize>(line: &[u8], off: usize, length: usize, dest: &mut StaticString<N>) {
    let end = off + length * 2;
    let limit = N - 2;
    let mut p = 0usize;
    let mut bytes = off;
    let mut tmp = [0u8; 3];
    let mut enc = Vec::with_capacity(2);
    while bytes < end {
        tmp[0] = line[bytes];
        tmp[1] = line[bytes + 1];
        bytes += 2;
        let ch = strtoul(&tmp, 0, 16).0 as u8;
        if p >= limit {
            break;
        }
        enc.clear();
        latin1_to_utf8_char(ch, &mut enc);
        dest.data[p..p + enc.len()].copy_from_slice(&enc);
        p += enc.len();
    }
    strip_right(&mut dest.data);
}

fn load_record(record: &mut FlarmNetRecord, line: &[u8]) -> bool {
    let line = c_str(line);
    if line.len() < 172 {
        return false;
    }
    load_string(line, 0, 6, &mut record.id);
    load_string(line, 12, 21, &mut record.pilot);
    load_string(line, 54, 21, &mut record.airfield);
    load_string(line, 96, 21, &mut record.plane_type);
    load_string(line, 138, 7, &mut record.registration);
    load_string(line, 152, 3, &mut record.callsign);
    load_string(line, 158, 7, &mut record.frequency);
    // Rufzeichen am ersten Leerraum beenden (die Schleife läuft nach dem Nullsetzen weiter, wie im Original)
    let mut i = 0;
    while i < record.callsign.data.len() && record.callsign.data[i] != 0 {
        if record.callsign.data[i] <= 0x20 {
            record.callsign.data[i] = 0;
        }
        i += 1;
    }
    true
}

/// LoadFile(NLineReader &, database): erste Zeile (Kopf) überspringen, dann je Zeile ein Satz
pub fn load_file_bytes(data: &[u8], database: &mut FlarmNetDatabase) -> u32 {
    let mut reader = BufferedReader::new(data);
    if reader.read_line().is_none() {
        return 0;
    }
    let mut item_count = 0u32;
    while let Some(line) = reader.read_line() {
        let mut record = FlarmNetRecord::default();
        if load_record(&mut record, &line) {
            database.insert(&record);
            item_count += 1;
        }
    }
    item_count
}

/// LoadFile(Path, database): jeder Fehler (Öffnen, Lesen) ergibt 0
pub fn load_file(path: &std::path::Path, database: &mut FlarmNetDatabase) -> u32 {
    match std::fs::read(path) {
        Ok(data) => load_file_bytes(&data, database),
        Err(_) => 0,
    }
}
