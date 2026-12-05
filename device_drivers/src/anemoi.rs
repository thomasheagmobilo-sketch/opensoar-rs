// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/Anemoi.cpp
//
// StaticFifoBuffer<std::byte, 256> ist mit head/tail und seinen Schiebe-Regeln (Write: bei leer Clear, bei tail==size Shift)
// nachgebildet; ein Vec mit 256 - Länge wäre nicht gleich (Write schiebt nur bei tail == size).
// printf("ERROR\n") bei falscher CRC steht im Original auf stdout und wird mit println! gespiegelt.
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use basis_core::atmosphere::temperature::Temperature;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::info::NmeaInfo;

pub const NAME: &str = "Anemoi";
pub const DISPLAY_NAME: &str = "Anemoi";
pub const FLAGS: u32 = 0x20 | 0x40; // NO_TIMEOUT | RAW_GPS_DATA

const START_BYTE: u8 = b'$';
const FIFO_SIZE: usize = 256;

static CRC_TABLE: [u8; 256] = [
    0x00, 0x07, 0x0E, 0x09, 0x1C, 0x1B, 0x12, 0x15, 0x38, 0x3F, 0x36, 0x31,
    0x24, 0x23, 0x2A, 0x2D, 0x70, 0x77, 0x7E, 0x79, 0x6C, 0x6B, 0x62, 0x65,
    0x48, 0x4F, 0x46, 0x41, 0x54, 0x53, 0x5A, 0x5D, 0xE0, 0xE7, 0xEE, 0xE9,
    0xFC, 0xFB, 0xF2, 0xF5, 0xD8, 0xDF, 0xD6, 0xD1, 0xC4, 0xC3, 0xCA, 0xCD,
    0x90, 0x97, 0x9E, 0x99, 0x8C, 0x8B, 0x82, 0x85, 0xA8, 0xAF, 0xA6, 0xA1,
    0xB4, 0xB3, 0xBA, 0xBD, 0xC7, 0xC0, 0xC9, 0xCE, 0xDB, 0xDC, 0xD5, 0xD2,
    0xFF, 0xF8, 0xF1, 0xF6, 0xE3, 0xE4, 0xED, 0xEA, 0xB7, 0xB0, 0xB9, 0xBE,
    0xAB, 0xAC, 0xA5, 0xA2, 0x8F, 0x88, 0x81, 0x86, 0x93, 0x94, 0x9D, 0x9A,
    0x27, 0x20, 0x29, 0x2E, 0x3B, 0x3C, 0x35, 0x32, 0x1F, 0x18, 0x11, 0x16,
    0x03, 0x04, 0x0D, 0x0A, 0x57, 0x50, 0x59, 0x5E, 0x4B, 0x4C, 0x45, 0x42,
    0x6F, 0x68, 0x61, 0x66, 0x73, 0x74, 0x7D, 0x7A, 0x89, 0x8E, 0x87, 0x80,
    0x95, 0x92, 0x9B, 0x9C, 0xB1, 0xB6, 0xBF, 0xB8, 0xAD, 0xAA, 0xA3, 0xA4,
    0xF9, 0xFE, 0xF7, 0xF0, 0xE5, 0xE2, 0xEB, 0xEC, 0xC1, 0xC6, 0xCF, 0xC8,
    0xDD, 0xDA, 0xD3, 0xD4, 0x69, 0x6E, 0x67, 0x60, 0x75, 0x72, 0x7B, 0x7C,
    0x51, 0x56, 0x5F, 0x58, 0x4D, 0x4A, 0x43, 0x44, 0x19, 0x1E, 0x17, 0x10,
    0x05, 0x02, 0x0B, 0x0C, 0x21, 0x26, 0x2F, 0x28, 0x3D, 0x3A, 0x33, 0x34,
    0x4E, 0x49, 0x40, 0x47, 0x52, 0x55, 0x5C, 0x5B, 0x76, 0x71, 0x78, 0x7F,
    0x6A, 0x6D, 0x64, 0x63, 0x3E, 0x39, 0x30, 0x37, 0x22, 0x25, 0x2C, 0x2B,
    0x06, 0x01, 0x08, 0x0F, 0x1A, 0x1D, 0x14, 0x13, 0xAE, 0xA9, 0xA0, 0xA7,
    0xB2, 0xB5, 0xBC, 0xBB, 0x96, 0x91, 0x98, 0x9F, 0x8A, 0x8D, 0x84, 0x83,
    0xDE, 0xD9, 0xD0, 0xD7, 0xC2, 0xC5, 0xCC, 0xCB, 0xE6, 0xE1, 0xE8, 0xEF,
    0xFA, 0xFD, 0xF4, 0xF3,
];

