// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::atmosphere::{Temperature, calculate_dew_point};

pub const HEIGHT_STEP: u32 = 100;
const DALR: f64 = -0.00974;
const TI_THRESHOLD: f64 = -1.6;

#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub air_temperature: Temperature,
    pub dewpoint: Temperature,
    pub dry_temperature: Temperature,
    pub thermal_index: Temperature,
    pub has_data: bool,
    pub has_dewpoint: bool,
    pub thermal_height: f64,
    pub cloud_base: f64,
}

impl Default for Level {
    fn default() -> Self {
        Self {
            air_temperature: Temperature::from_native(0.0),
            dewpoint: Temperature::from_native(0.0),
            dry_temperature: Temperature::from_native(0.0),
            thermal_index: Temperature::from_native(0.0),
            has_data: false,
            has_dewpoint: false,
            thermal_height: 0.0,
            cloud_base: 0.0,
        }
    }
}

impl Level {
    pub fn update_temps(
        &mut self,
        humidity_valid: bool,
        humidity: f64,
        temperature: Temperature,
    ) {
        if humidity_valid {
            let dew = calculate_dew_point(temperature, humidity);
            if self.dewpoint_empty() {
                self.dewpoint = dew;
            } else {
                self.dewpoint = (dew + self.dewpoint) / 2.0;
            }
            self.has_dewpoint = true;
        }
        if self.empty() {
            self.air_temperature = temperature;
        } else {
            self.air_temperature = (temperature + self.air_temperature) / 2.0;
        }
        self.has_data = true;
    }

    pub fn update_thermal_index(&mut self, h_agl: f64, max_ground_temperature: Temperature) {
        self.dry_temperature =
            max_ground_temperature + Temperature::from_kelvin(DALR * h_agl);
        self.thermal_index = self.air_temperature - self.dry_temperature;
    }

    pub const fn empty(&self) -> bool {
        !self.has_data
    }

    pub const fn dewpoint_empty(&self) -> bool {
        !self.has_dewpoint
    }

    pub fn reset(&mut self) {
        self.has_data = false;
        self.has_dewpoint = false;
    }
}

#[derive(Clone, Debug)]
pub struct CuSonde {
    pub max_ground_temperature: Temperature,
    pub ground_height: f64,
    pub last_level: u16,
    pub cslevels: Vec<Level>,
    pub thermal_height: f64,
    pub cloud_base: f64,
}

pub struct Measurement {
    pub flying: bool,
    pub temperature_available: bool,
    pub temperature: Temperature,
    pub humidity_available: bool,
    pub humidity: f64,
    pub any_altitude: Option<f64>,
    pub altitude_agl: f64,
}

impl CuSonde {
    pub fn new() -> Self {
        let mut result = Self {
            max_ground_temperature: Temperature::from_celsius(25.0),
            ground_height: 0.0,
            last_level: 0,
            cslevels: vec![Level::default(); 100],
            thermal_height: 0.0,
            cloud_base: 0.0,
        };
        result.reset();
        result
    }

    pub fn reset(&mut self) {
        self.last_level = 0;
        self.thermal_height = 0.0;
        self.cloud_base = 0.0;
        self.ground_height = 0.0;
        self.max_ground_temperature = Temperature::from_celsius(25.0);
        for level in &mut self.cslevels {
            level.reset();
        }
    }

    pub fn set_forecast_temperature(&mut self, value: Temperature) {
        if self.max_ground_temperature == value {
            return;
        }
        self.max_ground_temperature = value;
        let mut zlevel = 0usize;
        self.cloud_base = -1.0;
        self.thermal_height = -1.0;
        let mut h_agl = -self.ground_height;
        for level in 0..self.cslevels.len() {
            self.cslevels[level].update_thermal_index(h_agl, self.max_ground_temperature);
            if !self.cslevels[level].empty() {
                zlevel = level;
            }
            if self.cslevels[level].empty() && zlevel != 0 {
                break;
            }
            h_agl += HEIGHT_STEP as f64;
        }
        for level in 0..=zlevel {
            self.find_thermal_height(level as u16);
            self.find_cloud_base(level as u16);
        }
    }

