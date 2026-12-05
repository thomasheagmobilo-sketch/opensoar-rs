// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::angle::Angle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoPoint {
    pub longitude: Angle,
    pub latitude: Angle,
}

impl GeoPoint {
    pub const fn new(longitude: Angle, latitude: Angle) -> Self {
        Self { longitude, latitude }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrokenDateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl BrokenDateTime {
    pub const fn new(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Self {
        Self { year, month, day, hour, minute, second }
    }

    pub const fn is_plausible(&self) -> bool {
        self.year >= 1800 && self.year <= 2500 &&
            self.month >= 1 && self.month <= 12 &&
            self.day >= 1 && self.day <= 31 &&
            self.hour < 24 && self.minute < 60 && self.second < 60
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoughTimeDelta {
    minutes: i16,
}

impl RoughTimeDelta {
    pub const fn from_minutes(minutes: i16) -> Self {
        Self { minutes }
    }

    pub const fn as_minutes(&self) -> i32 {
        self.minutes as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunResult {
    pub day_length: f64,
    pub morning_twilight: f64,
    pub evening_twilight: f64,
    pub time_of_noon: f64,
    pub time_of_sunset: f64,
    pub time_of_sunrise: f64,
    pub azimuth: Angle,
}

const SUN_DIAMETER: f64 = 0.53;
const AIR_REFRACTION: f64 = 34.0 / 60.0;

fn fn_day(date_time: BrokenDateTime) -> f64 {
    assert!(date_time.is_plausible());
    let y = date_time.year as i32;
    let m = date_time.month as i32;
    let d = date_time.day as i32;
    let luku = -7 * (y + (m + 9) / 12) / 4 + (275 * m / 9 + d) + y * 367;
    luku as f64 - 730531.5 + (date_time.hour as f64 % 24.0) / 24.0
}

fn get_hour_angle(lat: Angle, declin: Angle) -> Angle {
    let mut dfo = Angle::degrees(SUN_DIAMETER / 2.0 + AIR_REFRACTION);
    if lat.is_negative() {
        dfo.flip();
    }
    let fo = (declin + dfo).tan() * lat.tan();
    Angle::asin(fo) + Angle::quarter_circle()
}

fn get_hour_angle_twilight(lat: Angle, declin: Angle) -> Angle {
    let mut df1 = Angle::degrees(6.0);
    if lat.is_negative() {
        df1.flip();
    }
    let fi = (declin + df1).tan() * lat.tan();
    Angle::asin(fi) + Angle::quarter_circle()
}

fn get_ecliptic_longitude(d: f64, l: Angle) -> Angle {
    let g = Angle::degrees(357.528 + 0.9856003 * d).as_bearing();
    (Angle::degrees(1.915) * g.sin() + l + Angle::degrees(0.02) * (g * 2.0).sin()).as_bearing()
}

fn get_mean_sun_longitude(d: f64) -> Angle {
    Angle::degrees(280.461 + 0.9856474 * d).as_bearing()
}

#[allow(non_snake_case)] // Namen 1:1 zu C++
fn calculate_azimuth(location: GeoPoint, time_hour: f64, time_zone: RoughTimeDelta, dec: Angle) -> Angle {
    let T = time_hour - 12.0 + (time_zone.as_minutes() as f64 / 60.0);
    let t = Angle::degrees(15.0) * T;

    let (lat_sin, lat_cos) = location.latitude.sin_cos();
    let (dec_sin, dec_cos) = dec.sin_cos();
    let (t_sin, t_cos) = t.sin_cos();

    -Angle::from_xy(
        lat_cos * dec_sin - lat_sin * dec_cos * t_cos,
        dec_cos * t_sin,
    )
}

pub fn calc_sun_times(location: GeoPoint, date_time: BrokenDateTime, time_zone: RoughTimeDelta) -> SunResult {
    assert!(date_time.is_plausible());

    let days_to_j2000 = fn_day(date_time);
    let l = get_mean_sun_longitude(days_to_j2000);
    let lambda = get_ecliptic_longitude(days_to_j2000, l);
    let (lambda_sin, lambda_cos) = lambda.sin_cos();

    let obliquity = Angle::degrees(23.439 - 0.0000004 * days_to_j2000);
    let (obliquity_sin, _obliquity_cos) = obliquity.sin_cos();

    let alpha = Angle::from_xy(lambda_cos, _obliquity_cos * lambda_sin);
    let delta = Angle::asin(obliquity_sin * lambda_sin);

    let mut ll = l - alpha;
    if l < Angle::half_circle() {
        ll += Angle::full_circle();
    }

    let equation = 1440.0 * (1.0 - ll / Angle::full_circle());

    let hour_angle = get_hour_angle(location.latitude, delta);
    let hour_angle_twilight = get_hour_angle_twilight(location.latitude, delta);

    // wie C++ BrokenTime::DurationSinceMidnight() (ganze Sekunden) -> duration<double, hours>: Sekunden / 3600.0
    let time_hour = ((date_time.hour as i64 * 3600 + date_time.minute as i64 * 60 + date_time.second as i64) as f64) / 3600.0;
    let azimuth = calculate_azimuth(location, time_hour, time_zone, delta);

    let twilight_hours = (hour_angle_twilight - hour_angle).hours();
    let mut day_length = 2.0 * hour_angle.hours();
    if day_length < 0.0001 {
        day_length = 0.0;
    }

    let mut time_of_sunrise = 12.0 - hour_angle.hours()
        + (time_zone.as_minutes() as f64) / 60.0
        - location.longitude.degrees_value() / 15.0 + equation / 60.0;

    if time_of_sunrise > 24.0 {
        time_of_sunrise -= 24.0;
    }

    let time_of_sunset = time_of_sunrise + day_length;
    let time_of_noon = time_of_sunrise + hour_angle.hours();

    SunResult {
        day_length,
        morning_twilight: time_of_sunrise - twilight_hours,
        evening_twilight: time_of_sunset + twilight_hours,
        time_of_noon,
        time_of_sunset,
        time_of_sunrise,
        azimuth,
    }
}

pub fn calc_azimuth(location: GeoPoint, date_time: BrokenDateTime, time_zone: RoughTimeDelta) -> Angle {
    let days_to_j2000 = fn_day(date_time);
    let l = get_mean_sun_longitude(days_to_j2000);
    let lambda = get_ecliptic_longitude(days_to_j2000, l);
    let (lambda_sin, _lambda_cos) = lambda.sin_cos();

    let obliquity = Angle::degrees(23.439 - 0.0000004 * days_to_j2000);
    let (_, _obliquity_cos) = obliquity.sin_cos();

    let delta = Angle::asin(obliquity.sin() * lambda_sin);
    // wie C++ BrokenTime::DurationSinceMidnight() (ganze Sekunden) -> duration<double, hours>: Sekunden / 3600.0
    let time_hour = ((date_time.hour as i64 * 3600 + date_time.minute as i64 * 60 + date_time.second as i64) as f64) / 3600.0;
    calculate_azimuth(location, time_hour, time_zone, delta)
}
