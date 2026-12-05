// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCWriter.hpp / IGC/IGCWriter.cpp.
//! Die Dateiausgabe (`FileOutputStream` + `BufferedOutputStream`) ist durch
//! einen beliebigen `std::io::Write` ersetzt; der Inhalt ist derselbe.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use basis_core::time::{BrokenDateTime, BrokenTime};
use geo_core::GeoPoint;

use crate::cscan::{cstr, strlen};
use crate::g_record::GRecord;
use crate::generator::{
    format_igc_location, format_igc_task_timestamp, format_igc_task_turn_point,
    igc_make_task_landing, igc_make_task_takeoff,
};
use crate::igc_fix::{IgcFix, NmeaInfoIgc, GpsStateIgc};
use crate::igc_string::copy_igc_string;
use crate::logger_epe::{get_epe, get_hffxa_record, get_i_record, get_siu};

/// `OpenSoar_VersionStringOld` (Version.cpp: `TARGET " " VERSION VERSION_SUFFIX`).
/// VERSION = Inhalt von VERSION.txt (7.44); TARGET hängt vom Zielsystem ab.
pub const OPENSOAR_VERSION_STRING_OLD: &[u8] = if cfg!(target_os = "android") {
    b"Android 7.44"
} else if cfg!(target_os = "macos") {
    b"macOS 7.44"
} else if cfg!(target_os = "ios") {
    b"iOS 7.44"
} else if cfg!(target_os = "linux") {
    b"Linux 7.44"
} else {
    b"UNIX 7.44"
};

/// Applies range checks to the specified altitude value.
const fn normalize_igc_altitude(value: i32) -> i32 {
    if value < -9999 {
        return -9999;
    }
    if value >= 99999 {
        return 99999;
    }
    value
}

pub struct IgcWriter<W: Write> {
    out: W,
    grecord: GRecord,
    fix: IgcFix,
    /// `OpenSoar_VersionStringOld` (Standard: Konstante der Zielplattform)
    pub version_string: Vec<u8>,
}

/// `BufferedOutputStream` (io/BufferedOutputStream.cxx) mit der
/// Standard-Puffergröße 32768. Schreibt zuerst in den Puffer; passt ein
/// Block nicht mehr hinein, wird der Puffer vollständig an den
/// darunterliegenden Ausgang geschrieben. Schlägt das fehl, bleibt der
/// Puffer unverändert (wie im Original, `Consume` folgt erst nach dem
/// erfolgreichen `os.Write`).
pub struct BufferedOutputStream<W: Write> {
    os: W,
    buffer: Vec<u8>,
}

const BUFFERED_OUTPUT_STREAM_SIZE: usize = 32768;

impl<W: Write> BufferedOutputStream<W> {
    pub fn new(os: W) -> Self {
        Self { os, buffer: Vec::with_capacity(BUFFERED_OUTPUT_STREAM_SIZE) }
    }

    fn append_to_buffer(&mut self, src: &[u8]) -> bool {
        if BUFFERED_OUTPUT_STREAM_SIZE - self.buffer.len() < src.len() {
            return false;
        }
        self.buffer.extend_from_slice(src);
        true
    }

    fn flush_buffer(&mut self) -> io::Result<()> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        self.os.write_all(&self.buffer)?;
        self.buffer.clear();
        Ok(())
    }
}

impl<W: Write> Write for BufferedOutputStream<W> {
    fn write(&mut self, src: &[u8]) -> io::Result<usize> {
        /* try to append to the current buffer */
        if self.append_to_buffer(src) {
            return Ok(src.len());
        }

        /* not enough room in the buffer - flush it */
        self.flush_buffer()?;

        /* see if there's now enough room */
        if self.append_to_buffer(src) {
            return Ok(src.len());
        }

        /* too large for the buffer: direct write */
        self.os.write_all(src)?;
        Ok(src.len())
    }

    /// `BufferedOutputStream::Flush()`: nur Puffer -> Ausgang.
    fn flush(&mut self) -> io::Result<()> {
        self.flush_buffer()
    }
}

