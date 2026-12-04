// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! `AbortIntersectionTest` (Unordered/AbortIntersectionTest.hpp): reine
//! Schnittstelle; die Luftraum-Umsetzung liegt ausserhalb von Engine/Task.

use geo_core::AGeoPoint;

pub trait AbortIntersectionTest {
    /// `AbortIntersectionTest::Intersects`.
    fn intersects(&self, destination: &AGeoPoint) -> bool;
}
