// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Formatter/NMEAFormatter.cpp vollständig (GPRMC, GPGGA, GPGSA, PGRMZ und die Hilfen).
use crate::cfmt::{Arg, snprintf};
use basis_core::Unit;
use basis_core::time::BrokenDateTime;
use basis_core::units::system::to_user_unit;
use math_core::Angle;
use nmea::gps_state::MAXSATELLITES;
use nmea::info::NmeaInfo;

const HELPER_SIZE: usize = 20;

pub fn format_latitude(latitude: Angle) -> Vec<u8> {
    let d = latitude.to_dmm();
    snprintf(
        "%02u%02u.%03u,%c",
        &[
            Arg::u(d.degrees as u64),
            Arg::u(d.minutes as u64),
            Arg::u(d.decimal_minutes as u64),
            Arg::c(if latitude.is_negative() { b'S' } else { b'N' }),
        ],
        HELPER_SIZE,
    )
}

pub fn format_longitude(longitude: Angle) -> Vec<u8> {
    let d = longitude.to_dmm();
    snprintf(
        "%03u%02u.%03u,%c",
        &[
            Arg::u(d.degrees as u64),
            Arg::u(d.minutes as u64),
            Arg::u(d.decimal_minutes as u64),
            Arg::c(if longitude.is_negative() { b'W' } else { b'E' }),
        ],
        HELPER_SIZE,
    )
}

pub fn format_variation(variation: Angle) -> Vec<u8> {
    snprintf(
        "%05.1f,%c",
        &[Arg::f(variation.absolute_degrees()), Arg::c(if variation.is_negative() { b'W' } else { b'E' })],
        HELPER_SIZE,
    )
}

pub fn format_time(time: &BrokenDateTime) -> Vec<u8> {
    snprintf(
        "%02u%02u%02u.00",
        &[Arg::u(time.time.hour as u64), Arg::u(time.time.minute as u64), Arg::u(time.time.second as u64)],
        HELPER_SIZE,
    )
}

pub fn format_date(time: &BrokenDateTime) -> Vec<u8> {
    snprintf(
        "%02u%02u%02u",
        &[Arg::u(time.date.day as u64), Arg::u(time.date.month as u64), Arg::u(time.date.year as u64 % 100)],
        HELPER_SIZE,
    )
}

/// FormatGPRMC(buffer, buffer_size, info): Ergebnis ohne NUL, auf buffer_size-1 gekürzt.
pub fn format_gprmc(buffer_size: usize, info: &NmeaInfo) -> Vec<u8> {
    let lat = format_latitude(info.location.latitude);
    let lon = format_longitude(info.location.longitude);
    let var = format_variation(info.variation);
    let time = format_time(&info.date_time_utc);
    let date = format_date(&info.date_time_utc);

    if info.time_available.is_valid() && info.location_available.is_valid() {
        snprintf(
            "GPRMC,%s,A,%s,%s,%05.1f,%05.1f,%s,%s",
            &[
                Arg::s(&time),
                Arg::s(&lat),
                Arg::s(&lon),
                Arg::f(to_user_unit(info.ground_speed, Unit::Knots)),
                Arg::f(info.track.degrees_value()),
                Arg::s(&date),
                Arg::s(if info.variation_available.is_valid() { &var } else { b"," }),
            ],
            buffer_size,
        )
    } else {
        snprintf("%s", &[Arg::s(b"GPRMC,,V,,,,,,,,,")], buffer_size)
    }
}

/// FormatGPGGA
pub fn format_gpgga(buffer_size: usize, info: &NmeaInfo) -> Vec<u8> {
    let lat = format_latitude(info.location.latitude);
    let lon = format_longitude(info.location.longitude);
    let time = format_time(&info.date_time_utc);

    if info.time_available.is_valid() && info.location_available.is_valid() {
        let sats = if info.gps.satellites_used_available.is_valid() { info.gps.satellites_used } else { 0 };
        snprintf(
            "GPGGA,%s,%s,%s,%u,%02u,%.1f,%.3f,M,,,,0000",
            &[
                Arg::s(&time),
                Arg::s(&lat),
                Arg::s(&lon),
                Arg::u(info.gps.fix_quality as u64),
                Arg::u(sats as u32 as u64),
                Arg::f(info.gps.hdop),
                Arg::f(info.gps_altitude),
            ],
            buffer_size,
        )
    } else {
        snprintf("%s", &[Arg::s(b"GPGGA,,,,,,,,,,M,,,,")], buffer_size)
    }
}

fn gps_status(info: &NmeaInfo) -> u32 {
    if !info.location_available.is_valid() {
        1
    } else if !info.gps_altitude_available.is_valid() {
        2
    } else {
        3
    }
}

/// FormatGPGSA
pub fn format_gpgsa(buffer_size: usize, info: &NmeaInfo) -> Vec<u8> {
    let status = gps_status(info);

    // StaticString<256>: AppendFormat/append schneiden bei 255 Bytes ab (hier nie erreicht: 12 * 3).
    let mut sat_ids: Vec<u8> = Vec::new();
    for i in 0..MAXSATELLITES {
        if info.gps.satellite_ids[i] > 0 && info.gps.satellite_ids_available.is_valid() {
            sat_ids.extend(snprintf("%02u,", &[Arg::u(info.gps.satellite_ids[i] as u32 as u64)], 256));
        } else {
            sat_ids.push(b',');
        }
    }

    if info.gps.satellite_ids_available.is_valid() && info.location_available.is_valid() {
        snprintf(
            "GPGSA,A,%u,%s%.1f,%.1f,%.1f",
            &[
                Arg::u(status as u64),
                Arg::s(&sat_ids),
                Arg::f(info.gps.pdop),
                Arg::f(info.gps.hdop),
                Arg::f(info.gps.vdop),
            ],
            buffer_size,
        )
    } else {
        snprintf("%s", &[Arg::s(b"GPGSA,A,1,,,,,,,,,,,,,,,")], buffer_size)
    }
}

/// FormatPGRMZ
pub fn format_pgrmz(buffer_size: usize, info: &NmeaInfo) -> Vec<u8> {
    let status = gps_status(info);

    if info.baro_altitude_available.is_valid() {
        snprintf("PGRMZ,%.0f,m,%u", &[Arg::f(info.baro_altitude), Arg::u(status as u64)], buffer_size)
    } else {
        snprintf("%s", &[Arg::s(b"PGRMZ,,m,")], buffer_size)
    }
}
