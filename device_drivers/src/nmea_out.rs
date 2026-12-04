// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/NmeaOut.cpp: nur Registereintrag (create_on_port = nullptr, also kein Gerätetyp)
pub const NAME: &str = "NmeaOut";
pub const DISPLAY_NAME: &str = "NMEA output";
pub const FLAGS: u32 = 0x1 | 0x20; // NMEA_OUT | NO_TIMEOUT
