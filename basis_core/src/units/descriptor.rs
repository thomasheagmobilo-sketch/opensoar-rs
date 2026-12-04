// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::atmosphere::CELSIUS_OFFSET;
use crate::units::Unit;

pub struct UnitDescriptor {
    pub name: Option<&'static str>,
    pub factor_to_user: f64,
    pub offset_to_user: f64,
}

pub const UNIT_DESCRIPTORS: [UnitDescriptor; 28] = [
    UnitDescriptor { name: None, factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("km"), factor_to_user: 0.001, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("NM"), factor_to_user: 0.000539956803, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("mi"), factor_to_user: 0.000621371192, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("km/h"), factor_to_user: 3.6, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("kt"), factor_to_user: 1.94384449, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("mph"), factor_to_user: 2.23693629, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("m/s"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("fpm"), factor_to_user: 196.850394, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("m"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("ft"), factor_to_user: 3.2808399, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("FL"), factor_to_user: 0.032808399, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("K"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("°C"), factor_to_user: 1.0, offset_to_user: -CELSIUS_OFFSET },
    UnitDescriptor { name: Some("°F"), factor_to_user: 1.8, offset_to_user: -459.67 },
    UnitDescriptor { name: Some("hPa"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("mb"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("mmHg"), factor_to_user: 0.7500616827041698, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("inHg"), factor_to_user: 0.0295287441401431, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("kg/m²"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("lb/ft²"), factor_to_user: 0.204816144, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("kg"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("lb"), factor_to_user: 2.20462, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("%"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some(":1"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("V"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("Hz"), factor_to_user: 1.0, offset_to_user: 0.0 },
    UnitDescriptor { name: Some("rpm"), factor_to_user: 60.0, offset_to_user: 0.0 },
];

pub fn get_unit_name(unit: Unit) -> &'static str {
    UNIT_DESCRIPTORS[unit.index()].name.expect("unit name")
}
