// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! NMEA/Info.hpp + Info.cpp (Zweig ANDROID/__APPLE__ ohne glink_data).
//! w8a ergänzt: acceleration, settings (ExternalSettings), temperature, humidity, switch_state,
//! device/secondary_device, engine (siehe ext.rs).
//! k27 ergänzt UpdateClock/ExpireWallClock (Uhr als Parameter statt steady_clock::now()).
//! NICHT ÜBERSETZT: glink_data, GetDateTimeAt.
use crate::attitude::AttitudeState;
use crate::ext::{AccelerationState, DeviceInfo, EngineState, ExternalSettings, SwitchState};
use basis_core::atmosphere::temperature::Temperature;
use crate::flarm::FlarmData;
use crate::gps_state::GpsState;
use crate::validity::{Validity, HOUR, MINUTE, SECOND};
use basis_core::atmosphere::air_density::air_density_ratio;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::{BrokenDate, BrokenDateTime, BrokenTime, TimeStamp};
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;


#[derive(Clone, Debug)]
pub struct NmeaInfo {
    pub clock: TimeStamp,
    pub alive: Validity,
    pub gps: GpsState,
    pub acceleration: AccelerationState,
    pub attitude: AttitudeState,
    pub settings: ExternalSettings,
    pub temperature_available: bool,
    pub temperature: Temperature,
    pub humidity_available: bool,
    pub humidity: f64,
    pub switch_state: SwitchState,
    pub device: DeviceInfo,
    pub secondary_device: DeviceInfo,
    pub engine: EngineState,
    pub location_available: Validity,
    pub location: GeoPoint,
    pub track_available: Validity,
    pub track: Angle,
    pub airspeed_real: bool,
    pub ground_speed_available: Validity,
    pub airspeed_available: Validity,
    pub ground_speed: f64,
    pub true_airspeed: f64,
    pub indicated_airspeed: f64,
    pub gps_altitude_available: Validity,
    pub gps_altitude: f64,
    pub static_pressure: AtmosphericPressure,
    pub static_pressure_available: Validity,
    pub pitot_pressure: AtmosphericPressure,
    pub pitot_pressure_available: Validity,
    pub dyn_pressure: AtmosphericPressure,
    pub dyn_pressure_available: Validity,
    pub sensor_calibration_offset: f64,
    pub sensor_calibration_factor: f64,
    pub sensor_calibration_available: Validity,
    pub baro_altitude_available: Validity,
    pub baro_altitude: f64,
    pub pressure_altitude: f64,
    pub pressure_altitude_available: Validity,
    pub baro_altitude_weak: bool,
    pub pressure_altitude_weak: bool,
    pub time_available: Validity,
    pub time: TimeStamp,
    pub date_time_utc: BrokenDateTime,
    pub noncomp_vario_available: Validity,
    pub total_energy_vario_available: Validity,
    pub netto_vario_available: Validity,
    pub noncomp_vario: f64,
    pub total_energy_vario: f64,
    pub netto_vario: f64,
    pub external_wind_available: Validity,
    pub external_wind: SpeedVector,
    pub external_instantaneous_wind_available: Validity,
    pub external_instantaneous_wind: SpeedVector,
    pub variation_available: Validity,
    pub variation: Angle,
    pub heart_rate_available: Validity,
    pub heart_rate: u32,
    pub engine_noise_level_available: Validity,
    pub engine_noise_level: u32,
    pub voltage_available: Validity,
    pub voltage: f64,
    pub battery_level_available: Validity,
    pub battery_level: f64,
    pub stall_ratio: f64,
    pub stall_ratio_available: Validity,
    pub flarm: FlarmData,
}