    pub fn update_measurements(&mut self, m: &Measurement) {
        if !m.flying {
            return;
        }
        if !m.temperature_available {
            return;
        }
        let altitude = match m.any_altitude {
            Some(a) => a,
            None => return,
        };
        let level = (altitude.max(0.0) as i64 / HEIGHT_STEP as i64) as u16;
        if level as usize >= self.cslevels.len() {
            return;
        }
        if (level as i32 - self.last_level as i32).abs() > 1 {
            self.last_level = level;
            return;
        }
        if (level as i32 - self.last_level as i32).abs() == 0 {
            return;
        }
        self.ground_height = m.altitude_agl;

        if level > self.last_level {
            self.cslevels[level as usize].update_temps(
                m.humidity_available,
                m.humidity,
                m.temperature,
            );
            let h_agl = level as f64 * HEIGHT_STEP as f64 - self.ground_height;
            self.cslevels[level as usize]
                .update_thermal_index(h_agl, self.max_ground_temperature);
            if level > 0 {
                self.find_thermal_height(level - 1);
                self.find_cloud_base(level - 1);
            }
        } else {
            let upper = level as usize + 1;
            self.cslevels[upper].update_temps(
                m.humidity_available,
                m.humidity,
                m.temperature,
            );
            let h_agl = upper as f64 * HEIGHT_STEP as f64 - self.ground_height;
            self.cslevels[upper].update_thermal_index(h_agl, self.max_ground_temperature);
            if (level as usize) < self.cslevels.len() - 1 {
                self.find_thermal_height(level);
                self.find_cloud_base(level);
            }
        }
        self.last_level = level;
    }

    pub fn find_thermal_height(&mut self, level: u16) {
        let l = level as usize;
        if self.cslevels[l + 1].empty() {
            return;
        }
        if self.cslevels[l].empty() {
            return;
        }
        let dti = self.cslevels[l + 1].thermal_index - self.cslevels[l].thermal_index;
        self.cslevels[l].thermal_height = -1.0;
        if dti.absolute() < Temperature::from_kelvin(0.001) {
            return;
        }
        let dlevel = (TI_THRESHOLD - self.cslevels[l].thermal_index.to_kelvin())
            / dti.to_kelvin();
        let dthermalheight = (level as f64 + dlevel) * HEIGHT_STEP as f64;
        if dlevel > 1.0
            && level + 2 < self.cslevels.len() as u16
            && !self.cslevels[level as usize + 2].empty()
        {
            return;
        }
        if dlevel > 0.0 {
            self.cslevels[l].thermal_height = dthermalheight;
            self.thermal_height = dthermalheight;
        }
    }

    pub fn find_cloud_base(&mut self, level: u16) {
        let l = level as usize;
        if self.cslevels[l + 1].dewpoint_empty() {
            return;
        }
        if self.cslevels[l].dewpoint_empty() {
            return;
        }
        let dti = (self.cslevels[l + 1].dry_temperature - self.cslevels[l + 1].dewpoint)
            - (self.cslevels[l].dry_temperature - self.cslevels[l].dewpoint);
        self.cslevels[l].cloud_base = -1.0;
        if dti.absolute() < Temperature::from_kelvin(0.001) {
            return;
        }
        let dlevel = -(self.cslevels[l].dry_temperature - self.cslevels[l].dewpoint).to_kelvin()
            / dti.to_kelvin();
        let dcloudbase = (level as f64 + dlevel) * HEIGHT_STEP as f64;
        if dlevel > 1.0
            && level + 2 < self.cslevels.len() as u16
            && !self.cslevels[level as usize + 2].empty()
        {
            return;
        }
        if dlevel > 0.0 {
            self.cslevels[l].cloud_base = dcloudbase;
            self.cloud_base = dcloudbase;
        }
    }
}

impl Default for CuSonde {
    fn default() -> Self {
        Self::new()
    }
}
