// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Task.cpp (nur Update-Texte; ohne Panel, Details-Dialog und OnCustomPaint).
//! Der aktive Wegpunkt kommt vom Aufrufer (`ProtectedTaskManager::get_active_waypoint`), die aktuelle Zeit (nur Start-PEV-Zweig)
//! ebenfalls, damit nichts von der Systemzeit abhängt. `show_95` ist `MapSettings::show_95_percent_rule_helpers`.
use crate::data::{InfoBoxData, fmt_i};
use basis_core::time::date_time::time_str;
use basis_core::time::rough_time::RoughTime;
use basis_core::TimeStamp;
use computer::settings::ComputerSettings;
use computer::state::{DerivedInfo, MoreData};
use einheiten::user_units::format_user_distance_smart;
use engine_glide::glide_solvers::glide_result::GlideResult;
use engine_glide::util::gradient::gradient_valid;
use engine_task::stats::task_stats::TaskStats;
use engine_task::waypoint::Waypoint;
use geo_core::GeoVector;

fn two(v: i64) -> Vec<u8> {
    fmt_i(2, v)
}

/// "{:02}:{:02}"
fn hhmm(a: i64, b: i64) -> Vec<u8> {
    let mut s = two(a);
    s.push(b':');
    s.extend_from_slice(&two(b));
    s
}

fn color(inside_oz: bool, inside: u32, outside: u32) -> u32 {
    if inside_oz { inside } else { outside }
}

/// UpdateInfoBoxBearing
pub fn update_bearing(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    let v: &GeoVector = &ts.current_leg.vector_remaining;
    if !ts.task_valid || !v.is_valid() || v.distance <= 10.0 {
        data.set_invalid();
        return;
    }
    data.set_value_angle(v.bearing, b"");
    data.set_value_color(color(ts.inside_oz, 3, 5));
}

/// UpdateInfoBoxBearingDiff
pub fn update_bearing_diff(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    let v = &ts.current_leg.vector_remaining;
    if !basic.track_available.is_valid() || !ts.task_valid || !v.is_valid() || v.distance <= 10.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_bearing_difference(v.bearing - basic.track);
    data.set_value_color(color(ts.inside_oz, 3, 0));
}

/// UpdateInfoBoxRadial
pub fn update_radial(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    let v = &ts.current_leg.vector_remaining;
    if !ts.task_valid || !v.is_valid() || v.distance <= 10.0 {
        data.set_invalid();
        return;
    }
    data.set_value_angle(v.bearing.reciprocal(), b"");
    data.set_value_color(color(ts.inside_oz, 3, 5));
    data.set_comment_from_distance(v.distance);
}

/// InfoBoxContentNextWaypoint::Update
pub fn update_next_waypoint(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, way_point: Option<&Waypoint>) {
    let Some(wp) = way_point else {
        data.set_title(b"Next");
        data.set_invalid();
        return;
    };
    data.set_title(&wp.name);
    if wp.radio_khz != 0 {
        let freq = wp.radio_khz as i64;
        let mut s = fmt_i(0, freq / 1000);
        s.push(b'.');
        s.extend_from_slice(&fmt_i(3, freq % 1000));
        s.push(b' ');
        s.extend_from_slice(&wp.comment);
        data.fmt_comment(&s);
    } else {
        data.set_comment(&wp.comment);
    }
    let ts = &calc.task_stats;
    let solution_remaining: &GlideResult = &ts.current_leg.solution_remaining;
    let v = &ts.current_leg.vector_remaining;
    if !basic.track_available.is_valid() || !ts.task_valid || !v.is_valid() {
        data.set_value_invalid();
        return;
    }
    data.set_value_from_bearing_difference(v.bearing - basic.track);
    data.set_value_color(if solution_remaining.is_final_glide() { 2 } else { 5 });
}

