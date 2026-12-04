// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;

use crate::{GeoPoint, wgs84};

const K0: f64 = 0.9996;

const E: f64 = 0.00669438;
const E2: f64 = E * E;
const E3: f64 = E2 * E;
const E_P2: f64 = E / (1.0 - E);

const LETTERS: &[u8] = b"CDEFGHJKLMNPQRSTUVWXX\0";

fn calculate_zone_letter(latitude: Angle) -> char {
    let index = ((latitude.degrees_value() + 80.0) / 8.0) as u32;
    if index < LETTERS.len() as u32 {
        LETTERS[index as usize] as char
    } else {
        '\0'
    }
}

fn calculate_zone_number(p: GeoPoint) -> u8 {
    if p.latitude <= Angle::degrees(64.0)
        && p.latitude >= Angle::degrees(56.0)
        && p.longitude <= Angle::degrees(12.0)
        && p.longitude >= Angle::degrees(3.0)
    {
        return 32;
    }

    if p.latitude <= Angle::degrees(84.0)
        && p.latitude >= Angle::degrees(72.0)
        && p.longitude >= Angle::zero()
    {
        if p.longitude <= Angle::degrees(9.0) {
            return 31;
        }
        if p.longitude <= Angle::degrees(21.0) {
            return 33;
        }
        if p.longitude <= Angle::degrees(33.0) {
            return 35;
        }
        if p.longitude <= Angle::degrees(42.0) {
            return 37;
        }
    }

    (((p.longitude.degrees_value() + 180.0) / 6.0) as u32 + 1) as u8
}

fn get_central_meridian(zone_number: u8) -> Angle {
    let zone = (zone_number as u32).wrapping_sub(1) as i32;
    Angle::degrees((zone * 6 - 180 + 3) as f64)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UTM {
    pub zone_number: u8,
    pub zone_letter: char,
    pub easting: f64,
    pub northing: f64,
}

impl UTM {
    pub const fn new(zone_number: u8, zone_letter: char, easting: f64, northing: f64) -> Self {
        Self { zone_number, zone_letter, easting, northing }
    }

    pub fn from_geo_point(p: GeoPoint) -> Self {
        let lat = p.latitude.radians_value();
        let _sin = p.latitude.sin();
        let _cos = p.latitude.cos();
        let _tan = _sin / _cos;
        let tan2 = _tan * _tan;
        let tan4 = tan2 * tan2;

        let mut utm = Self {
            zone_number: calculate_zone_number(p),
            zone_letter: calculate_zone_letter(p.latitude),
            easting: 0.0,
            northing: 0.0,
        };

        let n = wgs84::EQUATOR_RADIUS / (1.0 - E * _sin * _sin).sqrt();
        let c = E_P2 * _cos * _cos;

        let a = _cos
            * (p.longitude.radians_value()
                - get_central_meridian(utm.zone_number).radians_value());
        let a2 = a * a;
        let a3 = a * a2;
        let a4 = a * a3;
        let a5 = a * a4;
        let a6 = a * a5;

        let m = wgs84::EQUATOR_RADIUS
            * ((1.0 - E / 4.0 - 3.0 * E2 / 64.0 - 5.0 * E3 / 256.0) * lat
                - (3.0 * E / 8.0 + 3.0 * E2 / 32.0 + 45.0 * E3 / 1024.0)
                    * (2.0 * lat).sin()
                + (15.0 * E2 / 256.0 + 45.0 * E3 / 1024.0) * (4.0 * lat).sin()
                - (35.0 * E3 / 3072.0) * (6.0 * lat).sin());

        utm.easting = K0 * n
            * (a
                + (1.0 - tan2 + c) * a3 / 6.0
                + (5.0 - 18.0 * tan2 + tan4 + 72.0 * c - 58.0 * E_P2) * a5 / 120.0)
            + 500000.0;

        utm.northing = K0
            * (m
                + n * _tan
                    * (a2 / 2.0
                        + a4 / 24.0 * (5.0 - tan2 + 9.0 * c + 4.0 * c * c)
                        + a6 / 720.0
                            * (61.0 - 58.0 * tan2 + tan4 + 600.0 * c - 330.0 * E_P2)));
        if p.latitude.is_negative() {
            utm.northing += 10000000.0;
        }

        utm
    }

    pub fn to_geo_point(&self) -> GeoPoint {
        let x = self.easting - 500000.0;
        let mut y = self.northing;

        if self.zone_letter < 'N' {
            y -= 10000000.0;
        }

        let m = y / K0;
        let mu = m
            / (wgs84::EQUATOR_RADIUS
                * (1.0 - E / 4.0 - 3.0 * E2 / 64.0 - 5.0 * E3 / 256.0));
        let _e_sqrt = (1.0 - E).sqrt();
        let _e = (1.0 - _e_sqrt) / (1.0 + _e_sqrt);
        let _e2 = _e * _e;
        let _e3 = _e * _e2;
        let _e4 = _e * _e3;
        let _e5 = _e * _e4;

        let phi1rad = Angle::radians(
            mu + (3.0 / 2.0 * _e - 27.0 / 32.0 * _e3 + 269.0 / 512.0 * _e5)
                * (2.0 * mu).sin()
                + (21.0 / 16.0 * _e2 - 55.0 / 32.0 * _e4) * (4.0 * mu).sin()
                + (151.0 / 96.0 * _e3 - 417.0 / 128.0 * _e5) * (6.0 * mu).sin()
                + (1097.0 / 512.0 * _e4) * (8.0 * mu).sin(),
        );

        let _sin = phi1rad.sin();
        let sin2 = _sin * _sin;
        let _cos = phi1rad.cos();
        let _tan = _sin / _cos;
        let tan2 = _tan * _tan;
        let tan4 = tan2 * tan2;

        let _e_sin2_sqrt = (1.0 - E * sin2).sqrt();
        let _e_sin2_sqrt3 = _e_sin2_sqrt * _e_sin2_sqrt * _e_sin2_sqrt;
        let n = wgs84::EQUATOR_RADIUS / _e_sin2_sqrt;
        let c = E * _cos * _cos;
        let c2 = c * c;
        let _r = wgs84::EQUATOR_RADIUS * (1.0 - E) / _e_sin2_sqrt3;

        let d = x / (n * K0);
        let d2 = d * d;
        let d3 = d * d2;
        let d4 = d * d3;
        let d5 = d * d4;
        let d6 = d * d5;

        let latitude = phi1rad.radians_value()
            - (n * _tan / _r)
                * (d2 / 2.0
                    - d4 / 24.0
                        * (5.0 + 3.0 * tan2 + 10.0 * c - 4.0 * c2 - 9.0 * E_P2)
                    + d6 / 720.0
                        * (61.0 + 90.0 * tan2 + 298.0 * c + 45.0 * tan4
                            - 252.0 * E_P2 - 3.0 * c2));

        let longitude = (d - d3 / 6.0 * (1.0 + 2.0 * tan2 + c)
            + d5 / 120.0
                * (5.0 - 2.0 * c + 28.0 * tan2 - 3.0 * c2 + 8.0 * E_P2 + 24.0 * tan4))
            / _cos;

        GeoPoint::new(
            Angle::radians(longitude) + get_central_meridian(self.zone_number),
            Angle::radians(latitude),
        )
    }
}
