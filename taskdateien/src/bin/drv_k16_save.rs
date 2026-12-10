// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k16_save.cpp (gleiches Zeilenprotokoll).
#[path = "common/dump.rs"]
mod dump;

use dateileser::treiber::{hx, txt};
use engine_task::ordered::task_factory_type::TaskFactoryType;
use engine_task::task_behaviour::TaskBehaviour;
use std::io::{self, BufRead, Write};
use taskdateien::default_task::load_default_task_bytes;
use taskdateien::tsk::xcsoar_get_task;
use taskdateien::tsk_schreiber::save_task;

fn factory_from(n: u32) -> TaskFactoryType {
    match n {
        0 => TaskFactoryType::FAI_GENERAL,
        1 => TaskFactoryType::FAI_TRIANGLE,
        2 => TaskFactoryType::FAI_OR,
        3 => TaskFactoryType::FAI_GOAL,
        4 => TaskFactoryType::RACING,
        5 => TaskFactoryType::AAT,
        6 => TaskFactoryType::MAT,
        7 => TaskFactoryType::MIXED,
        _ => TaskFactoryType::TOURING,
    }
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        let mut tb = TaskBehaviour::default();
        let mut o = String::new();
        match f[0] {
            "save" => match xcsoar_get_task(&txt(f[1]), &tb, None) {
                None => o.push_str("NOTASK"),
                Some(task) => {
                    let a = save_task(&task);
                    o.push_str(&format!("SAVE {}", hx(&a)));
                    match xcsoar_get_task(&a, &tb, None) {
                        None => o.push_str(" RT=NOTASK"),
                        Some(t2) => {
                            let b = save_task(&t2);
                            if a == b {
                                o.push_str(" RT=same");
                            } else {
                                o.push_str(&format!(" RT={}", hx(&b)));
                            }
                        }
                    }
                }
            },
            "def" => {
                tb.task_type_default = factory_from(f[1].parse().unwrap_or(0));
                let bytes = if f[2] == "-" { None } else { Some(txt(f[2])) };
                let task = load_default_task_bytes(bytes.as_deref(), &tb, None);
                dump::dump_task(&task, &mut o);
            }
            _ => {}
        }
        writeln!(out, "{}", o).unwrap();
    }
}