/// crc8ccitt
fn crc8ccitt(data: &[u8]) -> u8 {
    let mut val: u8 = 0;
    for &b in data {
        val = CRC_TABLE[(val ^ b) as usize];
    }
    val
}

pub struct AnemoiDevice {
    expected_msg_length: usize,
    head: usize,
    tail: usize,
    data: [u8; FIFO_SIZE],
}

/// ReadInteger16: liest zwei Bytes (hoch zuerst) und rückt vor
fn read_integer16(data: &mut &[u8]) -> i16 {
    let mut value: u16 = data[0] as u16;
    value <<= 8;
    value |= data[1] as u16;
    *data = &data[2..];
    value as i16
}

/// ReadByte
fn read_byte(data: &mut &[u8]) -> i8 {
    let v = data[0] as i8;
    *data = &data[1..];
    v
}

/// ParseAttitude
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn parse_attitude(mut data: &[u8], info: &mut NmeaInfo) -> bool {
    let mut value = read_integer16(&mut data);
    if value >= -180 && value <= 180 {
        info.attitude.bank_angle_available.update(info.clock);
        info.attitude.bank_angle = Angle::degrees(value as f64);
    }
    value = read_byte(&mut data) as i16;
    if value >= -90 && value <= 90 {
        info.attitude.pitch_angle_available.update(info.clock);
        info.attitude.pitch_angle = Angle::degrees(value as f64);
    }
    value = read_integer16(&mut data);
    if value >= 0 && value <= 360 {
        info.attitude.heading = Angle::degrees(value as f64);
        info.attitude.heading_available.update(info.clock);
    }
    // die folgenden Werte werden im Original gelesen, aber nicht verwendet
    let _ = read_integer16(&mut data);
    let _ = read_byte(&mut data); // UTC hours
    let _ = read_byte(&mut data); // UTC minutes
    let _ = read_byte(&mut data); // UTC seconds
    true
}

/// ParseWind
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn parse_wind(mut data: &[u8], info: &mut NmeaInfo) -> bool {
    let mut data_valid = true;
    let mut winddir = read_integer16(&mut data);
    if winddir < 0 || winddir > 360 {
        data_valid = false;
    }
    let mut windspeed = read_byte(&mut data) as u8;
    if windspeed > 200 {
        data_valid = false;
    }
    if data_valid {
        info.provide_external_wind(SpeedVector::new(
            Angle::degrees(winddir as f64),
            to_sys_unit(windspeed as f64, Unit::KilometerPerHour),
        ));
    }

    data_valid = true;
    winddir = read_integer16(&mut data);
    if winddir < 0 || winddir > 360 {
        data_valid = false;
    }
    windspeed = read_byte(&mut data) as u8;
    if windspeed > 200 {
        data_valid = false;
    }
    if data_valid {
        info.provide_external_instantaneous_wind(SpeedVector::new(
            Angle::degrees(winddir as f64),
            to_sys_unit(windspeed as f64, Unit::KilometerPerHour),
        ));
    }

    let heading = read_integer16(&mut data);
    if heading >= 0 && heading <= 360 {
        info.attitude.heading = Angle::degrees(heading as f64);
        info.attitude.heading_available.update(info.clock);
    }
    let _ = read_byte(&mut data);
    true
}

