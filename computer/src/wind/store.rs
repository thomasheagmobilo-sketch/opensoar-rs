// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/Wind/Store.{hpp,cpp}

use super::measurement_list::WindMeasurementList;
use crate::state::{DerivedInfo, MoreData};
use basis_core::TimeStamp;
use geo_core::SpeedVector;
use math_core::{Angle, Vector};

#[derive(Clone)]
pub struct WindStore {
    pub last_altitude: f64,
    pub windlist: WindMeasurementList,
    pub update_clock: TimeStamp,
    pub updated: bool,
}

impl WindStore {
    /// memset(0) + Konstruktor
    pub fn zeroed() -> Self {
        Self {
            last_altitude: 0.0,
            windlist: WindMeasurementList::new(),
            update_clock: TimeStamp::new(0.0),
            updated: false,
        }
    }

    pub fn reset(&mut self) {
        self.windlist.reset();
        self.update_clock = TimeStamp::new(0.0);
        self.updated = true;
    }

    pub fn slot_measurement(&mut self, info: &MoreData, windvector: SpeedVector, quality: u32) {
        self.updated = true;
        self.windlist.add_measurement(info.time, windvector, info.nav_altitude, quality);
        self.update_clock = info.clock;
    }

    pub fn slot_altitude(&mut self, info: &MoreData, derived: &mut DerivedInfo) {
        if self.updated || (info.nav_altitude - self.last_altitude).abs() > 100.0 {
            self.recalculate_wind(info, derived);
            self.updated = false;
            self.last_altitude = info.nav_altitude;
        }
    }

    pub fn get_wind(&self, time: TimeStamp, h: f64) -> (Vector, bool) {
        self.windlist.get_wind(time, h)
    }

    fn recalculate_wind(&self, info: &MoreData, derived: &mut DerivedInfo) {
        let (cur_wind, found) = self.windlist.get_wind(info.time, info.nav_altitude);
        if found {
            self.new_wind(derived, &cur_wind);
        }
    }

    fn new_wind(&self, derived: &mut DerivedInfo, wind: &Vector) {
        let mag = wind.magnitude();

        let bearing = if wind.y == 0.0 && wind.x == 0.0 {
            Angle::zero()
        } else {
            Angle::from_xy(wind.x, wind.y)
        };

        if mag < 30.0 {
            // limit to reasonable values
            derived.estimated_wind = SpeedVector::new(bearing.as_bearing(), mag);
            derived.estimated_wind_available.update(self.update_clock);
        }
    }
}
