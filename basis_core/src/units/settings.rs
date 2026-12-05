// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::units::{Unit, UnitGroup};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitSetting {
    pub distance_unit: Unit,
    pub altitude_unit: Unit,
    pub temperature_unit: Unit,
    pub speed_unit: Unit,
    pub vertical_speed_unit: Unit,
    pub wind_speed_unit: Unit,
    pub task_speed_unit: Unit,
    pub pressure_unit: Unit,
    pub wing_loading_unit: Unit,
    pub mass_unit: Unit,
    pub rotation_unit: Unit,
}

impl UnitSetting {
    #[allow(clippy::too_many_arguments)] // API 1:1 zu C++-Signatur
    pub const fn new(
        distance_unit: Unit,
        altitude_unit: Unit,
        temperature_unit: Unit,
        speed_unit: Unit,
        vertical_speed_unit: Unit,
        wind_speed_unit: Unit,
        task_speed_unit: Unit,
        pressure_unit: Unit,
        wing_loading_unit: Unit,
        mass_unit: Unit,
        rotation_unit: Unit,
    ) -> Self {
        Self {
            distance_unit,
            altitude_unit,
            temperature_unit,
            speed_unit,
            vertical_speed_unit,
            wind_speed_unit,
            task_speed_unit,
            pressure_unit,
            wing_loading_unit,
            mass_unit,
            rotation_unit,
        }
    }

    pub fn set_defaults(&mut self) {
        *self = Self::defaults();
    }

    pub const fn defaults() -> Self {
        Self::new(
            Unit::Kilometer,
            Unit::Meter,
            Unit::DegreesCelcius,
            Unit::KilometerPerHour,
            Unit::MeterPerSecond,
            Unit::KilometerPerHour,
            Unit::KilometerPerHour,
            Unit::Hectopascal,
            Unit::KgPerM2,
            Unit::Kg,
            Unit::Rpm,
        )
    }

    pub fn get_by_group(&self, group: UnitGroup) -> Unit {
        match group {
            UnitGroup::None => Unit::Undefined,
            UnitGroup::Distance => self.distance_unit,
            UnitGroup::Altitude => self.altitude_unit,
            UnitGroup::Temperature => self.temperature_unit,
            UnitGroup::HorizontalSpeed => self.speed_unit,
            UnitGroup::VerticalSpeed => self.vertical_speed_unit,
            UnitGroup::WindSpeed => self.wind_speed_unit,
            UnitGroup::TaskSpeed => self.task_speed_unit,
            UnitGroup::Pressure => self.pressure_unit,
            UnitGroup::WingLoading => self.wing_loading_unit,
            UnitGroup::Mass => self.mass_unit,
            UnitGroup::Rotation => self.rotation_unit,
        }
    }
}

impl Default for UnitSetting {
    fn default() -> Self {
        Self::new(
            Unit::Kilometer,
            Unit::Meter,
            Unit::DegreesCelcius,
            Unit::KilometerPerHour,
            Unit::MeterPerSecond,
            Unit::KilometerPerHour,
            Unit::KilometerPerHour,
            Unit::Hectopascal,
            Unit::KgPerM2,
            Unit::Kg,
            Unit::Rpm,
        )
    }
}
