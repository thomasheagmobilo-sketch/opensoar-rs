// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Computer/BasicComputer.cpp/.hpp

use basis_core::atmosphere::air_density::air_density_ratio;
use basis_core::AtmosphericPressure;
use geo_core::gravity::GRAVITY;
use math_core::util::square;
use math_core::Angle;
use nmea::attitude::AttitudeState;
use nmea::info::NmeaInfo;
use nmea::validity::Validity;

use crate::ground_speed_computer::GroundSpeedComputer;
use crate::settings::{ComputerSettings, FeaturesSettings};
use crate::state::{DerivedInfo, MoreData, VarioInfo};

const INVERSE_G: f64 = 1.0 / GRAVITY;
const INVERSE_2G: f64 = INVERSE_G / 2.0;

/// Gleich dem größeren Validity (std::max: bei Gleichheit der erste).
fn max_validity(a: Validity, b: Validity) -> Validity {
    if a.last < b.last {
        b
    } else {
        a
    }
}

fn fill_vario(data: &mut MoreData) {
    if data.total_energy_vario_available.is_valid() {
        data.brutto_vario = data.total_energy_vario;
        data.brutto_vario_available = data.total_energy_vario_available;

        if !data.netto_vario_available.is_valid() {
            data.netto_vario = data.brutto_vario;
        }
    }
}

fn compute_pressure(basic: &mut NmeaInfo, qnh: AtmosphericPressure) {
    let qnh_available = qnh.is_plausible();
    let static_pressure_available = basic.static_pressure_available.is_valid();
    let pressure_altitude_available = basic.pressure_altitude_available.is_valid();

    if !static_pressure_available {
        if pressure_altitude_available {
            basic.static_pressure = AtmosphericPressure::pressure_altitude_to_static_pressure(basic.pressure_altitude);
            basic.static_pressure_available = basic.pressure_altitude_available;
        } else if basic.baro_altitude_available.is_valid() && qnh_available {
            basic.static_pressure = qnh.qnh_altitude_to_static_pressure(basic.baro_altitude);
            basic.static_pressure_available = basic.baro_altitude_available;
        }
    }

    if !pressure_altitude_available {
        if static_pressure_available {
            basic.pressure_altitude = AtmosphericPressure::static_pressure_to_pressure_altitude(basic.static_pressure);
            basic.pressure_altitude_available = basic.static_pressure_available;
        } else if basic.baro_altitude_available.is_valid() && qnh_available {
            basic.pressure_altitude = qnh.qnh_altitude_to_pressure_altitude(basic.baro_altitude);
            basic.pressure_altitude_available = basic.baro_altitude_available;
        }
    }

    if qnh_available {
        if static_pressure_available {
            basic.baro_altitude = qnh.static_pressure_to_qnh_altitude(basic.static_pressure);
            basic.baro_altitude_available = basic.static_pressure_available;
        } else if pressure_altitude_available {
            basic.baro_altitude = qnh.pressure_altitude_to_qnh_altitude(basic.pressure_altitude);
            basic.baro_altitude_available = basic.pressure_altitude_available;
        }
    } else if !basic.baro_altitude_available.is_valid() && pressure_altitude_available {
        basic.baro_altitude = basic.pressure_altitude;
    }
}

fn compute_nav_altitude(basic: &mut MoreData, features: &FeaturesSettings) {
    basic.nav_altitude = if features.nav_baro_altitude_enabled && basic.baro_altitude_available.is_valid() {
        basic.baro_altitude
    } else {
        basic.gps_altitude
    };
}

fn compute_track(basic: &mut NmeaInfo, last: &NmeaInfo) {
    if basic.track_available.is_valid()
        || !basic.location_available.is_valid()
        || !last.location_available.is_valid()
        || !basic.location_available.modified(&last.location_available)
    {
        return;
    }

    let v = last.location.distance_bearing(&basic.location);
    if v.distance >= 1.0 {
        basic.track = v.bearing;
        basic.track_available = basic.location_available;
    }
}

