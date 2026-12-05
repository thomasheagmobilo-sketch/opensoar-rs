// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA/InputLine.cpp
use crate::csv_line::CsvLine;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::Angle;
use std::ops::{Deref, DerefMut};

pub struct NmeaInputLine(pub CsvLine);

impl Deref for NmeaInputLine {
    type Target = CsvLine;
    fn deref(&self) -> &CsvLine {
        &self.0
    }
}
impl DerefMut for NmeaInputLine {
    fn deref_mut(&mut self) -> &mut CsvLine {
        &mut self.0
    }
}

impl NmeaInputLine {
    pub fn new(line: &[u8]) -> Self {
        let mut csv = CsvLine::new(line);
        if let Some(p) = csv.buf.iter().position(|&c| c == b'*') {
            csv.end = p;
        }
        Self(csv)
    }

    pub fn read_bearing(&mut self, value_r: &mut Angle) -> bool {
        let mut value = 0.0;
        if !self.read_checked_f64(&mut value) {
            return false;
        }
        if value <= -1.0 || value >= 361.0 {
            return false;
        }
        *value_r = Angle::degrees(value).as_bearing();
        true
    }

    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn read_speed_vector_kph(&mut self, value_r: &mut SpeedVector) -> bool {
        let mut bearing = Angle::zero();
        let mut norm = 0.0;
        let bearing_valid = self.read_bearing(&mut bearing);
        let norm_valid = self.read_checked_f64(&mut norm) && norm >= 0.0 && norm < 2000.0;
        let valid = bearing_valid && norm_valid;
        if valid {
            *value_r = SpeedVector::new(bearing, to_sys_unit(norm, Unit::KilometerPerHour));
        }
        valid
    }

    #[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
    pub fn read_swapped_speed_vector_kph(&mut self, value_r: &mut SpeedVector) -> bool {
        let mut bearing = Angle::zero();
        let mut norm = 0.0;
        let norm_valid = self.read_checked_f64(&mut norm) && norm >= 0.0 && norm < 2000.0;
        let bearing_valid = self.read_bearing(&mut bearing);
        let valid = bearing_valid && norm_valid;
        if valid {
            *value_r = SpeedVector::new(bearing, to_sys_unit(norm, Unit::KilometerPerHour));
        }
        valid
    }
}
