// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/FreeVario.cpp (402 Zeilen): $PFV/$POV empfangen, Messwerte senden, MC/Bugs/QNH senden.
//
// Abweichungen von der Vorlage (begründet):
//  * Der Block `#ifdef FREEVARIO_EVENT` (InputEvents::eventSendNMEAPort1/2, eventStatusMessage) ist im Original nicht
//    übersetzt, weil FREEVARIO_EVENT in keiner Quelle/Build-Datei definiert ist. Folge: POVParserAndForward gibt immer
//    false zurück (messageValid wird nie gesetzt). CommonInterface/InputEvents/Message werden daher nicht gebraucht.
//  * `calculated` (DerivedInfo) wird als FreeVarioDerived mit den fünf gelesenen Feldern übergeben.
//  * printf("%f") mit |Wert| >= 1e64 überläuft im Original den 80-Byte-Puffer (undefiniertes Verhalten, Absturz);
//    Rust gibt die volle Zahl aus. Der Generator bleibt unter 1e55.
use crate::port::{port_write_nmea, Env, PResult, Port};
use basis_core::atmosphere::pressure::AtmosphericPressure;
use nmea::info::NmeaInfo;
use nmea::input_line::NmeaInputLine;
use nmea::checksum::verify_nmea_checksum;
use nmea::ext::{FLIGHT_CIRCLING, FLIGHT_CRUISE};

/// DeviceRegister free_vario_driver: Name, Anzeigename, Flags SEND_SETTINGS|RECEIVE_SETTINGS
pub const NAME: &str = "FreeVario";
pub const DISPLAY_NAME: &str = "FreeVario";
pub const FLAGS: u32 = 0x180;

/// Felder von DerivedInfo, die OnCalculatedUpdate liest.
#[derive(Clone, Copy, Debug, Default)]
pub struct FreeVarioDerived {
    pub altitude_agl_valid: bool,
    pub altitude_agl: f64,
    pub v_stf: f64,
    pub circling: bool,
    pub average: f64,
}

/// NullOperationEnvironment: nie abgebrochen, Sleep tut nichts.
struct NullEnv;
impl Env for NullEnv {
    fn is_cancelled(&self) -> bool {
        false
    }
    fn sleep(&mut self, _duration: i64) {}
    fn set_progress_range(&mut self, _range: u32) {}
    fn set_progress_position(&mut self, _position: u32) {}
    fn set_error_message(&mut self, _text: &[u8]) {}
}

/// printf("%.<prec>f"): nan/inf ohne Vorzeichen-Nan (Apple/Android-libc drucken "nan"/"inf"/"-inf").
fn pf(prec: usize, v: f64) -> String {
    if v.is_nan() {
        "nan".into()
    } else if v.is_infinite() {
        if v < 0.0 { "-inf".into() } else { "inf".into() }
    } else {
        format!("{:.*}", prec, v)
    }
}

pub struct FreeVarioDevice<'a> {
    pub port: &'a mut dyn Port,
}

