// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/Generic.cpp: leere Ableitung von AbstractDevice (ParseNMEA liefert false)
use crate::Device;
use nmea::info::NmeaInfo;

pub const NAME: &str = "Generic";
pub const DISPLAY_NAME: &str = "Generic";
pub const FLAGS: u32 = 0;

pub struct GenericDevice;

impl Device for GenericDevice {
    fn parse_nmea(&mut self, _line: &[u8], _info: &mut NmeaInfo) -> bool {
        false
    }
}
