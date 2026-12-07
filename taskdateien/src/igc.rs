// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/TaskFileIGC.cpp` (C-Records einer IGC-Datei als Aufgabe).
//! Die Zeilen liest `profile_core::line_reader::BufferedReader` (Nachbildung von `FileLineReaderA`).

use basis_core::time::{BrokenDate, BrokenDateTime};
use engine_task::ordered::abstract_task_factory::TaskFactory;
use engine_task::ordered::ordered_task::OrderedTask;
use engine_task::task_behaviour::TaskBehaviour;
use engine_task::waypoint::Waypoint;
use geo_core::GeoPoint;
use igc::igc_declaration::{IgcDeclarationHeader, IgcDeclarationTurnpoint, StaticString256};
use igc::igc_parser::{igc_parse_declaration_header, igc_parse_declaration_turnpoint};
use profile_core::line_reader::BufferedReader;
use std::rc::Rc;

/// Bis zum ersten NUL (so sieht C-Code die Zeile).
fn cstr(l: &[u8]) -> &[u8] {
    match l.iter().position(|&c| c == 0) {
        Some(p) => &l[..p],
        None => l,
    }
}

fn leerer_kopf() -> IgcDeclarationHeader {
    // Im Original ist `header` nicht initialisiert; ein Wert wird nur gelesen, wenn das Parsen gelingt.
    IgcDeclarationHeader {
        datetime: BrokenDateTime::invalid(),
        flight_date: BrokenDate::invalid(),
        task_id: [0; 4],
        num_turnpoints: 0,
        task_name: StaticString256::default(),
    }
}

/// `ReadIGCDeclaration`: Kopf + Wendepunkte; `None` = false.
pub fn read_igc_declaration(bytes: &[u8]) -> Option<(IgcDeclarationHeader, Vec<IgcDeclarationTurnpoint>)> {
    let mut reader = BufferedReader::new(bytes);
    let mut header = leerer_kopf();
    let mut turnpoints = Vec::new();
    let mut header_found = false;
    while let Some(raw) = reader.read_line() {
        let line = cstr(&raw);
        // Zeilen, die keine Deklarationszeilen sind, überspringen
        if line.first() != Some(&b'C') {
            continue;
        }
        if !header_found {
            if !igc_parse_declaration_header(line, &mut header) {
                return None;
            }
            header_found = true;
            continue;
        }
        let mut tp = IgcDeclarationTurnpoint {
            location: GeoPoint::invalid(),
            name: StaticString256::default(),
        };
        if igc_parse_declaration_turnpoint(line, &mut tp) {
            turnpoints.push(tp);
        }
    }
    if header_found { Some((header, turnpoints)) } else { None }
}

/// `UnsafeAppendASCII`: nur 0x01..0x7f werden übernommen (Puffer 256 Byte inkl. NUL).
fn append_ascii(src: &[u8]) -> String {
    let mut out = String::new();
    // src stammt aus einem StaticString256 (höchstens 255 Byte): die 255-Grenze des Originals greift nie
    for &c in src {
        if (1..0x80).contains(&c) {
            out.push(c as char);
        }
    }
    out
}

/// `TaskFileIGC::GetTask`
pub fn igc_get_task(bytes: &[u8], task_behaviour: &TaskBehaviour) -> Option<OrderedTask> {
    let (header, mut turnpoints) = read_igc_declaration(bytes)?;

    // Anzahl der Wendepunkte einschließlich Start und Ziel
    let num_turnpoints = header.num_turnpoints + 2;
    if (num_turnpoints + 2) as usize == turnpoints.len() {
        // Startort und Landeort entfernen
        turnpoints.remove(0);
        turnpoints.pop();
    } else if num_turnpoints as usize != turnpoints.len() {
        return None;
    }

    let mut task = OrderedTask::new(task_behaviour);
    let mut fact = TaskFactory::new(&mut task);
    for (i, it) in turnpoints.iter().enumerate() {
        let i = i as u32;
        let waypoint_name = if !it.name.0.is_empty() {
            append_ascii(&it.name.0)
        } else if i == 0 {
            "Start".to_string()
        } else if i == num_turnpoints - 1 {
            "Finish".to_string()
        } else {
            format!("Turnpoint #{}", i)
        };
        let mut wp = Waypoint::new(it.location);
        wp.name = waypoint_name.into_bytes();
        let wp = Rc::new(wp);
        let tp = if i == 0 {
            fact.create_start(wp)
        } else if i == num_turnpoints - 1 {
            fact.create_finish(wp)
        } else {
            fact.create_intermediate(wp)
        };
        // create_* liefert nie None: Standardtyp liegt immer in der nichtleeren Typmenge von RACING
        tp.into_iter().for_each(|tp| {
            fact.append(&tp, true);
        });
    }
    Some(task)
}

/// `TaskFileIGC::GetList`: ein Eintrag (Aufgabenname oder leer) oder keiner
pub fn igc_get_list(bytes: &[u8]) -> Vec<String> {
    let mut reader = BufferedReader::new(bytes);
    let mut header = leerer_kopf();
    while let Some(raw) = reader.read_line() {
        let line = cstr(&raw);
        if line.first() != Some(&b'C') {
            continue;
        }
        if !igc_parse_declaration_header(line, &mut header) || header.num_turnpoints == 0 {
            return Vec::new();
        }
        let mut result = Vec::new();
        if !header.task_name.0.is_empty() && header.task_name.0 != b"Task" {
            // Aufgabenname merken (UnsafeAppendASCII in einen StaticString<256>)
            result.push(append_ascii(&header.task_name.0));
        } else {
            // kein eigener Name (leer oder "Task"): leerer Eintrag
            result.push(String::new());
        }
        return result;
    }
    Vec::new()
}
