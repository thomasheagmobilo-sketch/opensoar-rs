// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use super::Boundary;
use geo_core::GeoPoint;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(non_camel_case_types)]
pub enum Shape {
    LINE,
    CYLINDER,
    MAT_CYLINDER,
    SECTOR,
    FAI_SECTOR,
    DAEC_KEYHOLE,
    BGAFIXEDCOURSE,
    BGAENHANCEDOPTION,
    BGA_START,
    ANNULAR_SECTOR,
    SYMMETRIC_QUADRANT,
    CUSTOM_KEYHOLE,
}

pub trait ObservationZone {
    fn shape(&self) -> Shape;

    fn is_in_sector(&self, location: GeoPoint) -> bool;

    fn can_start_through_top(&self) -> bool;

    fn transition_constraint(&self, location: GeoPoint, last_location: GeoPoint) -> bool;

    fn get_boundary(&self) -> Boundary;

    fn score_adjustment(&self) -> f64;
}
