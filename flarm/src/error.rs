// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/Error.cpp: Textzuordnung. Struktur und Complement: nmea::flarm::FlarmError.

const SEVERITY_STRINGS: [&str; 4] = ["No error", "Information", "Reduced functionality", "Fatal problem"];

pub fn severity_string(severity: u8) -> &'static str {
    SEVERITY_STRINGS.get(severity as usize).copied().unwrap_or("Unknown")
}

const ERROR_STRINGS: [(u16, &str); 36] = [
    (0x11, "Firmware expired"),
    (0x12, "Firmware update error"),
    (0x21, "Voltage Low"),
    (0x22, "UI error"),
    (0x23, "Audio error"),
    (0x24, "ADC error"),
    (0x25, "SDCARD error"),
    (0x27, "LED error"),
    (0x28, "EEPROM error"),
    (0x2c, "GPIO error"),
    (0x29, "General hardware error"),
    (0x2a, "Transponder receiver Mode-C/S/ADS-B unserviceable"),
    (0x31, "GPS communication"),
    (0x32, "Configuration of GPS module"),
    (0x33, "GPS antenna"),
    (0x41, "RF communication"),
    (0x42, "Another FLARM device with the same radio ID is being received"),
    (0x43, "Wrong ICAO 24-bit address or radio ID"),
    (0x51, "Communication"),
    (0x61, "Flash memory"),
    (0x71, "Pressure sensor"),
    (0x81, "Obstacle database expired"),
    (0x91, "Flight recorder"),
    (0x93, "Engine-noise recording not possible"),
    (0xb1, "Invalid obstacle database license"),
    (0xb2, "Invalid IGC feature license"),
    (0xb3, "Invalid AUD feature license"),
    (0xb4, "Invalid ENL feature license"),
    (0xb5, "Invalid RFB feature license"),
    (0xb6, "Invalid TIS feature license"),
    (0x100, "Generic error"),
    (0x101, "Flash File System error"),
    (0x110, "Failure updating firmware of external display"),
    (0x120, "Device is operated outside the designated region. The device does not work."),
    (0x94, "Range analyzer"),
    (0xf1, "Other"),
];

pub fn code_string(code: u16) -> &'static str {
    for (c, s) in ERROR_STRINGS.iter() {
        if *c == code {
            return s;
        }
    }
    "Unknown"
}