fn compute_heading(attitude: &mut AttitudeState, basic: &NmeaInfo, calculated: &DerivedInfo) {
    if attitude.heading_available.is_valid() {
        return;
    }

    if !basic.track_available.is_valid() {
        attitude.heading = Angle::zero();
        return;
    }

    if basic.ground_speed_available.is_valid()
        && calculated.wind_available.is_valid()
        && (basic.ground_speed > 0.0 || calculated.wind.is_non_zero())
        && calculated.flight.flying
    {
        let mut x0 = basic.track.fastsine() * basic.ground_speed;
        let mut y0 = basic.track.fastcosine() * basic.ground_speed;
        x0 += calculated.wind.bearing.fastsine() * calculated.wind.norm;
        y0 += calculated.wind.bearing.fastcosine() * calculated.wind.norm;

        attitude.heading = Angle::from_xy(y0, x0).as_bearing();
    } else {
        attitude.heading = basic.track;
    }
    attitude.heading_available = basic.track_available;
}

fn compute_airspeed(basic: &mut NmeaInfo, calculated: &DerivedInfo) {
    if basic.airspeed_available.is_valid() && basic.airspeed_real {
        return;
    }

    let any_altitude = basic.get_any_altitude();

    #[allow(clippy::collapsible_if)] // Struktur des Originals beibehalten
    if !basic.airspeed_available.is_valid() {
        if let Some(alt) = any_altitude {
            let mut dyn_p = 0.0;
            let mut available = false;
            if basic.dyn_pressure_available.is_valid() {
                dyn_p = basic.dyn_pressure.get_hecto_pascal();
                available = true;
            } else if basic.pitot_pressure_available.is_valid() && basic.static_pressure_available.is_valid() {
                dyn_p = basic.pitot_pressure.get_hecto_pascal() - basic.static_pressure.get_hecto_pascal();
                available = dyn_p >= 0.31;
            }
            if available {
                basic.indicated_airspeed = (163.2653061_f64 * dyn_p).sqrt();
                basic.true_airspeed = basic.indicated_airspeed * air_density_ratio(alt);

                let clock = basic.clock;
                basic.airspeed_available.update(clock);
                basic.airspeed_real = true;
                return;
            }
        }
    }

    if !basic.ground_speed_available.is_valid() || !calculated.wind_available.is_valid() || !calculated.flight.flying {
        basic.airspeed_available.clear();
        return;
    }

    let mut true_airspeed_estimated = 0.0;

    let wind = calculated.wind;
    if basic.ground_speed > 0.0 || wind.is_non_zero() {
        let mut x0 = basic.track.fastsine() * basic.ground_speed;
        let mut y0 = basic.track.fastcosine() * basic.ground_speed;
        x0 += wind.bearing.fastsine() * wind.norm;
        y0 += wind.bearing.fastcosine() * wind.norm;

        true_airspeed_estimated = x0.hypot(y0);
    }

    basic.true_airspeed = true_airspeed_estimated;

    basic.indicated_airspeed = true_airspeed_estimated;
    if let Some(alt) = any_altitude {
        basic.indicated_airspeed /= air_density_ratio(alt);
    }

    let clock = basic.clock;
    basic.airspeed_available.update(clock);
    basic.airspeed_real = false;
}

fn compute_energy_height(basic: &mut MoreData) {
    if basic.airspeed_available.is_valid() {
        basic.energy_height = square(basic.true_airspeed) * INVERSE_2G;
    } else {
        basic.energy_height = 0.0;
    }

    basic.te_altitude = basic.nav_altitude + basic.energy_height;
}

fn compute_gps_vario(basic: &mut MoreData, last: &MoreData, last_gps: &MoreData) {
    if basic.noncomp_vario_available.is_valid() && last.noncomp_vario_available.is_valid() {
        let delta_t = basic.noncomp_vario_available.get_time_difference(&last.noncomp_vario_available);

        if delta_t > 0.0 {
            basic.gps_vario = basic.noncomp_vario;
            basic.gps_vario_available = basic.noncomp_vario_available;
        }
    } else if basic.pressure_altitude_available.is_valid() && last.pressure_altitude_available.is_valid() {
        let delta_t = basic.pressure_altitude_available.get_time_difference(&last.pressure_altitude_available);

        if delta_t > 0.0 {
            let delta_h = basic.pressure_altitude - last.pressure_altitude;

            basic.gps_vario = delta_h / delta_t;
            basic.gps_vario_available = basic.pressure_altitude_available;
        }
    } else if basic.baro_altitude_available.is_valid() && last.baro_altitude_available.is_valid() {
        let delta_t = basic.baro_altitude_available.get_time_difference(&last.baro_altitude_available);

        if delta_t > 0.0 {
            let delta_h = basic.baro_altitude - last.baro_altitude;

            basic.gps_vario = delta_h / delta_t;
            basic.gps_vario_available = basic.baro_altitude_available;
        }
    } else if basic.gps_altitude_available.is_valid()
        && last_gps.gps_altitude_available.is_valid()
        && basic.time_available.is_valid()
        && last_gps.time_available.is_valid()
    {
        let delta_t = basic.time - last_gps.time;

        if delta_t > 0.0 {
            let delta_h = basic.gps_altitude - last_gps.gps_altitude;

            basic.gps_vario = delta_h / delta_t;
            basic.gps_vario_available = basic.gps_altitude_available;
        }
    } else {
        basic.gps_vario = 0.0;
        basic.gps_vario_available.clear();
    }
}