/// ParseData
#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn parse_data(mut data: &[u8], info: &mut NmeaInfo) -> bool {
    let mut value = read_integer16(&mut data);
    if value >= 0 && value < 500 {
        info.ground_speed = to_sys_unit(value as f64, Unit::KilometerPerHour);
        info.ground_speed_available.update(info.clock);
    }

    value = read_integer16(&mut data);
    if value >= 0 && value < 500 {
        info.true_airspeed = to_sys_unit(value as f64, Unit::KilometerPerHour);
        info.airspeed_available.update(info.clock);
        info.airspeed_real = true;
    }

    value = read_integer16(&mut data);
    if value >= 0 && value < 500 {
        info.track = Angle::degrees(value as f64);
        info.track_available.update(info.clock);
    }

    value = read_integer16(&mut data);
    if value >= 0 && value <= 360 {
        info.attitude.heading = Angle::degrees(value as f64);
        info.attitude.heading_available.update(info.clock);
    }

    value = read_byte(&mut data) as i16;
    if value >= -50 && value <= 100 {
        info.temperature = Temperature::from_celsius(value as f64);
        info.temperature_available = true;
    }

    let _ = read_byte(&mut data); // im Original ohne Wirkung (0..=100 mit leerem Rumpf)

    value = read_integer16(&mut data);
    if value >= 0 && value <= 300 {
        info.baro_altitude = to_sys_unit(value as f64, Unit::FlightLevel);
        info.baro_altitude_available.update(info.clock);
    }
    true
}

/// HandleSentence
fn handle_sentence(msg: &[u8], info: &mut NmeaInfo) -> bool {
    if crc8ccitt(msg) != 0 {
        println!("ERROR");
        return false;
    }
    if msg[0] != START_BYTE {
        return false;
    }
    let rest = &msg[2..];
    match msg[1] {
        b'a' | b'A' => parse_attitude(rest, info),
        b'w' | b'W' => parse_wind(rest, info),
        b'd' | b'D' => parse_data(rest, info),
        _ => false,
    }
}

/// ExpectedMsgLengthSentence
fn expected_msg_length_sentence(code: u8) -> usize {
    match code {
        b'S' => 3,
        b'w' | b'W' => 9,
        b'a' | b'A' => 10,
        b'd' | b'D' => 12,
        b'M' => 4,
        _ => 0,
    }
}

/// ExpectedMsgLength
fn expected_msg_length(data: &[u8]) -> usize {
    if data[0] == START_BYTE {
        if data.len() > 1 {
            let e = expected_msg_length_sentence(data[1]);
            if e > 0 {
                e + 4
            } else {
                1
            }
        } else {
            4
        }
    } else {
        1
    }
}

impl AnemoiDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { expected_msg_length: 0, head: 0, tail: 0, data: [0; FIFO_SIZE] }
    }

    /// DataReceived (active ist im Original immer true: der Zerstörer ist privat)
    pub fn data_received(&mut self, s: &[u8], info: &mut NmeaInfo) -> bool {
        let mut pos = 0usize;
        let end = s.len();
        loop {
            // rx_buf.Write()
            if self.head == self.tail {
                self.head = 0;
                self.tail = 0;
            } else if self.tail == FIFO_SIZE {
                self.data.copy_within(self.head..self.tail, 0);
                self.tail -= self.head;
                self.head = 0;
            }
            let free = FIFO_SIZE - self.tail;
            if self.head == 0 && self.tail == FIFO_SIZE {
                // rx_buf.IsFull(): Clear + continue (springt zur Schleifenbedingung)
                self.head = 0;
                self.tail = 0;
                self.expected_msg_length = 0;
                if pos < end {
                    continue;
                }
                break;
            }
            let nbytes = end - pos;
            if nbytes > free {
                return true; // do nothing, avoid buffer overflow
            }
            self.data[self.tail..self.tail + nbytes].copy_from_slice(&s[pos..pos + nbytes]);
            pos += nbytes;
            self.tail += nbytes;

            loop {
                if self.head == self.tail {
                    break;
                }
                let size = self.tail - self.head;
                if size < self.expected_msg_length {
                    break;
                }
                self.expected_msg_length = expected_msg_length(&self.data[self.head..self.tail]);
                if size >= self.expected_msg_length {
                    if self.data[self.head] == START_BYTE {
                        let msg = self.data[self.head..self.head + self.expected_msg_length].to_vec();
                        handle_sentence(&msg, info);
                    }
                    self.head += self.expected_msg_length;
                    self.expected_msg_length = 0;
                    info.alive.update(info.clock);
                }
            }

            if pos >= end {
                break;
            }
        }
        true
    }
}
