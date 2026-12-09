// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Alternate.cpp: Update-Funktionen Ausweichplatz (Name/Peilung und Gleitzahl). NICHT übersetzt:
//! Dialog/Panel. `alternates` ist `lease->GetAlternates()` des geschützten Aufgabenverwalters, `None` ohne Verwalter.
use crate::data::InfoBoxData;
use computer::state::MoreData;
use engine_glide::util::gradient::{angle_to_gradient, gradient_valid};
use engine_task::unordered::alternate_task::{AlternateList, AlternatePoint};

/// Gemeinsamer Anfang: `index` (unsigned, 32 Bit) auf die Listenlänge begrenzen, Eintrag wählen
fn select(alternates: &AlternateList, index: &mut u32) -> Option<usize> {
    if !alternates.is_empty() {
        if *index as usize >= alternates.len() {
            *index = (alternates.len() - 1) as u32;
        }
        Some(*index as usize)
    } else {
        None
    }
}

fn point(alternates: &AlternateList, sel: Option<usize>) -> Option<&AlternatePoint> {
    sel.map(|i| &alternates[i])
}

/// InfoBoxContentAlternateName::Update
pub fn update_alternate_name(data: &mut InfoBoxData, mut index: u32, alternates: Option<&AlternateList>, basic: &MoreData) {
    let Some(alternates) = alternates else {
        data.set_invalid();
        return;
    };
    let sel = select(alternates, &mut index);
    let alternate = point(alternates, sel);

    data.fmt_title(format!("Altn {}", index.wrapping_add(1)).as_bytes());

    let Some(alternate) = alternate else {
        data.set_invalid();
        return;
    };
    if !basic.track_available.is_valid() {
        data.set_invalid();
        return;
    }

    data.set_comment(&alternate.waypoint.name);

    // Set Value
    let value = alternate.solution.vector.bearing - basic.track;
    data.set_value_from_bearing_difference(value);

    // Set Color (blue/black)
    data.set_value_color(if alternate.solution.is_final_glide() { 2 } else { 0 });
}

/// InfoBoxContentAlternateGR::Update
pub fn update_alternate_gr(data: &mut InfoBoxData, mut index: u32, alternates: Option<&AlternateList>) {
    let Some(alternates) = alternates else {
        data.set_invalid();
        return;
    };
    let sel = select(alternates, &mut index);
    let alternate = point(alternates, sel);

    data.fmt_title(format!("Altn {} GR", index.wrapping_add(1)).as_bytes());

    let Some(alternate) = alternate else {
        data.set_invalid();
        return;
    };

    data.set_comment(&alternate.waypoint.name);

    let gradient = angle_to_gradient(alternate.solution.destination_angle_ground());

    if gradient < 0.0 {
        data.set_value_color(0);
        data.set_value(b"+++");
        return;
    }
    if gradient_valid(gradient) {
        data.set_value_from_glide_ratio(gradient);
    } else {
        data.set_invalid();
    }

    // Set Color (blue/black)
    data.set_value_color(if alternate.solution.is_final_glide() { 2 } else { 0 });
}
