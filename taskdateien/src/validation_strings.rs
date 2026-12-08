// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `Task/ValidationErrorStrings.cpp`. `gettext` ist hier die Identität.

use engine_task::ordered::validation_error::{TaskValidationErrorSet, TaskValidationErrorType};

/// `MAX_PATH` (src/unix/windef.h): Länge des statischen Puffers des Originals.
const MAX_PATH: usize = 4096;

const VALIDATION_ERROR_STRINGS: [&str; 12] = [
    "No valid start",
    "No valid finish",
    "Task not closed",
    "All turnpoints not the same type",
    "Incorrect number of turnpoints",
    "Too many turnpoints",
    "Not enough turnpoints",
    "Turnpoints not unique",
    "Empty task",
    "non-FAI turn points",
    "non-MAT turn points",
    "Wrong shape",
];

/// `getTaskValidationErrors`: die Meldungen der gesetzten Fehler, je mit "\n" abgeschlossen. Passt eine Meldung nicht
/// mehr in den Puffer (`strlen(err) + strlen(current) + 1 < MAX_PATH`), entfällt sie.
pub fn get_task_validation_errors(v: TaskValidationErrorSet) -> String {
    errors_with_limit(v, MAX_PATH)
}

fn errors_with_limit(v: TaskValidationErrorSet, limit: usize) -> String {
    let mut err = String::new();
    for (i, current) in VALIDATION_ERROR_STRINGS.iter().enumerate().take(TaskValidationErrorType::COUNT as usize) {
        if v.bits() & (1u32 << i) == 0 {
            continue;
        }
        if err.len() + current.len() + 1 < limit {
            err.push_str(current);
            err.push('\n');
        }
    }
    err
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puffergrenze_laesst_zu_lange_meldung_weg() {
        let alle = TaskValidationErrorSet(0xFFF);
        let voll = errors_with_limit(alle, MAX_PATH);
        assert!(voll.starts_with("No valid start\nNo valid finish\n") && voll.ends_with("Wrong shape\n"));
        // "No valid start" (14) + 1 + 0 < 16 passt, "No valid finish" (15) + 15 + 1 = 31 nicht mehr
        assert_eq!(errors_with_limit(alle, 16), "No valid start\n");
        // genau an der Grenze: 14 + 0 + 1 < 15 passt, 14 + 0 + 1 < 14 nicht
        assert_eq!(errors_with_limit(TaskValidationErrorSet(1), 16), "No valid start\n");
        assert_eq!(errors_with_limit(TaskValidationErrorSet(1), 15), "");
    }

    #[test]
    fn leere_menge_gibt_leeren_text() {
        assert_eq!(get_task_validation_errors(TaskValidationErrorSet(0)), "");
    }
}
