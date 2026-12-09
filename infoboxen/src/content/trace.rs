// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Trace.cpp (nur die Update-Teile; Zeichnen, Dialog und Panel gehören nicht dazu).
use crate::data::InfoBoxData;
use computer::state::MoreData;
use einheiten::user_units::format_user_altitude;
use engine_glide::navigation::trace_history::{TraceHistory, TraceVariableHistory};
use engine_glide::navigation::Validity;

/// InfoBoxContentSpark::SetVSpeedComment
fn set_vspeed_comment(data: &mut InfoBoxData, var: &TraceVariableHistory, validity: &Validity) {
    if var.is_empty() {
        return;
    }
    data.set_comment_from_vertical_speed(var.last(), true);
    data.set_custom(validity.to_integer());
}

/// InfoBoxContentVarioSpark::Update
pub fn update_vario_spark(data: &mut InfoBoxData, h: &TraceHistory) {
    set_vspeed_comment(data, &h.brutto_vario, &h.vario_available);
}

/// InfoBoxContentNettoVarioSpark::Update
pub fn update_netto_vario_spark(data: &mut InfoBoxData, h: &TraceHistory) {
    set_vspeed_comment(data, &h.netto_vario, &h.vario_available);
}

/// InfoBoxContentCirclingAverageSpark::Update
pub fn update_circling_average_spark(data: &mut InfoBoxData, h: &TraceHistory) {
    set_vspeed_comment(data, &h.circling_average, &h.circling_available);
}

/// InfoBoxContentBarogram::Update
pub fn update_barogram(data: &mut InfoBoxData, basic: &MoreData) {
    if basic.nav_altitude_available() {
        data.set_comment(&format_user_altitude(basic.nav_altitude, true));
    } else {
        data.set_comment_invalid();
    }

    // TODO im Original: passende Kennung verwenden
    data.set_custom(
        (basic.location_available.to_integer()
            + basic.gps_altitude_available.to_integer()
            + basic.baro_altitude_available.to_integer()
            + basic.pressure_altitude_available.to_integer()
            + basic.static_pressure_available.to_integer()) as u64,
    );
}

/// InfoBoxContentThermalBand::Update
pub fn update_thermal_band(data: &mut InfoBoxData, basic: &MoreData) {
    data.set_custom(basic.location_available.to_integer() as u64);
}

/// InfoBoxContentTaskProgress::Update
pub fn update_task_progress(data: &mut InfoBoxData, basic: &MoreData) {
    // TODO im Original: passende Kennung verwenden
    data.set_custom(basic.location_available.to_integer() as u64);
}