impl IgcWriter<BufferedOutputStream<File>> {
    /// `IGCWriter(Path)`: legt die Datei an (Inhalt wird abgeschnitten).
    pub fn create(path: &Path) -> io::Result<Self> {
        Ok(Self::new(BufferedOutputStream::new(File::create(path)?)))
    }
}

impl<W: Write> IgcWriter<W> {
    pub fn new(out: W) -> Self {
        let mut fix = IgcFix::new();
        fix.clear();
        let mut grecord = GRecord::new();
        grecord.initialize();
        Self { out, grecord, fix, version_string: OPENSOAR_VERSION_STRING_OLD.to_vec() }
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }

    pub fn sign(&mut self) -> io::Result<()> {
        self.grecord.finalize_buffer();
        self.grecord.write_to(&mut self.out)
    }

    /// `CommitLine`
    fn commit_line(&mut self, line: &[u8]) -> io::Result<()> {
        self.out.write_all(line)?;
        self.out.write_all(b"\n")?;
        self.grecord.append_record_to_buffer(line);
        Ok(())
    }

    /// `WriteLine(const char *line)`
    fn write_line(&mut self, line: &[u8]) -> io::Result<()> {
        let line = cstr(line);
        assert!(!line.contains(&b'\r'));
        assert!(!line.contains(&b'\n'));

        let mut buffer = [0u8; 255];
        let n = copy_igc_string(&mut buffer, line);
        self.commit_line(&buffer[..n])
    }

    /// `WriteLine(const char *a, const char *b)`
    fn write_line2(&mut self, a: &[u8], b: &[u8]) -> io::Result<()> {
        let a = cstr(a);
        let mut buffer = [0u8; 255];
        assert!(a.len() < buffer.len());
        buffer[..a.len()].copy_from_slice(a);
        let n = a.len() + copy_igc_string(&mut buffer[a.len()..], cstr(b));
        self.commit_line(&buffer[..n])
    }

    /// `WriteHeader`; `logger_id` besteht aus genau 3 Zeichen.
    #[allow(clippy::too_many_arguments)]
    pub fn write_header(
        &mut self,
        date_time: &BrokenDateTime,
        pilot_name: &[u8],
        copilot_name: &[u8],
        aircraft_model: &[u8],
        aircraft_registration: &[u8],
        competition_id: &[u8],
        logger_id: &[u8],
        driver_name: &[u8],
        simulator: bool,
    ) -> io::Result<()> {
        assert_eq!(strlen(logger_id), 3);

        // Flight recorder ID number MUST go first..
        let mut b = b"AXCS".to_vec();
        b.extend_from_slice(cstr(logger_id));
        self.write_line(&b)?;

        if date_time.date.is_plausible() {
            let s = format!(
                "HFDTE{:02}{:02}{:02}",
                date_time.date.day as u32,
                date_time.date.month as u32,
                date_time.date.year as u32 % 100
            );
            self.write_line(s.as_bytes())?;
        }

        if !simulator {
            self.write_line(get_hffxa_record())?;
        }

        self.write_line2(b"HFPLTPILOTINCHARGE:", pilot_name)?;
        self.write_line2(b"HFCM2CREW2:", copilot_name)?;
        self.write_line2(b"HFGTYGLIDERTYPE:", aircraft_model)?;
        self.write_line2(b"HFGIDGLIDERID:", aircraft_registration)?;
        self.write_line2(b"HFCIDCOMPETITIONID:", competition_id)?;
        let v = self.version_string.clone();
        self.write_line2(b"HFFTYFRTYPE:XCSOAR,XCSOAR ", &v)?;
        self.write_line2(b"HFGPS:", driver_name)?;

        self.write_line(b"HFDTM100DATUM:WGS-1984")?;

        self.write_line(get_i_record())
    }

