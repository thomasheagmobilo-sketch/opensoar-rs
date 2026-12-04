// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum UnitGroup {
    None,
    Distance,
    Altitude,
    Temperature,
    HorizontalSpeed,
    VerticalSpeed,
    WindSpeed,
    TaskSpeed,
    Pressure,
    WingLoading,
    Mass,
    Rotation,
}
