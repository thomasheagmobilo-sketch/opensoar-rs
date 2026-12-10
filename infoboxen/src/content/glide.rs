// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Glide.cpp.
use crate::data::InfoBoxData;
use computer::state::{DerivedInfo, MoreData};
use engine_glide::util::gradient::gradient_valid;

/// UpdateInfoBoxGRInstant
pub fn update_gr_instant(data: &mut InfoBoxData, calc: &DerivedInfo) {
    if !gradient_valid(calc.vario.gr) {
        data.set_invalid();
        return;
    }
    data.set_value_from_glide_ratio(calc.vario.gr);
}

/// UpdateInfoBoxGRCruise
pub fn update_gr_cruise(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    if !gradient_valid(calc.vario.cruise_gr) {
        data.set_invalid();
        return;
    }
    data.set_value_from_glide_ratio(calc.vario.cruise_gr);
    if basic.location_available.is_valid() {
        data.set_comment_from_distance(basic.location.distance_s(&calc.circling_info.cruise_start_location));
    } else {
        data.set_comment_invalid();
    }
}

/// UpdateInfoBoxGRAvg
pub fn update_gr_avg(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let a = calc.vario.average_gr;
    if a == 0.0 {
        data.set_invalid();
        return;
    }
    if a < 0.0 {
        data.set_value(b"^^^");
    } else if !gradient_valid(a) {
        data.set_value(b"+++");
    } else {
        data.set_value_from_glide_ratio(a);
    }
}

/// UpdateInfoBoxLDVario
pub fn update_ld_vario(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    if !gradient_valid(calc.vario.ld_vario) || !basic.total_energy_vario_available.is_valid() || !basic.airspeed_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_glide_ratio(calc.vario.ld_vario);
}
