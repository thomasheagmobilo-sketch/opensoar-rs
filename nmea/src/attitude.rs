// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA/Attitude.cpp + .hpp
use crate::validity::{Validity, SECOND};
use basis_core::TimeStamp;
use math_core::Angle;

#[derive(Clone, Copy, Debug)]
pub struct AttitudeState {
    pub bank_angle: Angle,
    pub pitch_angle: Angle,
    pub heading: Angle,
    pub bank_angle_available: Validity,
    pub pitch_angle_available: Validity,
    pub heading_available: Validity,
}

impl Default for AttitudeState {
    fn default() -> Self {
        Self {
            bank_angle: Angle::zero(),
            pitch_angle: Angle::zero(),
            heading: Angle::zero(),
            bank_angle_available: Validity::default(),
            pitch_angle_available: Validity::default(),
            heading_available: Validity::default(),
        }
    }
}

impl AttitudeState {
    pub fn reset(&mut self) {
        self.bank_angle_available.clear();
        self.pitch_angle_available.clear();
        self.heading_available.clear();
    }

    pub fn complement(&mut self, add: &AttitudeState) {
        if self.bank_angle_available.complement(&add.bank_angle_available) {
            self.bank_angle = add.bank_angle;
        }
        if self.pitch_angle_available.complement(&add.pitch_angle_available) {
            self.pitch_angle = add.pitch_angle;
        }
        if self.heading_available.complement(&add.heading_available) {
            self.heading = add.heading;
        }
    }

    pub fn expire(&mut self, now: TimeStamp) {
        self.bank_angle_available.expire(now, 5 * SECOND);
        self.pitch_angle_available.expire(now, 5 * SECOND);
        self.heading_available.expire(now, 5 * SECOND);
    }
}