impl NmeaInfo {
    /// Entspricht dem nullinitialisierten C++-Objekt (der C++-Treiber memset't vor Reset()).
    pub fn zeroed() -> Self {
        let z = Validity::default();
        let p = AtmosphericPressure::zero();
        Self {
            clock: TimeStamp::new(0.0),
            alive: z,
            gps: GpsState::default(),
            acceleration: AccelerationState::default(),
            attitude: AttitudeState::default(),
            settings: ExternalSettings::zeroed(),
            temperature_available: false,
            temperature: Temperature::from_kelvin(0.0),
            humidity_available: false,
            humidity: 0.0,
            switch_state: SwitchState::default(),
            device: DeviceInfo::default(),
            secondary_device: DeviceInfo::default(),
            engine: EngineState::default(),
            location_available: z,
            location: GeoPoint::zero(),
            track_available: z,
            track: Angle::zero(),
            airspeed_real: false,
            ground_speed_available: z,
            airspeed_available: z,
            ground_speed: 0.0,
            true_airspeed: 0.0,
            indicated_airspeed: 0.0,
            gps_altitude_available: z,
            gps_altitude: 0.0,
            static_pressure: p,
            static_pressure_available: z,
            pitot_pressure: p,
            pitot_pressure_available: z,
            dyn_pressure: p,
            dyn_pressure_available: z,
            sensor_calibration_offset: 0.0,
            sensor_calibration_factor: 0.0,
            sensor_calibration_available: z,
            baro_altitude_available: z,
            baro_altitude: 0.0,
            pressure_altitude: 0.0,
            pressure_altitude_available: z,
            baro_altitude_weak: false,
            pressure_altitude_weak: false,
            time_available: z,
            time: TimeStamp::new(0.0),
            date_time_utc: BrokenDateTime::from_date_time(BrokenDate::new(0, 0, 0), BrokenTime::new(0, 0, 0)),
            noncomp_vario_available: z,
            total_energy_vario_available: z,
            netto_vario_available: z,
            noncomp_vario: 0.0,
            total_energy_vario: 0.0,
            netto_vario: 0.0,
            external_wind_available: z,
            external_wind: SpeedVector::new(Angle::zero(), 0.0),
            external_instantaneous_wind_available: z,
            external_instantaneous_wind: SpeedVector::new(Angle::zero(), 0.0),
            variation_available: z,
            variation: Angle::zero(),
            heart_rate_available: z,
            heart_rate: 0,
            engine_noise_level_available: z,
            engine_noise_level: 0,
            voltage_available: z,
            voltage: 0.0,
            battery_level_available: z,
            battery_level: 0.0,
            stall_ratio: 0.0,
            stall_ratio_available: z,
            flarm: FlarmData::default(),
        }
    }

    /// UpdateClock(): im Original `steady_clock::now()`, hier die Uhr als Parameter (k27).
    pub fn update_clock(&mut self, now: TimeStamp) {
        self.clock = now;
    }

    /// ExpireWallClock() (Zweig ANDROID/__APPLE__ ohne `glink_data`); `now` ersetzt `steady_clock::now()`.
    pub fn expire_wall_clock(&mut self, now: TimeStamp) {
        if !self.alive.is_valid() {
            return;
        }
        self.update_clock(now);
        if self.gps.nonexpiring_internal_gps {
            // the internal GPS does not expire
            return;
        }
        self.alive.expire(self.clock, 10 * SECOND);
        if !self.alive.is_valid() {
            self.time_available.clear();
            self.gps.reset();
            self.flarm.clear();
        } else {
            self.time_available.expire(self.clock, 10 * SECOND);
        }
    }

    pub fn movement_detected(&self) -> bool {
        self.ground_speed_available.is_valid() && self.ground_speed > 2.0
    }

    pub fn set_fake_location(&mut self, location: GeoPoint, altitude: f64) {
        self.location = location;
        self.location_available.clear();
        self.gps_altitude = altitude;
        self.gps_altitude_available.clear();
    }

    pub fn get_location_or_invalid(&self) -> GeoPoint {
        if self.location_available.is_valid() { self.location } else { GeoPoint::invalid() }
    }

    pub fn get_any_altitude(&self) -> Option<f64> {
        if self.pressure_altitude_available.is_valid() {
            return Some(self.pressure_altitude);
        }
        if self.baro_altitude_available.is_valid() {
            return Some(self.baro_altitude);
        }
        if self.gps_altitude_available.is_valid() {
            return Some(self.gps_altitude);
        }
        None
    }

