// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Direction.cpp (ohne HandleKey).
use crate::data::InfoBoxData;
use computer::state::MoreData;

/// InfoBoxContentTrack::Update
pub fn update_track(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.track_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_angle(basic.track, b"");
}

/// InfoBoxDrift::Update
pub fn update_drift(data: &mut InfoBoxData, basic: &MoreData) {
    if !basic.track_available.is_valid() && !basic.attitude.heading_available.is_valid() {
        data.set_invalid();
        return;
    }
    data.set_value_from_bearing_difference(basic.track - basic.attitude.heading);
}
