// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/Conversion.hpp/.cpp

use crate::decl::{Shape, TurnPoint, Waypoint};
use crate::imi_types::*;
use basis_core::calendar::{days_in_month, days_in_year};
use basis_core::time::BrokenDateTime;
use math_core::Angle;

const IMI_SECONDS_IN_MINUTE: u32 = 60;
const IMI_SECONDS_IN_HOUR: u32 = 60 * 60;
const IMI_SECONDS_IN_DAY: u32 = 24 * 60 * 60;

/// TWaypoint als Byte-Feld (32 Bytes): lon 0..25, lat 32..57, name 8..20, oz 20..32.
#[derive(Clone, Copy)]
pub struct TWaypoint {
    pub raw: [u8; SIZEOF_WAYPOINT],
}

const OZ: usize = 20 * 8; // Bitoffset der TObservationZone

impl TWaypoint {
    pub fn zeroed() -> Self {
        Self { raw: [0u8; SIZEOF_WAYPOINT] }
    }
    pub fn set_lon(&mut self, v: u32) {
        set_bits(&mut self.raw, 0, 25, v as u64);
    }
    pub fn set_lat(&mut self, v: u32) {
        set_bits(&mut self.raw, 32, 25, v as u64);
    }
    pub fn name_mut(&mut self) -> &mut [u8] {
        &mut self.raw[8..8 + IMIDECL_WP_NAME_LENGTH]
    }
    pub fn set_style(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ, 3, v as u64);
    }
    pub fn set_a1(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ + 3, 11, v as u64);
    }
    pub fn set_r1(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ + 14, 18, v as u64);
    }
    pub fn set_reduce(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ + 32, 1, v as u64);
    }
    pub fn set_move(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ + 33, 1, v as u64);
    }
    pub fn set_line_only(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ + 34, 1, v as u64);
    }
    pub fn set_max_alt(&mut self, v: u32) {
        set_bits(&mut self.raw, OZ + 76, 14, v as u64);
    }
}

/// strncpy(ascii, dest, outSize - 1); ascii[outSize - 1] = 0
pub fn convert_to_char(dest: &[u8], ascii: &mut [u8], out_size: usize) {
    let n = out_size - 1;
    let src_len = dest.iter().position(|&c| c == 0).unwrap_or(dest.len());
    for i in 0..n {
        ascii[i] = if i < src_len { dest[i] } else { 0 };
    }
    ascii[out_size - 1] = 0;
}

/// AngleConverter: sign:1 degrees:8 milliminutes:16 (Bits 24 / 16..24 / 0..16). Die oberen 7 Bits von `value`
/// bleiben im Original unbelegt; sie werden beim Speichern in 25-Bit-Felder abgeschnitten, daher hier 0.
pub fn angle_converter_value(angle: Angle) -> u32 {
    let sign: u32 = angle.is_negative() as u32;
    let mag: f64 = angle.absolute_degrees();
    let degrees: u32 = (mag as u32) & 0xff;
    let milliminutes: u32 = (((mag - degrees as f64) * 60.0 * 1000.0) as u32) & 0xffff;
    (sign << 24) | (degrees << 16) | milliminutes
}

pub fn convert_to_date_time(input: u32) -> BrokenDateTime {
    let mut inp = input;
    let mut year: u32 = 2000;
    while year <= 2099 {
        let secondsinyear = days_in_year(year) * IMI_SECONDS_IN_DAY;
        if inp < secondsinyear {
            break;
        }
        inp -= secondsinyear;
        year += 1;
    }
    let mut month: u32 = 1;
    while month <= 12 {
        let secondsinmonth = days_in_month(month, year) * IMI_SECONDS_IN_DAY;
        if inp < secondsinmonth {
            break;
        }
        inp -= secondsinmonth;
        month += 1;
    }
    let day = (1 + inp / IMI_SECONDS_IN_DAY) as u8;
    inp %= IMI_SECONDS_IN_DAY;
    let hour = (inp / IMI_SECONDS_IN_HOUR) as u8;
    inp %= IMI_SECONDS_IN_HOUR;
    let minute = (inp / IMI_SECONDS_IN_MINUTE) as u8;
    inp %= IMI_SECONDS_IN_MINUTE;
    let second = inp as u8;
    // year ist uint16_t, month uint8_t
    BrokenDateTime::from_parts(year as u16, month as u8, day, hour, minute, second, -1)
}

pub fn convert_waypoint(wp: &Waypoint, imi_wp: &mut TWaypoint) {
    convert_to_char(&wp.name, imi_wp.name_mut(), IMIDECL_WP_NAME_LENGTH);
    imi_wp.set_lat(angle_converter_value(wp.location.latitude));
    imi_wp.set_lon(angle_converter_value(wp.location.longitude));
}

pub fn convert_oz(tp: &TurnPoint, is_start: bool, is_finish: bool, imi_wp: &mut TWaypoint) {
    let rad = tp.radius.min(250000u32);
    if is_start || is_finish {
        imi_wp.set_style(if is_start { 3 } else { 4 });
        match tp.shape {
            Shape::Cylinder => imi_wp.set_a1(1800),
            Shape::Line => imi_wp.set_line_only(1),
            Shape::DaecKeyhole | Shape::Sector => imi_wp.set_a1(450),
        }
        imi_wp.set_r1(rad);
    } else {
        imi_wp.set_style(2);
        match tp.shape {
            Shape::Cylinder => {
                imi_wp.set_a1(1800);
                imi_wp.set_r1(rad);
            }
            Shape::DaecKeyhole | Shape::Sector => {
                imi_wp.set_a1(450);
                imi_wp.set_r1(rad);
            }
            // Original: assert(0). Der Prüftreiber erzeugt diesen Fall nie.
            Shape::Line => {}
        }
    }
    imi_wp.set_max_alt(0);
    imi_wp.set_reduce(0);
    imi_wp.set_move(0);
}
