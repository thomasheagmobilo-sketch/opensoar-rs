// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/FlyNet.cpp (ParseNMEA, ParsePRS, ParseBAT) samt WindowFilter<40>.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use nmea::info::NmeaInfo;

/// WindowFilter<max> (Math/WindowFilter.hpp + AvFilter.hpp).
pub struct WindowFilter<const MAX: usize> {
    x: Vec<f64>,
    i: usize,
}

impl<const MAX: usize> WindowFilter<MAX> {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { x: Vec::new(), i: 0 }
    }

    pub fn update(&mut self, x0: f64) -> bool {
        if self.x.len() < MAX {
            self.x.push(x0);
            return self.x.len() == MAX;
        }
        self.x[self.i] = x0;
        self.i = (self.i + 1) % MAX;
        self.x.len() == MAX
    }

    /// std::accumulate(x.begin(), x.end(), 0.0) / x.size()
    pub fn average(&self) -> f64 {
        let mut s = 0.0;
        for v in &self.x {
            s += *v;
        }
        s / self.x.len() as f64
    }

    pub fn reset(&mut self) {
        self.x.clear();
        self.i = 0;
    }
}

pub struct FlyNetDevice {
    vario_filter: WindowFilter<40>,
}

impl FlyNetDevice {
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { vario_filter: WindowFilter::new() }
    }

    fn parse_bat(&mut self, content: &[u8], info: &mut NmeaInfo) -> bool {
        if let Some(value) = strtol16(content) {
            info.battery_level = value as f64 * 10.;
            info.battery_level_available.update(info.clock);
        }
        true
    }

    fn parse_prs(&mut self, content: &[u8], info: &mut NmeaInfo) -> bool {
        let frequency: f64 = 1. / 0.048;
        if let Some(value) = strtol16(content) {
            let pressure = AtmosphericPressure::pascal(value as f64);
            if info.static_pressure_available.is_valid() {
                let last_pressure = info.static_pressure;
                let alt = AtmosphericPressure::static_pressure_to_pressure_altitude(pressure);
                let last_alt = AtmosphericPressure::static_pressure_to_pressure_altitude(last_pressure);
                let vario = (alt - last_alt) * frequency;
                self.vario_filter.update(vario);
                let vario_filtered = self.vario_filter.average();
                info.provide_noncomp_vario(vario_filtered);
            } else {
                self.vario_filter.reset();
            }
            info.provide_static_pressure(pressure);
        }
        true
    }
}

impl Device for FlyNetDevice {
    fn parse_nmea(&mut self, line: &[u8], info: &mut NmeaInfo) -> bool {
        let line = match line.iter().position(|&c| c == 0) {
            Some(p) => &line[..p],
            None => line,
        };
        if let Some(prs) = line.strip_prefix(b"_PRS ") {
            self.parse_prs(prs, info)
        } else if let Some(bat) = line.strip_prefix(b"_BAT ") {
            self.parse_bat(bat, info)
        } else {
            false
        }
    }
}
