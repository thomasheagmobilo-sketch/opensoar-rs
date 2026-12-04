// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Weather/METAR.hpp, Weather/ParsedMETAR.hpp, Weather/TAF.hpp

use crate::static_string::StaticString;
use basis_core::{AtmosphericPressure, BrokenDate, BrokenDateTime, BrokenTime};
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;

/// METAR::ContentString = StaticString<1024>
pub type ContentString = StaticString<1024>;

fn zero_date_time() -> BrokenDateTime {
    BrokenDateTime {
        date: BrokenDate { year: 0, month: 0, day: 0, day_of_week: 0 },
        time: BrokenTime { hour: 0, minute: 0, second: 0 },
    }
}

/// struct METAR
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metar {
    pub last_update: BrokenDateTime,
    pub content: ContentString,
    pub decoded: ContentString,
}

impl Default for Metar {
    fn default() -> Self {
        Self { last_update: zero_date_time(), content: ContentString::new(), decoded: ContentString::new() }
    }
}

impl Metar {
    /// Clear()
    pub fn clear(&mut self) {
        self.last_update.date.year = 0;
        self.last_update.date.month = 0;
        self.last_update.date.day = 0;
        self.last_update.date.day_of_week = 0;
        self.last_update.time.hour = 0;
        self.last_update.time.minute = 0;
        self.last_update.time.second = 0;
        self.content.clear();
        self.decoded.clear();
    }
}

/// struct TAF
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taf {
    pub last_update: BrokenDateTime,
    pub content: ContentString,
}

impl Default for Taf {
    fn default() -> Self {
        Self { last_update: zero_date_time(), content: ContentString::new() }
    }
}

impl Taf {
    /// clear()
    pub fn clear(&mut self) {
        self.last_update.date.year = 0;
        self.last_update.date.month = 0;
        self.last_update.date.day = 0;
        self.last_update.date.day_of_week = 0;
        self.last_update.time.hour = 0;
        self.last_update.time.minute = 0;
        self.last_update.time.second = 0;
        self.content.clear();
    }
}

/// struct ParsedMETAR (das Original lässt alle Felder uninitialisiert; hier wertinitialisiert wie im Treiber)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParsedMetar {
    pub icao_code: StaticString<5>,
    pub day_of_month: u8,
    /// Hour and minute of the METAR release time in UTC
    pub hour: u8,
    pub minute: u8,
    pub name_available: bool,
    pub qnh_available: bool,
    pub wind_available: bool,
    pub temperatures_available: bool,
    pub visibility_available: bool,
    pub location_available: bool,
    pub cavok: bool,
    pub name: StaticString<128>,
    pub qnh: AtmosphericPressure,
    pub wind: SpeedVector,
    pub temperature: f64,
    pub dew_point: f64,
    pub visibility: u32,
    pub location: GeoPoint,
}

impl Default for ParsedMetar {
    fn default() -> Self {
        Self {
            icao_code: StaticString::new(),
            day_of_month: 0,
            hour: 0,
            minute: 0,
            name_available: false,
            qnh_available: false,
            wind_available: false,
            temperatures_available: false,
            visibility_available: false,
            location_available: false,
            cavok: false,
            name: StaticString::new(),
            qnh: AtmosphericPressure::hecto_pascal(0.0),
            wind: SpeedVector::new(Angle::zero(), 0.0),
            temperature: 0.0,
            dew_point: 0.0,
            visibility: 0,
            location: GeoPoint::zero(),
        }
    }
}

impl ParsedMetar {
    /// Reset()
    pub fn reset(&mut self) {
        self.name_available = false;
        self.qnh_available = false;
        self.wind_available = false;
        self.temperatures_available = false;
        self.visibility_available = false;
        self.location_available = false;
        self.cavok = false;
    }
}
