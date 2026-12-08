// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Waypoint/WaypointDetailsReader.cpp (ReadFile; ReadFileFromProfile braucht Profil/Karte und entfällt)

use crate::buffered_reader::BufferedReader;
use crate::bytes::{cstr, starts_with_ignore_case};
use crate::string_converter::{ConvertError, StringConverter};
use engine_trace_wp::waypoint::Waypoints;

struct Builder {
    name: Vec<u8>,
    details: Vec<u8>,
    files_external: Vec<Vec<u8>>,
    files_embed: Vec<Vec<u8>>,
}

impl Builder {
    fn reset(&mut self) {
        self.details.clear();
        self.files_external.clear();
        self.files_embed.clear();
    }

    /// Commit: emplace_front + reverse = Reihenfolge des Auftretens
    fn commit(&mut self, waypoints: &Waypoints) {
        let wp = match waypoints.lookup_name(&self.name) {
            Some(w) => w,
            None => return,
        };
        let mut w = wp.0.borrow_mut();
        w.details = std::mem::take(&mut self.details);
        w.files_embed = std::mem::take(&mut self.files_embed);
        w.files_external = std::mem::take(&mut self.files_external);
    }
}

fn after_prefix_ignore_case<'a>(line: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    if starts_with_ignore_case(line, prefix) { Some(&line[prefix.len()..]) } else { None }
}

/// WaypointDetails::ReadFile
pub fn read_file(reader: &mut BufferedReader, waypoints: &mut Waypoints) -> Result<(), ConvertError> {
    let mut conv = StringConverter::default();
    let mut builder = Builder { name: Vec::new(), details: Vec::new(), files_external: Vec::new(), files_embed: Vec::new() };
    let mut in_details = false;

    while let Some(raw) = reader.read_line() {
        let line = cstr(&raw);
        if !line.is_empty() && line[0] == b'[' {
            if in_details {
                builder.commit(waypoints);
            }
            builder.reset();
            // Name bis ']' (höchstens 200 Zeichen)
            let mut name = Vec::new();
            let mut i = 1usize;
            while i < 201 {
                let c = line.get(i).copied().unwrap_or(0);
                if c == b']' || (c == 0 && i >= line.len()) {
                    break;
                }
                name.push(c);
                i += 1;
            }
            builder.name = name;
            in_details = true;
        } else if let Some(filename) = after_prefix_ignore_case(line, b"image=") {
            // Original: filename ist const char*, bindet an Convert(std::string_view) (Puffer 2*len)
            let s = conv.convert(filename)?;
            builder.files_embed.push(s);
        } else if let Some(filename) = after_prefix_ignore_case(line, b"file=") {
            let s = conv.convert(filename)?;
            builder.files_external.push(s);
        } else if !line.is_empty() {
            // Original: line ist char*, bindet an Convert(char*) (Puffer 2*len+1, scheitert im Latin-1-Zweig nie)
            let s = conv.convert_cstr(line)?;
            builder.details.extend_from_slice(&s);
            builder.details.push(b'\n');
        }
    }

    if in_details && !reader.has_error() {
        builder.commit(waypoints);
    }
    Ok(())
}
