// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtmosphericPressure {
    pub value: f64,
}

const K1: f64 = 0.190263;
const INV_K1: f64 = 1.0 / K1;
const K2: f64 = 8.417286e-5;
const INV_K2: f64 = 1.0 / K2;

impl AtmosphericPressure {
    pub const fn zero() -> Self {
        Self { value: 0.0 }
    }

    pub const fn standard() -> Self {
        Self { value: 1013.25 }
    }

    pub const fn pascal(value: f64) -> Self {
        Self { value: value / 100.0 }
    }

    pub const fn hecto_pascal(value: f64) -> Self {
        Self { value }
    }

    pub const fn is_plausible(&self) -> bool {
        self.value > 100.0 && self.value < 1200.0
    }

    pub const fn is_positive(&self) -> bool {
        self.value > 0.0
    }

    pub fn get_pascal(&self) -> f64 {
        self.get_hecto_pascal() * 100.0
    }

    pub const fn get_hecto_pascal(&self) -> f64 {
        self.value
    }

    pub fn qnh_altitude_to_static_pressure(&self, alt: f64) -> Self {
        Self::hecto_pascal((self.get_hecto_pascal().powf(K1) - K2 * alt).powf(INV_K1))
    }

    pub fn pressure_altitude_to_static_pressure(alt: f64) -> Self {
        Self::standard().qnh_altitude_to_static_pressure(alt)
    }

    pub fn static_pressure_to_qnh_altitude(&self, ps: Self) -> f64 {
        (self.get_hecto_pascal().powf(K1) - ps.get_hecto_pascal().powf(K1)) * INV_K2
    }

    pub fn pressure_altitude_to_qnh_altitude(&self, alt: f64) -> f64 {
        self.static_pressure_to_qnh_altitude(Self::pressure_altitude_to_static_pressure(alt))
    }

    pub fn qnh_altitude_to_pressure_altitude(&self, alt: f64) -> f64 {
        Self::static_pressure_to_pressure_altitude(self.qnh_altitude_to_static_pressure(alt))
    }

    pub fn static_pressure_to_pressure_altitude(ps: Self) -> f64 {
        Self::standard().static_pressure_to_qnh_altitude(ps)
    }

    pub fn find_qnh_from_pressure(pressure: Self, alt_known: f64) -> Self {
        pressure.qnh_altitude_to_static_pressure(-alt_known)
    }
}

impl PartialOrd for AtmosphericPressure {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl std::ops::Add for AtmosphericPressure {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::hecto_pascal(self.value + other.value)
    }
}

impl std::ops::Sub for AtmosphericPressure {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::hecto_pascal(self.value - other.value)
    }
}
