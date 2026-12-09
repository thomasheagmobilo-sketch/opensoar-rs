// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k16_text.cpp (gleiches Zeilenprotokoll).
use dateileser::treiber::hx;
use engine_task::ordered::task_factory_type::TaskFactoryType as F;
use engine_task::ordered::task_point_factory_type::TaskPointFactoryType as P;
use engine_task::ordered::validation_error::TaskValidationErrorSet;
use std::io::{self, BufRead, Write};
use taskdateien::type_strings::*;
use taskdateien::validation_strings::get_task_validation_errors;

const FS: [F; 9] = [
    F::FAI_GENERAL, F::FAI_TRIANGLE, F::FAI_OR, F::FAI_GOAL, F::RACING, F::AAT, F::MAT, F::MIXED, F::TOURING,
];
const PS: [P; 19] = [
    P::START_SECTOR, P::START_LINE, P::START_CYLINDER, P::FAI_SECTOR, P::CUSTOM_KEYHOLE, P::DAEC_KEYHOLE,
    P::BGAFIXEDCOURSE_SECTOR, P::BGAENHANCEDOPTION_SECTOR, P::AST_CYLINDER, P::MAT_CYLINDER, P::AAT_CYLINDER,
    P::AAT_SEGMENT, P::FINISH_SECTOR, P::FINISH_LINE, P::FINISH_CYLINDER, P::START_BGA, P::AAT_ANNULAR_SECTOR,
    P::SYMMETRIC_QUADRANT, P::AAT_KEYHOLE,
];

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        let n: u32 = f[1].parse().unwrap_or(0);
        let mut o = String::new();
        match f[0] {
            "tf" => {
                let t = FS[n as usize];
                o.push_str(&format!(
                    "F {} {}",
                    hx(ordered_task_factory_name(t).as_bytes()),
                    hx(ordered_task_factory_description(t).as_bytes())
                ));
            }
            "tp" => {
                let t = PS[n as usize];
                o.push_str(&format!(
                    "P {} {}",
                    hx(ordered_task_point_name(t).as_bytes()),
                    hx(ordered_task_point_description(t).as_bytes())
                ));
            }
            "val" => o.push_str(&format!("V {}", hx(get_task_validation_errors(TaskValidationErrorSet(n)).as_bytes()))),
            _ => {}
        }
        writeln!(out, "{}", o).unwrap();
    }
}