    pub fn provide_time(&mut self, time: TimeStamp) {
        self.time = time;
        self.time_available.update(self.clock);
        self.date_time_utc.time = BrokenTime::from_since_midnight_checked(self.time.to_duration() as i64);
    }

    pub fn provide_date(&mut self, date: BrokenDate) {
        self.date_time_utc.date = date;
    }

    pub fn provide_baro_altitude_true(&mut self, value: f64) {
        self.baro_altitude = value;
        self.baro_altitude_weak = false;
        self.baro_altitude_available.update(self.clock);
    }

    pub fn provide_weak_baro_altitude(&mut self, value: f64) {
        if self.baro_altitude_available.is_valid() && !self.baro_altitude_weak {
            return;
        }
        self.baro_altitude = value;
        self.baro_altitude_weak = true;
        self.baro_altitude_available.update(self.clock);
    }

    pub fn clear_weak_baro_altitude(&mut self) {
        if self.baro_altitude_available.is_valid() && self.baro_altitude_weak {
            self.baro_altitude_available.clear();
        }
    }

    pub fn provide_pressure_altitude(&mut self, value: f64) {
        self.pressure_altitude = value;
        self.pressure_altitude_weak = false;
        self.pressure_altitude_available.update(self.clock);
    }

    pub fn provide_weak_pressure_altitude(&mut self, value: f64) {
        if self.pressure_altitude_available.is_valid() && !self.pressure_altitude_weak {
            return;
        }
        self.pressure_altitude = value;
        self.pressure_altitude_weak = true;
        self.pressure_altitude_available.update(self.clock);
    }

    pub fn clear_weak_pressure_altitude(&mut self) {
        if self.pressure_altitude_available.is_valid() && self.pressure_altitude_weak {
            self.pressure_altitude_available.clear();
        }
    }

    pub fn provide_static_pressure(&mut self, value: AtmosphericPressure) {
        self.static_pressure = value;
        self.static_pressure_available.update(self.clock);
    }

    pub fn provide_dynamic_pressure(&mut self, value: AtmosphericPressure) {
        self.dyn_pressure = value;
        self.dyn_pressure_available.update(self.clock);
    }

    pub fn provide_pitot_pressure(&mut self, value: AtmosphericPressure) {
        self.pitot_pressure = value;
        self.pitot_pressure_available.update(self.clock);
    }

    pub fn provide_sensor_calibration(&mut self, value: f64, offset: f64) {
        self.sensor_calibration_factor = value;
        self.sensor_calibration_offset = offset;
        self.sensor_calibration_available.update(self.clock);
    }

    pub fn provide_both_airspeeds(&mut self, ias: f64, tas: f64) {
        self.indicated_airspeed = ias;
        self.true_airspeed = tas;
        self.airspeed_available.update(self.clock);
        self.airspeed_real = true;
    }

    pub fn provide_true_airspeed_with_altitude(&mut self, tas: f64, altitude: f64) {
        self.true_airspeed = tas;
        self.indicated_airspeed = self.true_airspeed / air_density_ratio(altitude);
        self.airspeed_available.update(self.clock);
        self.airspeed_real = true;
    }

    pub fn provide_indicated_airspeed_with_altitude(&mut self, ias: f64, altitude: f64) {
        self.indicated_airspeed = ias;
        self.true_airspeed = self.indicated_airspeed * air_density_ratio(altitude);
        self.airspeed_available.update(self.clock);
        self.airspeed_real = true;
    }

    pub fn provide_true_airspeed(&mut self, tas: f64) {
        match self.get_any_altitude() {
            Some(a) => self.provide_true_airspeed_with_altitude(tas, a),
            None => self.provide_both_airspeeds(tas, tas),
        }
    }

    pub fn provide_indicated_airspeed(&mut self, ias: f64) {
        match self.get_any_altitude() {
            Some(a) => self.provide_indicated_airspeed_with_altitude(ias, a),
            None => self.provide_both_airspeeds(ias, ias),
        }
    }

    pub fn provide_noncomp_vario(&mut self, value: f64) {
        self.noncomp_vario = value;
        self.noncomp_vario_available.update(self.clock);
    }

