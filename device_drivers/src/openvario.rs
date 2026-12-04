// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/OpenVario.cpp (ParseNMEA/POV). NICHT ÜBERSETZT: Put*/Repeat*/OnCalculatedUpdate
//! (Senden über den Port). Die Antwortschleife für '?' läuft mit, schreibt aber nichts.
use crate::util::*;
use crate::Device;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::atmosphere::temperature::Temperature;
use basis_core::units::system::to_sys_unit;
use basis_core::Unit;
use nmea::checksum::verify_nmea_checksum;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;

pub struct OpenVarioDevice;

fn pov(line: &mut NmeaInputLine, info: &mut NmeaInfo) -> bool {
    while !line.is_empty() {
        let t = line.read_one_char();
        if t == 0 {
            break;
        }
        if t == b'?' {
            for _ in 0..10 {
                let q = line.read_view();
                if q.is_empty() {
                    return true;
                }
                // WL/BU/MC/IPO/RPO: Repeat* schreibt nur an den Port (nicht übersetzt)
            }
            return false;
        }
        let Some(mut value) = rc_f64(line) else { break };
        match t {
            b'E' => info.provide_total_energy_vario(value),
            b'H' => {
                info.humidity_available = true;
                info.humidity = value;
            }
            b'P' => info.provide_static_pressure(AtmosphericPressure::hecto_pascal(value)),
            b'Q' => info.provide_dynamic_pressure(AtmosphericPressure::pascal(value)),
            b'R' => info.provide_pitot_pressure(AtmosphericPressure::hecto_pascal(value)),
            b'S' => {
                value = to_sys_unit(value, Unit::KilometerPerHour);
                info.provide_true_airspeed(value);
            }
            b'T' => {
                info.temperature = Temperature::from_celsius(value);
                info.temperature_available = true;
            }
            b'V' => {
                info.voltage = value;
                info.voltage_available.update(info.clock);
            }
            _ => {}
        }
    }
    true
}

impl Device for OpenVarioDevice {
    fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> bool {
        if !verify_nmea_checksum(string) {
            return false;
        }
        let mut line = NmeaInputLine::new(string);
        if line.read_compare(b"$POV") {
            pov(&mut line, info)
        } else {
            false
        }
    }
}
