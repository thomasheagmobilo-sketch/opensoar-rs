// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/ThermalBase.cpp/.hpp

use geo_core::earth_math::find_latitude_longitude;
use geo_core::{GeoPoint, SpeedVector};

/// Gegenstück zu `RasterTerrain::Lease` + `GetHeight(loc).GetValueOr0()`.
pub trait TerrainHeights {
    fn height_or_0(&self, loc: &GeoPoint) -> f64;
}

impl TerrainHeights for terrain_core::map::RasterMap {
    fn height_or_0(&self, loc: &GeoPoint) -> f64 {
        self.get_height(loc).get_value_or_0() as f64
    }
}

fn get_elevation(map: &dyn TerrainHeights, loc: &GeoPoint) -> f64 {
    map.height_or_0(loc)
}

/// Rückgabe: (ground_location, ground_alt)
pub fn estimate_thermal_base(
    terrain: Option<&dyn TerrainHeights>,
    location: GeoPoint,
    altitude: f64,
    average: f64,
    wind: SpeedVector,
) -> (GeoPoint, f64) {
    if average <= 0.0 || altitude <= 0.0 {
        return (location, 0.0);
    }

    // Maximale Steigzeit, falls die Geländehöhe null ist
    let tmax = altitude / average;

    // Abkürzung ohne Gelände
    let map = match terrain {
        None => {
            return (find_latitude_longitude(&location, wind.bearing, wind.norm * tmax), 0.0);
        }
        Some(m) => m,
    };

    // Höhenschritt der 10 Berechnungsintervalle
    let dh = altitude / 10.0;

    let mut loc = location;

    let mut h = altitude;
    while h >= 0.0 {
        // Zeit zum Absinken auf diese Höhe
        let mut t = (altitude - h) / average;

        loc = find_latitude_longitude(&location, wind.bearing, wind.norm * t);

        // Höhe über Grund
        let dh2 = h - get_elevation(map, &loc);

        // Auf oder unter Bodenhöhe: linear interpolieren
        if dh2 <= 0.0 {
            t += dh2 / average;

            if t <= 0.0 {
                // kann passieren, wenn das Gelände höher liegt als das Flugzeug
                break;
            }

            loc = find_latitude_longitude(&location, wind.bearing, wind.norm * t);
            break;
        }
        h -= dh;
    }

    let ground_alt = get_elevation(map, &loc);
    (loc, ground_alt)
}
