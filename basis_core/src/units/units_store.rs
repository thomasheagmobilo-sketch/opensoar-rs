// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::units::{Unit, UnitSetting};

pub struct UnitStoreItem {
    pub name: &'static str,
    pub units: UnitSetting,
}

pub const PRESETS: [UnitStoreItem; 4] = [
    UnitStoreItem {
        name: "European",
        units: UnitSetting::new(
            Unit::Kilometer, Unit::Meter, Unit::DegreesCelcius, Unit::KilometerPerHour,
            Unit::MeterPerSecond, Unit::KilometerPerHour, Unit::KilometerPerHour,
            Unit::Hectopascal, Unit::KgPerM2, Unit::Kg, Unit::Rpm,
        ),
    },
    UnitStoreItem {
        name: "British",
        units: UnitSetting::new(
            Unit::Kilometer, Unit::Feet, Unit::DegreesCelcius, Unit::Knots,
            Unit::Knots, Unit::Knots, Unit::KilometerPerHour,
            Unit::Millibar, Unit::KgPerM2, Unit::Kg, Unit::Rpm,
        ),
    },
    UnitStoreItem {
        name: "American",
        units: UnitSetting::new(
            Unit::StatuteMiles, Unit::Feet, Unit::DegreesFahrenheit, Unit::Knots,
            Unit::Knots, Unit::Knots, Unit::StatuteMilesPerHour,
            Unit::InchMercury, Unit::LbPerFt2, Unit::Lb, Unit::Rpm,
        ),
    },
    UnitStoreItem {
        name: "Australian",
        units: UnitSetting::new(
            Unit::Kilometer, Unit::Feet, Unit::DegreesCelcius, Unit::Knots,
            Unit::Knots, Unit::Knots, Unit::KilometerPerHour,
            Unit::Hectopascal, Unit::KgPerM2, Unit::Kg, Unit::Rpm,
        ),
    },
];

pub fn get_name(i: usize) -> &'static str {
    assert!(i < count());
    PRESETS[i].name
}

pub fn read(i: usize) -> UnitSetting {
    assert!(i < count());
    PRESETS[i].units
}

pub fn count() -> usize {
    PRESETS.len()
}

pub fn equals_preset_units(config: UnitSetting) -> u32 {
    for (i, preset) in PRESETS.iter().enumerate() {
        if config == preset.units {
            return (i + 1) as u32;
        }
    }
    0
}
