// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::angle::Angle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AngleRange {
    pub start: Angle,
    pub end: Angle,
}

impl AngleRange {
    pub const fn new(start: Angle, end: Angle) -> Self {
        Self { start, end }
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    pub fn get_length(&self) -> Angle {
        (self.end - self.start).as_bearing()
    }

    pub fn get_middle(&self) -> Angle {
        self.start.fraction(self.end, 0.5)
    }

    pub fn is_inside(&self, value: Angle) -> bool {
        value.between(self.start, self.end)
    }

    pub fn overlaps(&self, other: &AngleRange) -> bool {
        self.is_inside(other.start) || other.is_inside(self.start)
    }

    pub fn is_inside_range(&self, interior: &AngleRange) -> bool {
        self.is_inside(interior.start) && self.is_inside(interior.end)
    }

    pub fn extend(&mut self, value: Angle) -> bool {
        let length = self.get_length();
        let start_delta = (self.start - value).as_bearing();
        if start_delta + length >= Angle::full_circle() {
            return false;
        }
        let end_delta = (value - self.end).as_bearing();
        if start_delta < end_delta {
            self.start = value;
        } else {
            self.end = value;
        }
        true
    }

    pub fn intersect_with(&mut self, other: &AngleRange) -> bool {
        let mut result = false;
        if self.is_inside(other.start) {
            self.start = other.start;
            result = true;
        } else if other.is_inside(self.start) {
            result = true;
        }

        if self.is_inside(other.end) {
            self.end = other.end;
            result = true;
        } else if other.is_inside(self.end) {
            result = true;
        }
        result
    }
}
