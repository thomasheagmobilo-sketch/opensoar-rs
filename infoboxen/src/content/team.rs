// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Team.cpp: Update-Funktionen Team-Code, Peilung, Peilungsdifferenz, Entfernung. NICHT übersetzt:
//! HandleKey (FLARM-Auswahl per Taste), Dialog/Panel.
use crate::data::InfoBoxData;
use computer::settings::TeamCodeSettings;
use computer::state::{DerivedInfo, MoreData};


/// C-String bis zur NUL-Marke
fn cstr(b: &[u8]) -> &[u8] {
    &b[..b.iter().position(|&x| x == 0).unwrap_or(b.len())]
}

/// InfoBoxContentTeamCode::Update
pub fn update_team_code(data: &mut InfoBoxData, settings: &TeamCodeSettings, calc: &DerivedInfo) {
    if settings.team_code_reference_waypoint == 0 {
        data.set_invalid();
        return;
    }
    // Set Value
    data.set_value(calc.team.own_teammate_code.get_code());
    // Set Comment
    if calc.team.flarm_teammate_code.is_defined() {
        data.set_comment(calc.team.flarm_teammate_code.get_code());
        data.set_comment_color(if calc.team.flarm_teammate_code_current { 2 } else { 1 });
    } else if settings.team_code.is_defined() {
        data.set_comment(settings.team_code.get_code());
        data.set_comment_color(0);
    } else {
        data.set_comment_invalid();
    }
}

/// Gemeinsamer Kommentarteil: Rufzeichen des verfolgten Seglers
fn comment_callsign(data: &mut InfoBoxData, settings: &TeamCodeSettings) {
    if settings.team_flarm_id == 0 {
        data.set_comment_invalid();
    } else if !cstr(&settings.team_flarm_callsign).is_empty() {
        data.set_comment(cstr(&settings.team_flarm_callsign));
    } else {
        data.set_comment(b"???");
    }
}

/// Farbe nach Sichtbarkeit des verfolgten Seglers in der FLARM-Liste
fn color_in_traffic(data: &mut InfoBoxData, settings: &TeamCodeSettings, basic: &MoreData) {
    let found = basic.flarm.traffic.find_traffic(settings.team_flarm_id).is_some();
    data.set_comment_color(if found { 2 } else { 1 });
}

/// UpdateInfoBoxTeamBearing
pub fn update_team_bearing(data: &mut InfoBoxData, settings: &TeamCodeSettings, basic: &MoreData, calc: &DerivedInfo) {
    if calc.team.teammate_available {
        data.set_value_angle(calc.team.teammate_vector.bearing, b"");
    } else {
        data.set_value_invalid();
    }
    comment_callsign(data, settings);
    color_in_traffic(data, settings, basic);
}

/// UpdateInfoBoxTeamBearingDiff
pub fn update_team_bearing_diff(data: &mut InfoBoxData, settings: &TeamCodeSettings, basic: &MoreData, calc: &DerivedInfo) {
    if calc.team.teammate_available && basic.track_available.is_valid() {
        data.set_value_from_bearing_difference(calc.team.teammate_vector.bearing - basic.track);
    } else {
        data.set_value_invalid();
    }
    comment_callsign(data, settings);
    color_in_traffic(data, settings, basic);
}

/// UpdateInfoBoxTeamDistance
pub fn update_team_distance(data: &mut InfoBoxData, settings: &TeamCodeSettings, calc: &DerivedInfo) {
    if calc.team.teammate_available {
        data.set_value_from_distance(calc.team.teammate_vector.distance);
    } else {
        data.set_value_invalid();
    }
    comment_callsign(data, settings);
    data.set_comment_color(if calc.team.flarm_teammate_code_current { 2 } else { 1 });
}
