// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Minimaltypen für Device/Declaration.hpp, Device/RecordedFlight.hpp, FlightInfo.hpp und
//! Engine/Waypoint/Waypoint.hpp (nur die von den Loggertreibern benutzten Felder).
//! `engine_task` ist keine Abhängigkeit von `device_drivers`, daher eigene Minimalform.
//! Zeichenketten sind Rohbytes (C-Strings ohne NUL), StaticString<N> kappt auf N-1 Bytes.

use basis_core::time::{BrokenDate, BrokenTime};
use geo_core::GeoPoint;

#[derive(Clone, Debug)]
pub struct Waypoint {
    pub location: GeoPoint,
    pub name: Vec<u8>,
    pub shortname: Vec<u8>,
    /// `has_elevation ? elevation : none` (GetElevationOrZero = unwrap_or(0.0))
    pub elevation: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Cylinder,
    Sector,
    Line,
    DaecKeyhole,
}

#[derive(Clone, Debug)]
pub struct TurnPoint {
    pub waypoint: Waypoint,
    pub shape: Shape,
    pub radius: u32,
}

impl TurnPoint {
    pub fn new(waypoint: Waypoint) -> Self {
        Self { waypoint, shape: Shape::Cylinder, radius: 1500 }
    }
}

/// StaticString<N>::assign: auf N-1 Bytes gekürzt.
pub fn static_string(s: &[u8], n: usize) -> Vec<u8> {
    let s = match s.iter().position(|&c| c == 0) {
        Some(p) => &s[..p],
        None => s,
    };
    s[..s.len().min(n - 1)].to_vec()
}

#[derive(Clone, Debug)]
pub struct Declaration {
    pub pilot_name: Vec<u8>,          // StaticString<64>
    pub copilot_name: Vec<u8>,        // StaticString<64>
    pub aircraft_type: Vec<u8>,       // StaticString<32>
    pub aircraft_registration: Vec<u8>, // StaticString<32>
    pub competition_id: Vec<u8>,      // StaticString<8>
    pub turnpoints: Vec<TurnPoint>,
}

impl Declaration {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            pilot_name: vec![],
            copilot_name: vec![],
            aircraft_type: vec![],
            aircraft_registration: vec![],
            competition_id: vec![],
            turnpoints: vec![],
        }
    }
    pub fn append(&mut self, waypoint: Waypoint) {
        self.turnpoints.push(TurnPoint::new(waypoint));
    }
    pub fn size(&self) -> usize {
        self.turnpoints.len()
    }
    pub fn get_name(&self, i: usize) -> &[u8] {
        &self.turnpoints[i].waypoint.name
    }
    pub fn get_short_name(&self, i: usize) -> &[u8] {
        &self.turnpoints[i].waypoint.shortname
    }
    pub fn get_location(&self, i: usize) -> GeoPoint {
        self.turnpoints[i].waypoint.location
    }
}

/// RecordedFlightInfo (FlightInfo + union internal); die Union wird je Treiber über das passende Feld benutzt.
#[derive(Clone, Copy, Debug)]
pub struct RecordedFlightInfo {
    pub date: BrokenDate,
    pub start_time: BrokenTime,
    pub end_time: BrokenTime,
    pub imi: u32,
    pub volkslogger: u8,
    pub flarm: u8,
    pub cai302: u8,
    /// internal.lx.nano_filename (LXNAV Nano), C-Zeichenkette in 16 Bytes
    pub nano_filename: [u8; 16],
    /// internal.lx_eos.flight_id / file_size (LX Eos)
    pub lx_eos_flight_id: u16,
    pub lx_eos_file_size: u32,
}

impl RecordedFlightInfo {
    /// Nullwerte; im Original bleibt die Struktur unbelegt (die Treiber setzen die benutzten Felder).
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            date: BrokenDate { year: 0, month: 0, day: 0, day_of_week: 0 },
            start_time: BrokenTime { hour: 0, minute: 0, second: 0 },
            end_time: BrokenTime { hour: 0, minute: 0, second: 0 },
            imi: 0,
            volkslogger: 0,
            flarm: 0,
            cai302: 0,
            nano_filename: [0; 16],
            lx_eos_flight_id: 0,
            lx_eos_file_size: 0,
        }
    }
}

/// RecordedFlightList = StaticArray<RecordedFlightInfo, 128>
#[derive(Clone, Debug, Default)]
pub struct RecordedFlightList {
    pub v: Vec<RecordedFlightInfo>,
}

impl RecordedFlightList {
    pub const CAPACITY: usize = 128;
    pub fn full(&self) -> bool {
        self.v.len() >= Self::CAPACITY
    }
    pub fn append(&mut self, f: RecordedFlightInfo) {
        self.v.push(f);
    }
}
