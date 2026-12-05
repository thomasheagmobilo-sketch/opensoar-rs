// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Device/Driver/EW.cpp (Declare, LinkTimeout; der Treiber hat keinen Empfangsteil).
use crate::decl::{Declaration, Waypoint};
use crate::port::{Env, PResult, Port, PortError, MS, SEC};
use profile_core::truncate_string::copy_truncate_string;

/// DeviceRegister ew_driver: Name, Anzeigename, Flags DECLARE (0x2)
pub const NAME: &str = "EW Logger";
pub const DISPLAY_NAME: &str = "EW Logger";
pub const FLAGS: u32 = 0x2;

const EXPECT_TIMEOUT: i64 = 2 * SEC;

/// WriteWithChecksum: String, dann "%02X\r\n" der NMEA-Prüfsumme (ohne '$')
fn write_with_checksum(port: &mut dyn Port, s: &[u8], env: &mut dyn Env) -> PResult<()> {
    port.full_write(s, env, SEC)?;
    let tail = format!("{:02X}\r\n", nmea::checksum::nmea_checksum(s));
    port.full_write(tail.as_bytes(), env, SEC)
}

/// convert_string: strncpy(size-1) + NUL; liefert die Bytes bis zum NUL
fn convert_string(size: usize, src: &[u8]) -> Vec<u8> {
    src.iter().take(size - 1).take_while(|&&b| b != 0).copied().collect()
}

/// "%-<w>s": links ausgerichtet, mit Leerzeichen aufgefüllt
fn pad(out: &mut Vec<u8>, s: &[u8], w: usize) {
    out.extend_from_slice(s);
    for _ in s.len()..w {
        out.push(b' ');
    }
}

/// (int)double wie auf arm64 (saturierend, NaN -> 0)
fn to_int(v: f64) -> i32 {
    v as i32
}

pub struct EwDevice<'a> {
    pub port: &'a mut dyn Port,
    pub ew_decel_tp_index: i32,
}

impl<'a> EwDevice<'a> {
    pub fn new(port: &'a mut dyn Port) -> Self {
        Self { port, ew_decel_tp_index: 0 }
    }

    fn try_connect(&mut self, env: &mut dyn Env) -> PResult<bool> {
        let mut retries = 10;
        loop {
            retries -= 1;
            if retries == 0 {
                break;
            }
            self.port.full_write(b"##\r\n", env, SEC)?;
            match self.port.expect_string(b"IO Mode.\r", env, EXPECT_TIMEOUT) {
                Ok(()) => return Ok(true),
                Err(PortError::Timeout(_)) => {}
                Err(e) => return Err(e),
            }
            self.port.full_flush(env, 100 * MS, 500 * MS)?;
        }
        Ok(false)
    }

    fn declare_inner(&mut self, declaration: &Declaration, env: &mut dyn Env) -> PResult<bool> {
        self.ew_decel_tp_index = 0;
        if !self.try_connect(env)? {
            return Ok(false);
        }
        write_with_checksum(self.port, b"#SPI", env)?;
        env.sleep(50 * MS);

        let pilot = convert_string(13, &declaration.pilot_name);
        let gtype = convert_string(9, &declaration.aircraft_type);
        let gid = convert_string(9, &declaration.aircraft_registration);
        let mut t: Vec<u8> = Vec::new();
        pad(&mut t, &pilot, 12);
        pad(&mut t, &gtype, 8);
        pad(&mut t, &gid, 8);
        pad(&mut t, b"", 12);
        pad(&mut t, b"", 12);
        pad(&mut t, b"", 6);
        t.push(b'\r');
        self.port.full_write(&t, env, SEC)?;
        self.port.expect_string(b"OK\r", env, EXPECT_TIMEOUT)?;

        for i in 0..6 {
            let s = format!("#CTP{:02}", i);
            write_with_checksum(self.port, s.as_bytes(), env)?;
            self.port.expect_string(b"OK\r", env, EXPECT_TIMEOUT)?;
        }

        for j in 0..declaration.size() {
            if !self.add_waypoint(&declaration.turnpoints[j].waypoint, env)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn declare(&mut self, declaration: &Declaration, env: &mut dyn Env) -> PResult<bool> {
        self.port.stop_rx_thread();
        let mut old_baud = self.port.get_baudrate();
        if old_baud == 9600 {
            old_baud = 0;
        } else if old_baud != 0 {
            self.port.set_baudrate(9600);
        }
        let inner = self.declare_inner(declaration, env);
        let result = match inner {
            Ok(success) => match self.port.full_write(b"NMEA\r\n", env, SEC) {
                Ok(()) => Ok(success),
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        };
        if old_baud != 0 {
            self.port.set_baudrate(old_baud);
        }
        result
    }

    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn add_waypoint(&mut self, wp: &Waypoint, env: &mut dyn Env) -> PResult<bool> {
        if self.ew_decel_tp_index > 6 {
            return Ok(false);
        }
        if wp.name.is_empty() {
            return Ok(false);
        }
        let mut id = [b' '; 12];
        let mut dest = [0u8; 7];
        let end = copy_truncate_string(&mut dest, &wp.name);
        id[..end].copy_from_slice(&dest[..end]);
        for k in end..6 {
            id[k] = b' ';
        }

        let mut tmp = wp.location.latitude.degrees_value();
        let mut nos = b'N';
        if tmp < 0.0 {
            nos = b'S';
            tmp = -tmp;
        }
        let deg_lat = to_int(tmp);
        let min_lat = (tmp - deg_lat as f64) * 60.0 * 1000.0;

        let mut tmp = wp.location.longitude.degrees_value();
        let mut eow = b'E';
        if tmp < 0.0 {
            eow = b'W';
            tmp = -tmp;
        }
        let deg_lon = to_int(tmp);
        let min_lon = (tmp - deg_lon as f64) * 60.0 * 1000.0;

        let eow_flag: u32 = if eow == b'W' { 0x08 } else { 0x04 };
        let nos_flag: u32 = if nos == b'N' { 0x01 } else { 0x02 };
        let ew_flags: u32 = ((eow_flag | nos_flag) as u16 as i16) as i32 as u32;

        // Hinweis: char ist auf Android (arm64) unsigned, auf Apple arm64 signed; Rust folgt Android.
        let rec = format!(
            "#STP{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:04X}{:02X}{:04X}",
            self.ew_decel_tp_index as u32,
            id[0], id[1], id[2], id[3], id[4], id[5],
            ew_flags,
            deg_lat as u32,
            (to_int(min_lat) / 10) as u32,
            deg_lon as u32,
            (to_int(min_lon) / 10) as u32
        );
        write_with_checksum(self.port, rec.as_bytes(), env)?;
        self.port.expect_string(b"OK\r", env, EXPECT_TIMEOUT)?;
        self.ew_decel_tp_index += 1;
        Ok(true)
    }

    pub fn link_timeout(&mut self) -> PResult<()> {
        self.port.write(b"NMEA\r\n")?;
        Ok(())
    }
}
