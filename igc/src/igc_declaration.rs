// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCDeclaration.hpp.

use basis_core::time::{BrokenDate, BrokenDateTime};
use geo_core::GeoPoint;

/// `StaticString<256>`: Zuweisung schneidet auf 255 Bytes ab und entfernt
/// ein unvollständiges UTF-8-Ende (`CopyString`, ohne Crop).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StaticString256(pub Vec<u8>);

impl StaticString256 {
    pub const CAPACITY: usize = 256;

    pub fn assign(&mut self, src: &[u8]) {
        let src = crate::cscan::cstr(src);
        let n = src.len().min(Self::CAPACITY - 1);
        self.0 = src[..n].to_vec();
    }
}


#[derive(Clone, Debug)]
pub struct IgcDeclarationHeader {
    /// Date and time of the declaration
    pub datetime: BrokenDateTime,
    /// Date of the flight
    pub flight_date: BrokenDate,
    /// Task number on the day (4 Zeichen, nicht NUL-terminiert)
    pub task_id: [u8; 4],
    /// Number of task turnpoints, excluding start and finish
    pub num_turnpoints: u32,
    /// Optional name of the task
    pub task_name: StaticString256,
}

#[derive(Clone, Debug)]
pub struct IgcDeclarationTurnpoint {
    /// Location of the turnpoint
    pub location: GeoPoint,
    /// Optional name of the turnpoint
    pub name: StaticString256,
}