    pub fn provide_total_energy_vario(&mut self, value: f64) {
        self.total_energy_vario = value;
        self.total_energy_vario_available.update(self.clock);
    }

    pub fn provide_netto_vario(&mut self, value: f64) {
        self.netto_vario = value;
        self.netto_vario_available.update(self.clock);
    }

    pub fn provide_external_wind(&mut self, value: SpeedVector) {
        self.external_wind = value;
        self.external_wind_available.update(self.clock);
    }

    pub fn provide_external_instantaneous_wind(&mut self, value: SpeedVector) {
        self.external_instantaneous_wind = value;
        self.external_instantaneous_wind_available.update(self.clock);
    }

    /// Reset(): UpdateClock() ist nicht deterministisch und hier nicht nachgebildet (clock bleibt);
    /// der Treiber setzt clock danach selbst.
    pub fn reset(&mut self) {
        self.alive.clear();
        self.gps.reset();
        self.acceleration.reset();
        self.attitude.reset();
        self.location_available.clear();
        self.track = Angle::zero();
        self.track_available.clear();
        self.variation_available.clear();
        self.ground_speed_available.clear();
        self.airspeed_available.clear();
        self.ground_speed = 0.0;
        self.true_airspeed = 0.0;
        self.indicated_airspeed = 0.0;
        self.airspeed_real = false;
        self.gps_altitude_available.clear();
        self.static_pressure_available.clear();
        self.dyn_pressure_available.clear();
        self.pitot_pressure_available.clear();
        self.sensor_calibration_available.clear();
        self.baro_altitude_available.clear();
        self.baro_altitude = 0.0;
        self.pressure_altitude_available.clear();
        self.pressure_altitude = 0.0;
        self.time_available.clear();
        self.time = TimeStamp::new(0.0);
        self.date_time_utc = BrokenDateTime::invalid();
        self.noncomp_vario_available.clear();
        self.total_energy_vario_available.clear();
        self.netto_vario_available.clear();
        self.settings.clear();
        self.external_wind_available.clear();
        self.external_instantaneous_wind_available.clear();
        self.temperature_available = false;
        self.humidity_available = false;
        self.heart_rate_available.clear();
        self.engine_noise_level_available.clear();
        self.voltage_available.clear();
        self.battery_level_available.clear();
        self.switch_state.reset();
        self.stall_ratio_available.clear();
        self.device.clear();
        self.secondary_device.clear();
        self.flarm.clear();
        self.engine.reset();
    }

    pub fn expire(&mut self) {
        let c = self.clock;
        if self.location_available.expire(c, 10 * SECOND) {
            self.gps.reset();
        } else {
            self.gps.expire(c);
        }
        self.track_available.expire(c, 10 * SECOND);
        self.ground_speed_available.expire(c, 10 * SECOND);
        if self.airspeed_available.expire(c, 30 * SECOND) {
            self.airspeed_real = false;
        }
        self.gps_altitude_available.expire(c, 30 * SECOND);
        self.static_pressure_available.expire(c, 30 * SECOND);
        self.dyn_pressure_available.expire(c, 30 * SECOND);
        self.pitot_pressure_available.expire(c, 30 * SECOND);
        self.sensor_calibration_available.expire(c, HOUR);
        self.baro_altitude_available.expire(c, 30 * SECOND);
        self.pressure_altitude_available.expire(c, 30 * SECOND);
        self.noncomp_vario_available.expire(c, 5 * SECOND);
        self.total_energy_vario_available.expire(c, 5 * SECOND);
        self.netto_vario_available.expire(c, 5 * SECOND);
        self.settings.expire(c);
        self.external_wind_available.expire(c, 10 * MINUTE);
        self.external_instantaneous_wind_available.expire(c, 10 * SECOND);
        self.heart_rate_available.expire(c, 10 * SECOND);
        self.engine_noise_level_available.expire(c, 30 * SECOND);
        self.voltage_available.expire(c, 5 * MINUTE);
        self.battery_level_available.expire(c, 5 * MINUTE);
        self.flarm.expire(c);
        self.engine.expire(c);
        self.attitude.expire(c);
    }