fn compute_brutto_vario(basic: &mut MoreData) {
    if basic.total_energy_vario_available.is_valid() {
        basic.brutto_vario = basic.total_energy_vario;
        basic.brutto_vario_available = basic.total_energy_vario_available;
    } else {
        basic.brutto_vario = basic.gps_vario;
        basic.brutto_vario_available = basic.gps_vario_available;
    }
}

fn compute_netto_vario(basic: &mut MoreData, vario: &VarioInfo) {
    if basic.netto_vario_available.is_valid() {
        return;
    }

    basic.netto_vario = basic.brutto_vario - vario.sink_rate;
}

fn compute_dynamics(basic: &mut MoreData, calculated: &DerivedInfo) {
    if !calculated.flight.flying {
        return;
    }

    if basic.ground_speed <= 0.0 && (!calculated.wind_available.is_valid() || calculated.wind.is_zero()) {
        return;
    }

    if !basic.airspeed_available.is_valid() {
        return;
    }

    let angle = (calculated.circling_info.turn_rate_heading * basic.true_airspeed * INVERSE_G).radians_value().atan();

    if !basic.attitude.bank_angle_available.is_valid() {
        basic.attitude.bank_angle = Angle::radians(angle);
        basic.attitude.bank_angle_available = max_validity(basic.attitude.heading_available, basic.airspeed_available);
    }

    if !basic.attitude.pitch_angle_available.is_valid() && basic.total_energy_vario_available.is_valid() {
        basic.attitude.pitch_angle = Angle::from_xy(basic.true_airspeed, basic.gps_vario - basic.total_energy_vario);
        basic.attitude.pitch_angle_available = max_validity(
            max_validity(basic.airspeed_available, basic.gps_vario_available),
            basic.total_energy_vario_available,
        );
    }

    if !basic.acceleration.available {
        basic.acceleration.provide_g_load(1.0 / f64::max(0.001, angle.cos().abs()), false);
    }
}

pub struct BasicComputer {
    pub ground_speed: GroundSpeedComputer,
}

impl Default for BasicComputer {
    fn default() -> Self {
        Self::new()
    }
}

impl BasicComputer {
    pub fn new() -> Self {
        Self { ground_speed: GroundSpeedComputer::new() }
    }

    /// Fill(data, qnh, features)
    pub fn fill(data: &mut MoreData, qnh: AtmosphericPressure, features: &FeaturesSettings) {
        fill_vario(data);
        compute_pressure(&mut data.info, qnh);
        compute_nav_altitude(data, features);
    }

    /// Fill(data, settings_computer)
    pub fn fill_settings(data: &mut MoreData, settings_computer: &ComputerSettings) {
        let qnh = if settings_computer.pressure_available.is_valid() {
            settings_computer.pressure
        } else {
            AtmosphericPressure::zero()
        };
        Self::fill(data, qnh, &settings_computer.features);
    }

    pub fn compute(&mut self, data: &mut MoreData, last: &MoreData, last_gps: &MoreData, calculated: &DerivedInfo) {
        compute_track(&mut data.info, &last_gps.info);

        self.ground_speed.compute(&mut data.info);

        compute_airspeed(&mut data.info, calculated);

        let basic_copy_heading = {
            // ComputeHeading(data.attitude, data, calculated): liest data (Track, Geschwindigkeit), schreibt data.attitude
            let mut att = data.info.attitude;
            compute_heading(&mut att, &data.info, calculated);
            att
        };
        data.info.attitude = basic_copy_heading;

        compute_energy_height(data);
        compute_gps_vario(data, last, last_gps);
        compute_brutto_vario(data);
        compute_netto_vario(data, &calculated.vario);
        compute_dynamics(data, calculated);
    }
}