impl<'a> FreeVarioDevice<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port }
    }

    fn write(&mut self, s: String, env: &mut dyn Env) -> PResult<()> {
        port_write_nmea(self.port, s.as_bytes(), env)
    }

    /// POVParserAndForward: spiegelt `$POV,C,xxx` an den Port (Puffer 4 Byte = höchstens 3 Zeichen).
    fn pov_parser_and_forward(&mut self, line: &mut NmeaInputLine) -> PResult<bool> {
        let mut env = NullEnv;
        while !line.is_empty() {
            let command = line.read_one_char();
            let buff = line.read_str(4);
            if command == b'C' {
                let mut b = b"POV,C,".to_vec();
                b.extend_from_slice(&buff);
                port_write_nmea(self.port, &b, &mut env)?;
            }
        }
        Ok(false)
    }

    /// PFVParser
    fn pfv_parser(&mut self, line: &mut NmeaInputLine, info: &mut NmeaInfo) -> PResult<bool> {
        let mut env = NullEnv;
        let mut valid = false;
        while !line.is_empty() {
            let ty = line.read_one_char();
            let sub = line.read_one_char();
            if sub == 0 {
                return Ok(valid);
            }
            match ty {
                0 => return Ok(valid),
                b'M' => {
                    if sub == b'S' {
                        let mut mc_in = 0.0;
                        if line.read_checked_f64(&mut mc_in) {
                            info.settings.provide_mac_cready(mc_in, info.clock);
                            valid = true;
                        }
                    } else if sub == b'U' {
                        // std::min(a, 5.0): (5.0 < a) ? 5.0 : a  (NaN bleibt NaN)
                        let a = info.settings.mac_cready + 0.1;
                        let new_mc = if 5.0 < a { 5.0 } else { a };
                        info.settings.provide_mac_cready(new_mc, info.clock);
                        valid = true;
                    } else if sub == b'D' {
                        // std::max(a, 0.0): (a < 0.0) ? 0.0 : a
                        let a = info.settings.mac_cready - 0.1;
                        let new_mc = if a < 0.0 { 0.0 } else { a };
                        info.settings.provide_mac_cready(new_mc, info.clock);
                        valid = true;
                    }
                }
                b'B' => {
                    if sub == b'S' {
                        let mut bugs_in = 0.0;
                        if line.read_checked_f64(&mut bugs_in) {
                            info.settings.provide_bugs((100.0 - bugs_in) / 100.0, info.clock);
                            valid = true;
                        }
                    }
                }
                b'Q' => {
                    if sub == b'S' {
                        let mut qnh_in = 0.0;
                        if line.read_checked_f64(&mut qnh_in) {
                            info.settings.provide_qnh(AtmosphericPressure::hecto_pascal(qnh_in), info.clock);
                            valid = true;
                        }
                    }
                }
                b'F' => {
                    if sub == b'S' {
                        info.switch_state.flight_mode = FLIGHT_CRUISE;
                        valid = true;
                    } else if sub == b'C' {
                        info.switch_state.flight_mode = FLIGHT_CIRCLING;
                        valid = true;
                    }
                }
                b'S' => {
                    if sub == b'S' {
                        let mut v = 0i64;
                        if line.read_checked_long(&mut v) {
                            self.write(format!("PFV,MUT,{}", v as i32), &mut env)?;
                        }
                        valid = true;
                    }
                }
                b'A' => {
                    if sub == b'S' {
                        let mut v = 0i64;
                        if line.read_checked_long(&mut v) {
                            self.write(format!("PFV,ATT,{}", v as i32), &mut env)?;
                        }
                        valid = true;
                    }
                }
                _ => {}
            }
        }
        Ok(valid)
    }

    /// ParseNMEA. Schreibfehler des Ports laufen als Err hinaus (im Original als Ausnahme).
    pub fn parse_nmea(&mut self, string: &[u8], info: &mut NmeaInfo) -> PResult<bool> {
        // const char * des Originals: die Zeile endet am ersten NUL
        let string = &string[..string.iter().position(|&c| c == 0).unwrap_or(string.len())];
        if verify_nmea_checksum(string) {
            let mut line = NmeaInputLine::new(string);
            let ty = line.read_view();
            if ty == b"$PFV" {
                return self.pfv_parser(&mut line, info);
            } else if ty == b"$POV" {
                return self.pov_parser_and_forward(&mut line);
            }
        }
        Ok(false)
    }

    /// OnSensorUpdate
    pub fn on_sensor_update(&mut self, basic: &NmeaInfo) -> PResult<()> {
        let mut env = NullEnv;
        if basic.total_energy_vario_available.is_valid() {
            self.write(format!("PFV,VAR,{}", pf(6, basic.total_energy_vario)), &mut env)?;
        }
        self.write(format!("PFV,VAN,{}", pf(6, basic.netto_vario)), &mut env)
    }

    /// OnCalculatedUpdate
    pub fn on_calculated_update(&mut self, basic: &NmeaInfo, calculated: &FreeVarioDerived) -> PResult<()> {
        let mut env = NullEnv;
        if basic.baro_altitude_available.is_valid() {
            self.write(format!("PFV,HIG,{}", pf(6, basic.baro_altitude)), &mut env)?;
        } else if basic.gps_altitude_available.is_valid() {
            self.write(format!("PFV,HIG,{}", pf(6, basic.gps_altitude)), &mut env)?;
        } else {
            self.write(format!("PFV,HIG,{}", pf(6, 0.0)), &mut env)?;
        }

        if calculated.altitude_agl_valid {
            self.write(format!("PFV,HAG,{}", pf(6, calculated.altitude_agl)), &mut env)?;
        }

        if basic.temperature_available {
            let temp = basic.temperature.to_celsius();
            self.write(format!("PFV,TEM,{}", pf(6, temp)), &mut env)?;
        }

        let true_airspeed_kmh = (basic.true_airspeed * 60.0 * 60.0) / 1000.0;
        self.write(format!("PFV,TAS,{}", pf(6, true_airspeed_kmh)), &mut env)?;

        if basic.ground_speed_available.is_valid() {
            let ground_speed = (basic.ground_speed * 60.0 * 60.0) / 1000.0;
            self.write(format!("PFV,GRS,{}", pf(6, ground_speed)), &mut env)?;
        } else {
            self.write("PFV,GRS,-1".to_string(), &mut env)?;
        }

        let stf_kmh = (calculated.v_stf * 60.0 * 60.0) / 1000.0;
        self.write(format!("PFV,STF,{}", pf(6, stf_kmh)), &mut env)?;

        if calculated.circling {
            self.write("PFV,MOD,C".to_string(), &mut env)?;
        } else {
            self.write("PFV,MOD,S".to_string(), &mut env)?;
        }

        self.write(format!("PFV,VAA,{}", pf(6, calculated.average)), &mut env)?;

        if basic.settings.mac_cready_available.is_valid() {
            self.write(format!("PFV,MCE,{}", pf(2, basic.settings.mac_cready)), &mut env)?;
        }

        if basic.settings.qnh_available.is_valid() {
            let qnh_hp = basic.settings.qnh.get_hecto_pascal();
            self.write(format!("PFV,QNH,{}", pf(6, qnh_hp)), &mut env)?;
        }
        Ok(())
    }

    /// SendCmd: EnableNMEA des AbstractDevice liefert immer true.
    fn send_cmd(&mut self, text: String, env: &mut dyn Env) -> PResult<bool> {
        self.write(text, env)?;
        Ok(true)
    }

    pub fn put_mac_cready(&mut self, mc: f64, env: &mut dyn Env) -> PResult<bool> {
        self.send_cmd(format!("PFV,MCI,{}", pf(2, mc)), env)
    }

    pub fn put_bugs(&mut self, bugs: f64, env: &mut dyn Env) -> PResult<bool> {
        let bugs_as_percentage = (1.0 - bugs) * 100.0;
        self.send_cmd(format!("PFV,BUG,{}", pf(6, bugs_as_percentage)), env)
    }

    pub fn put_qnh(&mut self, pres: &AtmosphericPressure, env: &mut dyn Env) -> PResult<bool> {
        self.send_cmd(format!("PFV,QNH,{}", pf(6, pres.get_hecto_pascal())), env)
    }
}
