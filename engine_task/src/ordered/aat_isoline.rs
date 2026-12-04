// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use geo_core::flat::FlatProjection;
use geo_core::GeoEllipse;

use super::ordered_task_point::OrderedTaskPoint;

/// `AATIsoline`: Ellipse mit Brennpunkten Vorgänger/Nachfolger (jeweils verbleibender Ort)
/// durch den Zielort.
pub struct AatIsoline {
    pub(crate) ell: GeoEllipse,
}

impl AatIsoline {
    pub fn new(ap: &OrderedTaskPoint, projection: &FlatProjection) -> Self {
        let previous = ap.get_previous().expect("kein Vorgänger");
        let next = ap.get_next().expect("kein Nachfolger");
        Self {
            ell: GeoEllipse::new(
                &previous.get_location_remaining(),
                &next.get_location_remaining(),
                &ap.get_target_location(),
                projection,
            ),
        }
    }
}
