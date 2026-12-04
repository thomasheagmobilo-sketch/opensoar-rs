// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Unit {
    Undefined,
    Kilometer,
    NauticalMiles,
    StatuteMiles,
    KilometerPerHour,
    Knots,
    StatuteMilesPerHour,
    MeterPerSecond,
    FeetPerMinute,
    Meter,
    Feet,
    FlightLevel,
    Kelvin,
    DegreesCelcius,
    DegreesFahrenheit,
    Hectopascal,
    Millibar,
    Torr,
    InchMercury,
    KgPerM2,
    LbPerFt2,
    Kg,
    Lb,
    Percent,
    Gradient,
    Volt,
    Hz,
    Rpm,
    Count,
}

impl Unit {
    pub fn from_u8(value: u8) -> Self {
        assert!((value as usize) <= Self::Count as usize);
        match value {
            0 => Self::Undefined,
            1 => Self::Kilometer,
            2 => Self::NauticalMiles,
            3 => Self::StatuteMiles,
            4 => Self::KilometerPerHour,
            5 => Self::Knots,
            6 => Self::StatuteMilesPerHour,
            7 => Self::MeterPerSecond,
            8 => Self::FeetPerMinute,
            9 => Self::Meter,
            10 => Self::Feet,
            11 => Self::FlightLevel,
            12 => Self::Kelvin,
            13 => Self::DegreesCelcius,
            14 => Self::DegreesFahrenheit,
            15 => Self::Hectopascal,
            16 => Self::Millibar,
            17 => Self::Torr,
            18 => Self::InchMercury,
            19 => Self::KgPerM2,
            20 => Self::LbPerFt2,
            21 => Self::Kg,
            22 => Self::Lb,
            23 => Self::Percent,
            24 => Self::Gradient,
            25 => Self::Volt,
            26 => Self::Hz,
            27 => Self::Rpm,
            _ => Self::Count,
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}
