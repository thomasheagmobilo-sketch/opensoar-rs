// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Contest.cpp: Update-Funktionen Wettbewerbs-Strecke und -Geschwindigkeit. NICHT übersetzt: Analyse-Dialog/Panel.
use crate::data::{InfoBoxData, fmt_f};
use computer::settings::ComputerSettings;
use computer::state::DerivedInfo;
use engine_contest::contest_result::ContestResult;
use engine_contest::settings::Contest;

/// Gemeinsamer Anfang beider Update-Funktionen: Ergebnis des Wettbewerbs oder `None` (dann ist `data` ungültig gesetzt).
fn result(
    data: &mut InfoBoxData,
    settings: &ComputerSettings,
    calc: &DerivedInfo,
    has_task_manager: bool,
) -> Option<ContestResult> {
    if !settings.contest.enable || !has_task_manager {
        data.set_invalid();
        return None;
    }
    let result_index = if settings.contest.contest == Contest::OLC_LEAGUE { 0 } else { -1 };
    let r = calc.contest_stats.get_result(result_index);
    if r.score < 1.0 {
        data.set_invalid();
        return None;
    }
    Some(*r)
}

/// `FmtComment("{:.1f} pts", score)`
fn comment_points(data: &mut InfoBoxData, score: f64) {
    let mut s = fmt_f(0, 1, score);
    s.extend_from_slice(b" pts");
    data.fmt_comment(&s);
}

/// InfoBoxContentContest::Update
pub fn update_contest(data: &mut InfoBoxData, settings: &ComputerSettings, calc: &DerivedInfo, has_task_manager: bool) {
    let Some(r) = result(data, settings, calc, has_task_manager) else { return };
    data.set_value_from_distance(r.distance);
    comment_points(data, r.score);
}

/// InfoBoxContentContestSpeed::Update
pub fn update_contest_speed(data: &mut InfoBoxData, settings: &ComputerSettings, calc: &DerivedInfo, has_task_manager: bool) {
    let Some(r) = result(data, settings, calc, has_task_manager) else { return };
    data.set_value_from_task_speed(r.get_speed(), true);
    comment_points(data, r.score);
}