/// UpdateInfoBoxNextDistance
pub fn update_next_distance(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, way_point: Option<&Waypoint>) {
    match way_point {
        None => data.set_title(b"WP Dist"),
        Some(wp) => data.set_title(&wp.name),
    }
    let ts = &calc.task_stats;
    let v = &ts.current_leg.vector_remaining;
    if !ts.task_valid || !v.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_distance(v.distance);
    data.set_value_color(color(ts.inside_oz, 3, 5));
    if basic.track_available.is_valid() {
        data.set_comment_from_bearing_difference(v.bearing - basic.track);
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxNextDistanceNominal
pub fn update_next_distance_nominal(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, way_point: Option<&Waypoint>) {
    let Some(wp) = way_point else {
        data.set_invalid();
        return;
    };
    let ts = &calc.task_stats;
    if !ts.task_valid || !basic.location_available.is_valid() {
        data.set_invalid();
        return;
    }
    let vector = GeoVector::from_points(&basic.location, &wp.location);
    if !vector.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_distance(vector.distance);
    data.set_value_color(color(ts.inside_oz, 3, 5));
    data.set_comment_angle(vector.bearing, b"");
}

/// UpdateInfoBoxNextETE
pub fn update_next_ete(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.current_leg.is_achievable() {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines(ts.current_leg.time_remaining_now as i64);
    data.set_value_color(5);
}

/// Gemeinsamer Teil von UpdateInfoBoxNextETA/FinalETA: HH:MM im Wert, SS im Kommentar
fn set_eta(data: &mut InfoBoxData, calc: &DerivedInfo, elapsed: f64) {
    let t = calc.date_time_local.time.add_seconds(elapsed as i64);
    data.fmt_value(&hhmm(t.hour as i64, t.minute as i64));
    data.fmt_comment(&two(t.second as i64));
}

/// UpdateInfoBoxNextETA
pub fn update_next_eta(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.current_leg.is_achievable() || !calc.date_time_local.time.is_plausible() {
        data.set_invalid();
        return;
    }
    set_eta(data, calc, ts.current_leg.solution_remaining.time_elapsed);
    data.set_value_color(5);
}

/// SetValueFromAltDiff (static)
fn set_value_from_alt_diff(data: &mut InfoBoxData, ts: &TaskStats, solution: &GlideResult, settings: &ComputerSettings) {
    if !ts.task_valid || !solution.is_achievable() {
        data.set_invalid();
        return;
    }
    let altitude_difference = solution.select_altitude_difference(&settings.task.glide);
    data.set_value_from_arrival(altitude_difference);
}

/// UpdateInfoBoxNextAltitudeDiff
pub fn update_next_altitude_diff(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    let ts = &calc.task_stats;
    set_value_from_alt_diff(data, ts, &ts.current_leg.solution_remaining, settings);
    data.set_value_color(5);
}

/// UpdateInfoBoxNextMC0AltitudeDiff
pub fn update_next_mc0_altitude_diff(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    let ts = &calc.task_stats;
    set_value_from_alt_diff(data, ts, &ts.current_leg.solution_mc0, settings);
    data.set_value_color(5);
}

/// UpdateInfoBoxNextAltitudeRequire
pub fn update_next_altitude_require(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    let next = &ts.current_leg.solution_remaining;
    if !ts.task_valid || !next.is_achievable() {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(next.get_required_altitude());
    data.set_value_color(5);
}

/// UpdateInfoBoxNextAltitudeArrival
pub fn update_next_altitude_arrival(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    let next = &ts.current_leg.solution_remaining;
    if !basic.nav_altitude_available() || !ts.task_valid || !next.is_achievable() {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(next.get_arrival_altitude(basic.nav_altitude));
    data.set_value_color(5);
}

/// Gemeinsamer Teil von UpdateInfoBoxNextGR/FinalGR
fn set_gr(data: &mut InfoBoxData, gradient: f64) {
    if gradient <= 0.0 {
        data.set_value(b"+++");
        return;
    }
    if gradient_valid(gradient) {
        data.set_value_from_glide_ratio(gradient);
    } else {
        data.set_invalid();
    }
}

/// UpdateInfoBoxNextGR
pub fn update_next_gr(data: &mut InfoBoxData, calc: &DerivedInfo) {
    data.set_value_color(5);
    if !calc.task_stats.task_valid {
        data.set_invalid();
        return;
    }
    set_gr(data, calc.task_stats.current_leg.gradient);
}

/// UpdateInfoBoxFinalDistance
pub fn update_final_distance(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.current_leg.vector_remaining.is_valid() || !ts.total.remaining.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_distance(if ts.task_finished {
        ts.current_leg.vector_remaining.distance
    } else {
        ts.total.remaining.get_distance()
    });
}

/// UpdateInfoBoxFinalETE
pub fn update_final_ete(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.total.is_achievable() {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines(ts.total.time_remaining_now as i64);
}

/// UpdateInfoBoxFinalETA
pub fn update_final_eta(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.total.is_achievable() || !calc.date_time_local.time.is_plausible() {
        data.set_invalid();
        return;
    }
    set_eta(data, calc, ts.total.solution_remaining.time_elapsed);
}

/// UpdateInfoBoxFinalAltitudeDiff
pub fn update_final_altitude_diff(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    let ts = &calc.task_stats;
    set_value_from_alt_diff(data, ts, &ts.total.solution_remaining, settings);
}

/// UpdateInfoBoxFinalMC0AltitudeDiff
pub fn update_final_mc0_altitude_diff(data: &mut InfoBoxData, calc: &DerivedInfo, settings: &ComputerSettings) {
    let ts = &calc.task_stats;
    set_value_from_alt_diff(data, ts, &ts.total.solution_mc0, settings);
}

/// UpdateInfoBoxFinalAltitudeRequire
pub fn update_final_altitude_require(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.total.solution_remaining.is_ok() {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(ts.total.solution_remaining.get_required_altitude());
}

/// UpdateInfoBoxTaskSpeed
pub fn update_task_speed(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.total.travelled.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(ts.total.travelled.get_speed(), true);
}

/// UpdateInfoBoxTaskSpeedAchieved
pub fn update_task_speed_achieved(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.total.remaining_effective.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(ts.total.remaining_effective.get_speed(), true);
}

/// UpdateInfoBoxTaskSpeedInstant
pub fn update_task_speed_instant(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || ts.inst_speed_fast < 0.0 || ts.inst_speed_slow < 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(ts.inst_speed_fast, true);
    data.set_comment_from_task_speed(ts.inst_speed_slow, false);
}

/// UpdateInfoBoxTaskSpeedHour
pub fn update_task_speed_hour(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let window = &calc.task_stats.last_hour;
    if !window.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(window.speed, true);
}

/// UpdateInfoBoxTaskSpeedEst
pub fn update_task_speed_est(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.total.planned.is_defined() || !ts.total.is_achievable() {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(ts.total.planned.get_speed(), true);
}

/// UpdateInfoBoxFinalGR
pub fn update_final_gr(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid {
        data.set_invalid();
        return;
    }
    set_gr(data, ts.total.gradient);
}

/// UpdateInfoBoxTaskAATime
pub fn update_task_aat_time(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    if !ts.has_targets || !ts.total.is_achievable() {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines(cs.aat_time_remaining as i64);
    data.set_value_color(if cs.aat_time_remaining < 0.0 { 1 } else { 0 });
}

/// UpdateInfoBoxTaskAATimeDelta
pub fn update_task_aat_time_delta(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    if !ts.has_targets || !ts.total.is_achievable() {
        data.set_invalid();
        return;
    }
    let diff = ts.total.time_remaining_start - cs.aat_time_remaining;
    data.set_value_from_time_two_lines(diff as i64);
    data.set_value_color(if diff < 0.0 {
        1
    } else if ts.total.time_remaining_start > cs.aat_time_remaining + 300.0 {
        2
    } else {
        0
    });
}

/// UpdateInfoBoxTaskAADistance
pub fn update_task_aat_distance(data: &mut InfoBoxData, calc: &DerivedInfo, show_95: bool) {
    let ts = &calc.ordered_task_stats;
    if !ts.has_targets || !ts.total.planned.is_defined() {
        data.set_invalid();
        data.set_comment_invalid();
        data.set_all_colors(0);
        return;
    }
    let distance = ts.total.planned.get_distance();
    data.set_value_from_distance(distance);
    if show_95 {
        let fraction_total = distance / ts.distance_max_total;
        data.set_comment_from_percent(fraction_total * 100.0);
        if fraction_total > 0.95 {
            data.set_all_colors(3);
        } else if fraction_total > 0.85 {
            data.set_all_colors(4);
        } else {
            data.set_all_colors(0);
        }
    } else {
        data.set_comment_invalid();
        data.set_all_colors(0);
    }
}

/// UpdateInfoBoxTaskAADistanceMax
pub fn update_task_aat_distance_max(data: &mut InfoBoxData, calc: &DerivedInfo, show_95: bool) {
    let ts = &calc.ordered_task_stats;
    if !ts.has_targets {
        data.set_invalid();
        data.set_comment_invalid();
        return;
    }
    data.set_value_from_distance(ts.distance_max);
    if show_95 {
        let distance = format_user_distance_smart(0.95 * ts.distance_max_total, true, 0.0, 100.0);
        let mut comment = b"95% ".to_vec();
        comment.extend_from_slice(&distance);
        data.set_comment(&comment);
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxTaskAADistanceMin
pub fn update_task_aat_distance_min(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.ordered_task_stats;
    if !ts.has_targets {
        data.set_invalid();
        return;
    }
    data.set_value_from_distance(ts.distance_min);
}

/// UpdateInfoBoxTaskAASpeed
pub fn update_task_aat_speed(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    if !ts.has_targets || cs.aat_speed_target <= 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(cs.aat_speed_target, true);
}

/// UpdateInfoBoxTaskAASpeedMax
pub fn update_task_aat_speed_max(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    if !ts.has_targets || cs.aat_speed_max <= 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(cs.aat_speed_max, true);
}

/// UpdateInfoBoxTaskAASpeedMin
pub fn update_task_aat_speed_min(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    if !ts.has_targets || !ts.task_valid || cs.aat_speed_min <= 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_task_speed(cs.aat_speed_min, true);
}

/// UpdateInfoBoxTaskTimeUnderMaxHeight; `max_height` = GetOrderedTaskSettings().start_constraints.max_height
/// (der Aufrufer liest sie aus dem ProtectedTaskManager, der hier vorhanden sein muss wie im Original)
pub fn update_task_time_under_max_height(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, max_height: f64) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    if !ts.task_valid || max_height <= 0.0 || !cs.time_under_start_max_height.is_defined() {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines((basic.time - cs.time_under_start_max_height) as i64);
    data.set_comment(b"Time Below");
}

/// UpdateInfoBoxNextETEVMG
pub fn update_next_ete_vmg(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !basic.ground_speed_available.is_valid() || !ts.task_valid || !ts.current_leg.remaining.is_defined() {
        data.set_invalid();
        return;
    }
    let d = ts.current_leg.remaining.get_distance();
    let v = basic.ground_speed;
    if !ts.task_valid || v <= 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines((d / v) as i64);
    data.set_value_color(5);
}

/// UpdateInfoBoxNextETAVMG
pub fn update_next_eta_vmg(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !basic.ground_speed_available.is_valid() || !ts.task_valid || !ts.current_leg.remaining.is_defined() {
        data.set_invalid();
        return;
    }
    let d = ts.current_leg.remaining.get_distance();
    let v = basic.ground_speed;
    if !ts.task_valid || v <= 0.0 {
        data.set_invalid();
        return;
    }
    if calc.date_time_local.time.is_plausible() {
        let t = calc.date_time_local.time.add_seconds((d / v) as i64);
        data.fmt_value(&hhmm(t.hour as i64, t.minute as i64));
        data.fmt_comment(&two(t.second as i64));
    }
    data.set_value_color(5);
}

/// UpdateInfoBoxFinalETEVMG
pub fn update_final_ete_vmg(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !basic.ground_speed_available.is_valid() || !ts.task_valid || !ts.total.remaining.is_defined() {
        data.set_invalid();
        return;
    }
    let d = ts.total.remaining.get_distance();
    let v = basic.ground_speed;
    if !ts.task_valid || v <= 0.0 {
        data.set_invalid();
        return;
    }
    data.set_value_from_time_two_lines((d / v) as i64);
}

/// UpdateInfoBoxCruiseEfficiency
pub fn update_cruise_efficiency(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let ts = &calc.task_stats;
    if !ts.task_valid || !ts.start.has_started() {
        data.set_invalid();
        return;
    }
    data.set_value_from_percent(ts.cruise_efficiency * 100.0);
    data.set_comment_from_vertical_speed(ts.effective_mc, false);
}

/// SecondsUntil (static)
fn seconds_until(now: TimeStamp, until: RoughTime) -> u32 {
    let mut d = until.to_stamp() - now;
    if d < 0.0 {
        d += 86400.0;
    }
    d as u32
}

/// UpdateInfoBoxStartOpen (static, mit is_arrival); `now` = DateTime::now() (nur Start-PEV-Zweig)
fn update_start_open_impl(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, is_arrival: bool, now: i64) {
    let ts = &calc.ordered_task_stats;
    let cs = &calc.common_stats;
    let open = &cs.start_open_time_span;
    let pev_start = cs.pev_start;
    let pev_open = cs.pev_open;
    let pev_closed = cs.pev_closed;

    data.set_value_color(0);
    if !basic.time_available.is_valid() || !ts.task_valid || cs.ordered_summary.active != 0 {
        data.set_invalid();
        return;
    }

    if pev_start == 0 || pev_closed == 0 || pev_open == 0 {
        if !open.is_defined() {
            data.set_invalid();
            return;
        }
        let time_s = basic.time + if is_arrival { calc.ordered_task_stats.current_leg.solution_remaining.time_elapsed } else { 0.0 };
        let time_r = RoughTime::from_stamp(time_s);
        if open.has_ended(time_r) {
            data.set_value_invalid();
            data.set_comment(b"Closed");
        } else if open.has_begun(time_r) {
            if open.end.is_valid() {
                let mut seconds = seconds_until(time_s, open.end);
                seconds %= 3600 * 24;
                data.fmt_value(&hhmm((seconds / 60) as i64, (seconds % 60) as i64));
                data.set_value_color(3);
            } else {
                data.set_value_invalid();
            }
            data.set_comment(b"Open");
        } else {
            let seconds = seconds_until(time_s, open.start);
            data.fmt_value(&hhmm((seconds / 60) as i64, (seconds % 60) as i64));
            data.set_value_color(2);
            data.set_comment(b"Waiting");
        }
        return;
    }

    let mut t = now;
    if is_arrival {
        t = (t as f64 + calc.ordered_task_stats.current_leg.solution_remaining.time_elapsed.round()) as i64;
    }
    let new_title: &[u8];
    if pev_closed + 20 * 60 < t || pev_start + 2 * 60 * 60 < t {
        data.set_value_invalid();
        new_title = b"PEV Invalid";
    } else if pev_closed < t {
        data.set_value_invalid();
        new_title = b"PEV Closed";
    } else if pev_open < t {
        let seconds = (pev_closed - t) as u32;
        data.fmt_value(&hhmm((seconds / 60) as i64, (seconds % 60) as i64));
        data.set_value_color(3);
        new_title = b"PEV Open";
    } else {
        // pev_open >= t (der letzte else-Zweig des Originals ist unerreichbar)
        let seconds = (pev_open - t) as u32;
        data.fmt_value(&hhmm((seconds / 60) as i64, (seconds % 60) as i64));
        data.set_value_color(2);
        new_title = b"PEV Wait";
    }
    if is_arrival {
        data.set_comment(new_title);
    } else {
        data.set_title(new_title);
    }

    if !is_arrival {
        if pev_start > 0 {
            let mut s = b"PEV: ".to_vec();
            s.extend_from_slice(time_str(pev_start, "%H:%M:%S").as_bytes());
            data.set_comment(&s);
        } else {
            data.set_comment(b"Invalid");
        }
    }
}

/// UpdateInfoBoxStartOpen
pub fn update_start_open(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, now: i64) {
    update_start_open_impl(data, basic, calc, false, now);
}

/// UpdateInfoBoxStartOpenArrival
pub fn update_start_open_arrival(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, now: i64) {
    update_start_open_impl(data, basic, calc, true, now);
}

/// InfoBoxContentNextArrow::Update
pub fn update_next_arrow(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo, way_point: Option<&Waypoint>) {
    let ts = &calc.task_stats;
    let v = &ts.current_leg.vector_remaining;
    let distance_valid = ts.task_valid && v.is_valid();
    let angle_valid = distance_valid && basic.track_available.is_valid();
    match way_point {
        None => data.set_title(b"Next arrow"),
        Some(wp) => data.set_title(&wp.name),
    }
    if angle_valid {
        data.set_custom(basic.track_available.to_integer() as u64);
    } else {
        data.set_invalid();
    }
    if distance_valid {
        data.set_comment_from_distance(v.distance);
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoTaskETAorAATdT
pub fn update_task_eta_or_aat_dt(data: &mut InfoBoxData, calc: &DerivedInfo) {
    update_final_eta(data, calc);
    if calc.ordered_task_stats.has_targets {
        let eta_text = data.value;
        update_task_aat_time_delta(data, calc);
        data.set_comment(eta_text.get());
        data.set_title(b"AAT delta time");
    } else {
        data.set_title(b"Task arrival time");
    }
}
