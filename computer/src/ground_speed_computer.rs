// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/GroundSpeedComputer.cpp/.hpp

use basis_core::time::delta_time::DeltaTime;
use geo_core::GeoPoint;
use nmea::info::NmeaInfo;
use nmea::validity::Validity;

pub struct GroundSpeedComputer {
    delta_time: DeltaTime,
    last_location_available: Validity,
    last_location: GeoPoint,
}

impl Default for GroundSpeedComputer {
    fn default() -> Self {
        Self::new()
    }
}

impl GroundSpeedComputer {
    pub fn new() -> Self {
        let d = DeltaTime::new();
        Self { delta_time: d, last_location_available: Validity::default(), last_location: GeoPoint::zero() }
    }

    pub fn reset(&mut self) {
        self.delta_time.reset();
        self.last_location_available.clear();
    }

    pub fn compute(&mut self, basic: &mut NmeaInfo) {
        if basic.ground_speed_available.is_valid()
            || !basic.time_available.is_valid()
            || !basic.location_available.is_valid()
        {
            if !basic.ground_speed_available.is_valid() {
                basic.ground_speed = 0.0;
            }
            self.delta_time.reset();
            self.last_location_available.clear();
            return;
        }

        if !self.last_location_available.is_valid() {
            self.delta_time.update(basic.time, 0.0, 0.0);
        } else if basic.location_available.modified(&self.last_location_available) {
            let dt = self.delta_time.update(basic.time, 0.2, 5.0);
            if dt > 0.0 {
                let distance = basic.location.distance_s(&self.last_location);
                basic.ground_speed = distance / dt;
                basic.ground_speed_available = basic.location_available;
            }
        }

        self.last_location = basic.location;
        self.last_location_available = basic.location_available;
    }
}