    /// `StartDeclaration`
    pub fn start_declaration(
        &mut self,
        date_time: &BrokenDateTime,
        number_of_turnpoints: i32,
    ) -> io::Result<()> {
        if date_time.date.is_plausible() && date_time.time.is_plausible() {
            let s = format_igc_task_timestamp(date_time, number_of_turnpoints as u32);
            self.write_line(&s)?;
        }

        self.write_line(igc_make_task_takeoff())
    }

    pub fn end_declaration(&mut self) -> io::Result<()> {
        self.write_line(igc_make_task_landing())
    }

    pub fn add_declaration(&mut self, location: &GeoPoint, id: &[u8]) -> io::Result<()> {
        let c_record = format_igc_task_turn_point(64, location, id);
        self.write_line(&c_record)
    }

    pub fn logger_note(&mut self, text: &[u8]) -> io::Result<()> {
        self.write_line2(b"LPLT", text)
    }

    /// `LogPoint(const IGCFix &, int epe, int satellites)`
    pub fn log_point_fix(&mut self, fix: &IgcFix, epe: i32, satellites: i32) -> io::Result<()> {
        let mut b = format!(
            "B{:02}{:02}{:02}",
            fix.time.hour as i32, fix.time.minute as i32, fix.time.second as i32
        )
        .into_bytes();

        format_igc_location(&mut b, &fix.location);

        b.extend_from_slice(
            format!(
                "{}{:05}{:05}{:03}{:02}",
                if fix.gps_valid { 'A' } else { 'V' },
                normalize_igc_altitude(fix.pressure_altitude),
                normalize_igc_altitude(fix.gps_altitude),
                epe,
                satellites
            )
            .as_bytes(),
        );

        self.write_line(&b)?;
        self.flush()
    }

    /// `LogPoint(const NMEAInfo &)`
    pub fn log_point(&mut self, gps_info: &NmeaInfoIgc) -> io::Result<()> {
        if self.fix.apply(gps_info) {
            let fix = self.fix;
            self.log_point_fix(
                &fix,
                if gps_info.location_available { get_epe(&gps_info.gps) as i32 } else { 0 },
                get_siu(&gps_info.gps),
            )?;
        }
        Ok(())
    }

    /// `LogEvent(const BrokenTime &, const char *event)`
    fn log_event_time(&mut self, time: &BrokenTime, event: &[u8]) -> io::Result<()> {
        let mut e = format!(
            "E{:02}{:02}{:02}",
            time.hour as i32, time.minute as i32, time.second as i32
        )
        .into_bytes();
        e.extend_from_slice(cstr(event));
        assert!(e.len() < 30);
        self.write_line(&e)
    }

    pub fn log_event_fix(
        &mut self,
        fix: &IgcFix,
        epe: i32,
        satellites: i32,
        event: &[u8],
    ) -> io::Result<()> {
        self.log_event_time(&fix.time, event)?;
        // tech_spec_gnss.pdf says we need a B record immediately after an E record
        self.log_point_fix(fix, epe, satellites)
    }

    pub fn log_event(&mut self, gps_info: &NmeaInfoIgc, event: &[u8]) -> io::Result<()> {
        self.log_event_time(&gps_info.date_time_utc.time, event)?;
        self.log_point(gps_info)
    }

    pub fn log_empty_f_record(&mut self, time: &BrokenTime) -> io::Result<()> {
        let s = format!("F{:02}{:02}{:02}", time.hour as u32, time.minute as u32, time.second as u32);
        self.write_line(s.as_bytes())
    }

    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    pub fn log_f_record(&mut self, time: &BrokenTime, satellite_ids: &[i32]) -> io::Result<()> {
        let mut f = format!("F{:02}{:02}{:02}", time.hour as u32, time.minute as u32, time.second as u32)
            .into_bytes();

        for i in 0..GpsStateIgc::MAXSATELLITES {
            // only valid 2-digit values (1..99) are written
            if satellite_ids[i] > 0 && satellite_ids[i] < 100 {
                f.extend_from_slice(format!("{:02}", satellite_ids[i]).as_bytes());
            }
        }

        self.write_line(&f)
    }
}
