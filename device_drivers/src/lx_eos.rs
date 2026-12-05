// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/LX_EOS/LXEosParser.cpp + LXEosDevice.cpp (ParseNMEA, LXWP0, LXWP1, LXWP2, LXWP3,
//! HasReliableAltOffset). LXWP1 stammt aus LX/Parser.cpp (LXDevice::LXWP1).
//! Polar/Referenzmasse (CalculateDevicePolarReferenceMass): ohne OnCalculatedUpdate bleibt
//! xcsoar_polar ungültig, device_reference_mass_uptodate bleibt false -> Ballast wird nie geliefert.
//! Die Polar-Zustandsführung (vario_settings) wirkt nicht auf NMEAInfo und ist NICHT ÜBERSETZT, ebenso
//! OnCalculatedUpdate, LinkTimeout, Put*, SendNewSettings, Declare, Download.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use geo_core::SpeedVector;
use math_core::Angle;
use nmea::c_parse::strtoul;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

#[derive(Default)]
struct AltitudeOffset {
    known: bool,
    reliable: bool,
    last_received: i16,
    meters: f32,
}

#[derive(Default)]
pub struct LxEosDevice {
    altitude_offset: AltitudeOffset,
}

/// VersionNumber(string_view): major.minor.patch per strtoul (unsigned, abgeschnitten).
#[allow(unused_assignments)] // Zuweisungsfolge wie C++ (Treiber/Port 1:1)
fn version_number(s: &[u8]) -> (u32, u32, u32) {
    let (mut major, mut minor, mut patch) = (0u32, 0u32, 0u32);
    let (v, mut p) = strtoul(s, 0, 10);
    major = v as u32;
    if p < s.len() && s[p] == b'.' {
        p += 1;
        let (v, q) = strtoul(s, p, 10);
        minor = v as u32;
        p = q;
        if p < s.len() && s[p] == b'.' {
            p += 1;
            let (v, _) = strtoul(s, p, 10);
            patch = v as u32;
        }
    }
    (major, minor, patch)
}

#[allow(clippy::nonminimal_bool)] // bitgleich zu C++: NaN-Verhalten
fn has_reliable_alt_offset(info: &NmeaInfo) -> bool {
    if info.device.product.as_bytes() == b"LX Eos" {
        let v = version_number(info.device.software_version.as_bytes());
        // VersionNumber >= VersionNumber(1,7)  ==  !(v < (1,7,0))
        if !(v < (1, 7, 0)) {
            return true;
        }
    }
    false
}

impl LxEosDevice {
    fn lxwp0(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        line.skip();
        let airspeed_o = rc_f64(line);
        if let Some(altitude_true) = rc_f64(line) {
            if self.altitude_offset.known && self.altitude_offset.reliable {
                info.provide_pressure_altitude(altitude_true - self.altitude_offset.meters as f64);
            } else {
                info.provide_baro_altitude_true(altitude_true);
            }
        }
        if let Some(airspeed) = airspeed_o {
            info.provide_true_airspeed(to_sys_unit(airspeed, Unit::KilometerPerHour));
        }
        let mut vario = 0.0f64;
        let mut vario_ok = true;
        let mut value = 0.0f64;
        const FIR: [f64; 6] = [-0.0421, 0.1628, 0.3793, 0.3793, 0.1628, -0.0421];
        for fir_b in FIR {
            vario_ok = vario_ok
                && match rc_f64(line) {
                    Some(v) => {
                        value = v;
                        true
                    }
                    None => false,
                };
            vario += value * fir_b;
        }
        if vario_ok {
            info.provide_total_energy_vario(vario);
        }
        line.skip_n(1);
        line.skip_n(1);
        let wind_direction = rc_f64(line);
        let wind_speed = if wind_direction.is_some() { rc_f64(line) } else { None };
        if let (Some(d), Some(s)) = (wind_direction, wind_speed) {
            let wind = SpeedVector::new(Angle::degrees(d), to_sys_unit(s, Unit::KilometerPerHour));
            info.provide_external_wind(wind);
        }
        true
    }

    fn lxwp2(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let Some(mc) = rc_f64(line) else { return false };
        let Some(_bal) = rc_f64(line) else { return false };
        let Some(bugs) = rc_f64(line) else { return false };
        let Some(_pa) = rc_f64(line) else { return false };
        let Some(_pb) = rc_f64(line) else { return false };
        let Some(_pc) = rc_f64(line) else { return false };
        line.skip_n(1);
        let clock = info.clock;
        info.settings.provide_mac_cready(mc, clock);
        let bugs_xcsoar = (100.0 - bugs) / 100.0;
        info.settings.provide_bugs(bugs_xcsoar, clock);
        true
    }

    fn lxwp3(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
        let Some(value) = rc_f64(line) else { return false };
        if !self.altitude_offset.known || value != self.altitude_offset.last_received as f64 {
            // double -> int16_t: arm64 sättigt auf int32 und schneidet dann ab
            self.altitude_offset.last_received = (value as i32) as i16;
            self.altitude_offset.meters = to_sys_unit(value, Unit::Feet) as f32;
            let qnh = AtmosphericPressure::pressure_altitude_to_static_pressure(-(self.altitude_offset.meters as f64));
            let clock = info.clock;
            info.settings.provide_qnh(qnh, clock);
            self.altitude_offset.known = true;
        }
        true
    }
}

impl Device for LxEosDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        let t = line.read_view();
        if t == b"$LXWP0" {
            self.lxwp0(&mut line, info)
        } else if t == b"$LXWP1" {
            let product = line.read_view();
            let serial = line.read_view();
            let sw = line.read_view();
            let hw = line.read_view();
            info.device.product.set(&product);
            info.device.serial.set(&serial);
            info.device.software_version.set(&sw);
            info.device.hardware_version.set(&hw);
            self.altitude_offset.reliable = has_reliable_alt_offset(info);
            true
        } else if t == b"$LXWP2" {
            self.lxwp2(&mut line, info)
        } else if t == b"$LXWP3" {
            self.lxwp3(&mut line, info)
        } else {
            false
        }
    }
}
