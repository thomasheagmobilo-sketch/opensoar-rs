// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/Content/Terrain.cpp.
use crate::data::InfoBoxData;
use computer::state::{DerivedInfo, MoreData};

/// UpdateInfoBoxTerrainHeight
pub fn update_terrain_height(data: &mut InfoBoxData, calc: &DerivedInfo) {
    let t = &calc.terrain;
    if !t.terrain_valid {
        data.set_invalid();
        return;
    }
    data.set_value_from_altitude(t.terrain_altitude);
    data.set_comment_from_alternate_altitude(t.terrain_altitude);
}

/// UpdateInfoBoxTerrainCollision
pub fn update_terrain_collision(data: &mut InfoBoxData, basic: &MoreData, calc: &DerivedInfo) {
    if !basic.location_available.is_valid() || !calc.terrain.terrain_warning_location.is_valid() {
        data.set_invalid();
        return;
    }
    let distance = basic.location.distance_s(&calc.terrain.terrain_warning_location);
    data.set_value_from_distance(distance);
}