    pub fn complement(&mut self, add: &NmeaInfo) {
        if !add.alive.is_valid() {
            return;
        }
        if !self.alive.is_valid() {
            self.gps = add.gps;
        }
        self.alive.complement(&add.alive);
        if self.time_available.complement(&add.time_available) {
            self.time = add.time;
            self.date_time_utc = add.date_time_utc;
        }
        self.acceleration.complement(&add.acceleration);
        self.attitude.complement(&add.attitude);
        if self.location_available.complement(&add.location_available) {
            self.location = add.location;
            self.gps = add.gps;
        }
        if self.track_available.complement(&add.track_available) {
            self.track = add.track;
        }
        if self.ground_speed_available.complement(&add.ground_speed_available) {
            self.ground_speed = add.ground_speed;
        }
        if (add.airspeed_real || !self.airspeed_real) && self.airspeed_available.complement(&add.airspeed_available) {
            self.true_airspeed = add.true_airspeed;
            self.indicated_airspeed = add.indicated_airspeed;
            self.airspeed_real = add.airspeed_real;
        }
        if self.gps_altitude_available.complement(&add.gps_altitude_available) {
            self.gps_altitude = add.gps_altitude;
        }
        if self.static_pressure_available.complement(&add.static_pressure_available) {
            self.static_pressure = add.static_pressure;
        }
        if self.dyn_pressure_available.complement(&add.dyn_pressure_available) {
            self.dyn_pressure = add.dyn_pressure;
        }
        if self.pitot_pressure_available.complement(&add.pitot_pressure_available) {
            self.pitot_pressure = add.pitot_pressure;
        }
        if self.sensor_calibration_available.complement(&add.sensor_calibration_available) {
            self.sensor_calibration_factor = add.sensor_calibration_factor;
            self.sensor_calibration_offset = add.sensor_calibration_offset;
        }
        if self.baro_altitude_available.complement(&add.baro_altitude_available) {
            self.baro_altitude = add.baro_altitude;
        }
        if self.pressure_altitude_available.complement(&add.pressure_altitude_available) {
            self.pressure_altitude = add.pressure_altitude;
        }
        if self.noncomp_vario_available.complement(&add.noncomp_vario_available) {
            self.noncomp_vario = add.noncomp_vario;
        }
        if self.total_energy_vario_available.complement(&add.total_energy_vario_available) {
            self.total_energy_vario = add.total_energy_vario;
        }
        if self.netto_vario_available.complement(&add.netto_vario_available) {
            self.netto_vario = add.netto_vario;
        }
        if self.external_wind_available.complement(&add.external_wind_available) {
            self.external_wind = add.external_wind;
        }
        if self.external_instantaneous_wind_available.complement(&add.external_instantaneous_wind_available) {
            self.external_instantaneous_wind = add.external_instantaneous_wind;
        }
        self.settings.complement(&add.settings);
        if !self.temperature_available && add.temperature_available {
            self.temperature = add.temperature;
            self.temperature_available = add.temperature_available;
        }
        // variation_available ist Validity (Info.hpp), Complement(Validity) wie sonst
        if !self.variation_available.is_valid() && add.variation_available.is_valid() {
            self.variation = add.variation;
            self.variation_available = add.variation_available;
        }
        if !self.humidity_available && add.humidity_available {
            self.humidity = add.humidity;
            self.humidity_available = add.humidity_available;
        }
        if self.heart_rate_available.complement(&add.heart_rate_available) {
            self.heart_rate = add.heart_rate;
        }
        if self.engine_noise_level_available.complement(&add.engine_noise_level_available) {
            self.engine_noise_level = add.engine_noise_level;
        }
        if self.voltage_available.complement(&add.voltage_available) {
            self.voltage = add.voltage;
        }
        if self.battery_level_available.complement(&add.battery_level_available) {
            self.battery_level = add.battery_level;
        }
        self.switch_state.complement(&add.switch_state);
        if !self.stall_ratio_available.is_valid() && add.stall_ratio_available.is_valid() {
            self.stall_ratio = add.stall_ratio;
        }
        self.flarm.complement(&add.flarm);
        self.engine.complement(&add.engine);
    }
}
