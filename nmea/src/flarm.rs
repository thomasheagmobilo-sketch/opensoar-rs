// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/{Data,Error,Version,Hardware,Status,Traffic,List,Id}.hpp/.cpp (nur der vom Parser genutzte Teil).
//! Die Datensätze bleiben nach Clear() "stale" wie in C++ (nur `available`/`valid`/`name` werden gelöscht).
use crate::validity::{Validity, MINUTE, SECOND};
use basis_core::{RoughAltitude, RoughAngle, RoughDistance, RoughSpeed, TimeStamp};
use geo_core::GeoPoint;

/// StaticString<N>: Puffer mit NUL-Ende; `set` wie CopyString (auf N-1 Zeichen gekürzt).
#[derive(Clone, Debug)]
pub struct StaticString<const N: usize> {
    pub data: [u8; N],
}

impl<const N: usize> Default for StaticString<N> {
    fn default() -> Self {
        Self { data: [0; N] }
    }
}

impl<const N: usize> StaticString<N> {
    pub fn clear(&mut self) {
        self.data[0] = 0;
    }
    pub fn len(&self) -> usize {
        self.data.iter().position(|&c| c == 0).unwrap_or(N)
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len()]
    }
    pub fn is_empty(&self) -> bool {
        self.data[0] == 0
    }
    /// operator=(string_view): CopyString(data, capacity, src)
    pub fn set(&mut self, src: &[u8]) {
        let n = src.len().min(N - 1);
        self.data[..n].copy_from_slice(&src[..n]);
        self.data[n] = 0;
    }
    /// CleanASCII: Bytes >= 0x80 entfernen (an Ort und Stelle, inkl. NUL).
    pub fn clean_ascii(&mut self) {
        let mut d = 0;
        let mut s = 0;
        loop {
            let c = self.data[s];
            if c < 0x80 {
                self.data[d] = c;
                d += 1;
            }
            s += 1;
            if c == 0 {
                break;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlarmError {
    pub available: Validity,
    /// Severity (uint8_t-Enum)
    pub severity: u8,
    /// Code (uint16_t-Enum)
    pub code: u16,
}

impl FlarmError {
    pub fn clear(&mut self) {
        self.available.clear();
    }
    pub fn complement(&mut self, add: &FlarmError) {
        if self.available.complement(&add.available) {
            self.severity = add.severity;
            self.code = add.code;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct FlarmVersion {
    pub available: Validity,
    pub hardware_version: StaticString<7>,
    pub software_version: StaticString<7>,
    pub obstacle_version: StaticString<19>,
}

impl FlarmVersion {
    pub fn clear(&mut self) {
        self.available.clear();
    }
    pub fn complement(&mut self, add: &FlarmVersion) {
        if self.available.complement(&add.available) {
            self.hardware_version = add.hardware_version.clone();
            self.software_version = add.software_version.clone();
            self.obstacle_version = add.obstacle_version.clone();
        }
    }
}

#[derive(Clone, Debug)]
pub struct FlarmHardware {
    pub available: Validity,
    pub device_type: StaticString<32>,
    pub capabilities: StaticString<64>,
}

impl Default for FlarmHardware {
    fn default() -> Self {
        Self { available: Validity::default(), device_type: StaticString::default(), capabilities: StaticString::default() }
    }
}

impl FlarmHardware {
    pub fn clear(&mut self) {
        self.available.clear();
    }
    pub fn complement(&mut self, add: &FlarmHardware) {
        if !self.available.is_valid() && add.available.is_valid() {
            *self = add.clone();
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlarmStatus {
    pub rx: u16,
    pub tx: bool,
    /// GPSStatus (uint8_t-Enum)
    pub gps: u8,
    /// FlarmTraffic::AlarmType (uint8_t-Enum)
    pub alarm_level: u8,
    pub available: Validity,
}

impl FlarmStatus {
    pub fn clear(&mut self) {
        self.available.clear();
    }
    pub fn complement(&mut self, add: &FlarmStatus) {
        if !self.available.is_valid() && add.available.is_valid() {
            *self = *add;
        }
    }
    pub fn expire(&mut self, clock: TimeStamp) {
        self.available.expire(clock, 10 * SECOND);
    }
}

#[derive(Clone, Debug)]
pub struct FlarmTraffic {
    pub location: GeoPoint,
    pub turn_rate: f64,
    pub climb_rate: f64,
    pub climb_rate_avg30s: f64,
    pub relative_north: f64,
    pub relative_east: f64,
    pub valid: Validity,
    pub id: u32,
    pub distance: RoughDistance,
    pub track: RoughAngle,
    pub speed: RoughSpeed,
    pub altitude: RoughAltitude,
    pub relative_altitude: RoughAltitude,
    pub name: StaticString<10>,
    pub alarm_level: u8,
    pub type_: u8,
    pub stealth: bool,
    pub location_available: bool,
    pub track_received: bool,
    pub speed_received: bool,
    pub altitude_available: bool,
    pub turn_rate_received: bool,
    pub climb_rate_received: bool,
    pub climb_rate_avg30s_available: bool,
}

impl Default for FlarmTraffic {
    fn default() -> Self {
        Self {
            location: GeoPoint::zero(),
            turn_rate: 0.0,
            climb_rate: 0.0,
            climb_rate_avg30s: 0.0,
            relative_north: 0.0,
            relative_east: 0.0,
            valid: Validity::default(),
            id: 0,
            distance: RoughDistance::from_raw(0),
            track: RoughAngle::from_raw(0),
            speed: RoughSpeed::new(0.0),
            altitude: RoughAltitude::new(0),
            relative_altitude: RoughAltitude::new(0),
            name: StaticString::default(),
            alarm_level: 0,
            type_: 0,
            stealth: false,
            location_available: false,
            track_received: false,
            speed_received: false,
            altitude_available: false,
            turn_rate_received: false,
            climb_rate_received: false,
            climb_rate_avg30s_available: false,
        }
    }
}

impl FlarmTraffic {
    /// Clear(): nur valid und name
    pub fn clear(&mut self) {
        self.valid.clear();
        self.name.clear();
    }

    pub fn refresh(&mut self, time: TimeStamp) -> bool {
        self.valid.expire(time, 2 * SECOND);
        self.valid.is_valid()
    }

    pub fn update(&mut self, other: &FlarmTraffic) {
        self.alarm_level = other.alarm_level;
        self.relative_north = other.relative_north;
        self.relative_east = other.relative_east;
        self.relative_altitude = other.relative_altitude;
        self.track = other.track;
        self.track_received = other.track_received;
        self.turn_rate = other.turn_rate;
        self.turn_rate_received = other.turn_rate_received;
        self.speed = other.speed;
        self.speed_received = other.speed_received;
        self.climb_rate = other.climb_rate;
        self.climb_rate_received = other.climb_rate_received;
        self.stealth = other.stealth;
        self.type_ = other.type_;
    }
}

pub const MAX_COUNT: usize = 50;

/// TrafficList mit TrivialArray<FlarmTraffic, 50>: Slots bleiben nach Verkleinerung stale.
#[derive(Clone, Debug)]
pub struct TrafficList {
    pub modified: Validity,
    pub new_traffic: Validity,
    pub array: Vec<FlarmTraffic>,
    pub size: usize,
}

impl Default for TrafficList {
    fn default() -> Self {
        Self { modified: Validity::default(), new_traffic: Validity::default(), array: vec![FlarmTraffic::default(); MAX_COUNT], size: 0 }
    }
}

impl TrafficList {
    pub fn clear(&mut self) {
        self.modified.clear();
        self.new_traffic.clear();
        self.size = 0;
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn find_traffic(&self, id: u32) -> Option<usize> {
        (0..self.size).find(|&i| self.array[i].id == id)
    }

    /// AllocateTraffic: append() liefert den alten Slot ohne Rücksetzen.
    pub fn allocate_traffic(&mut self) -> Option<usize> {
        if self.size >= MAX_COUNT {
            None
        } else {
            self.size += 1;
            Some(self.size - 1)
        }
    }

    pub fn complement(&mut self, add: &TrafficList) {
        if add.modified.modified(&self.modified) {
            self.modified = add.modified;
        }
        if add.new_traffic.modified(&self.new_traffic) {
            self.new_traffic = add.new_traffic;
        }
        if self.is_empty() && !add.is_empty() {
            // TrivialArray::operator= kopiert das ganze Feld
            self.array = add.array.clone();
            self.size = add.size;
            return;
        }
        for k in 0..add.size {
            let traffic = &add.array[k];
            if self.find_traffic(traffic.id).is_none() {
                match self.allocate_traffic() {
                    None => return,
                    Some(i) => self.array[i] = traffic.clone(),
                }
            }
        }
    }

    pub fn expire(&mut self, clock: TimeStamp) {
        self.modified.expire(clock, 5 * MINUTE);
        self.new_traffic.expire(clock, MINUTE);
        let mut i = self.size;
        while i > 0 {
            i -= 1;
            if !self.array[i].refresh(clock) {
                // quick_remove
                if i < self.size - 1 {
                    self.array[i] = self.array[self.size - 1].clone();
                }
                self.size -= 1;
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct FlarmData {
    pub error: FlarmError,
    pub version: FlarmVersion,
    pub hardware: FlarmHardware,
    pub status: FlarmStatus,
    pub traffic: TrafficList,
}

impl FlarmData {
    pub fn is_detected(&self) -> bool {
        self.status.available.is_valid() || !self.traffic.is_empty()
    }
    pub fn clear(&mut self) {
        self.error.clear();
        self.version.clear();
        self.hardware.clear();
        self.status.clear();
        self.traffic.clear();
    }
    pub fn complement(&mut self, add: &FlarmData) {
        self.error.complement(&add.error);
        self.version.complement(&add.version);
        self.hardware.complement(&add.hardware);
        self.status.complement(&add.status);
        self.traffic.complement(&add.traffic);
    }
    pub fn expire(&mut self, clock: TimeStamp) {
        self.status.expire(clock);
        self.traffic.expire(clock);
    }
}
