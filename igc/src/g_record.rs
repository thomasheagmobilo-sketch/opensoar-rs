// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von Logger/GRecord.hpp / Logger/GRecord.cpp.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

use crate::igc_string::is_valid_igc_char;
use crate::igc_writer::BufferedOutputStream;
use crate::md5::{Md5, State};

pub const XCSOAR_IGC_CODE: &[u8] = b"XCS";
pub const N_MD5: usize = 4;
pub const DIGEST_LENGTH: usize = N_MD5 * crate::md5::DIGEST_LENGTH;

/// "Security theater" (Kommentar im Original).
#[allow(clippy::mixed_case_hex_literals)] // Literal wie C++
const G_KEY: [State; N_MD5] = [
    State { a: 0x1C80A301, b: 0x9EB30b89, c: 0x39CB2Afe, d: 0x0D0FEA76 },
    State { a: 0x48327203, b: 0x3948ebea, c: 0x9a9b9c9e, d: 0xb3bed89a },
    State { a: 0x67452301, b: 0xefcdab89, c: 0x98badcfe, d: 0x10325476 },
    State { a: 0xc8e899e8, b: 0x9321c28a, c: 0x438eba12, d: 0x8cbe0aee },
];

#[derive(Clone, Debug)]
pub struct GRecord {
    md5: [Md5; N_MD5],
    /// Wenn wahr, wird das Komma bei der MD5-Berechnung ignoriert.
    ignore_comma: bool,
}

/// Schneidet an der ersten NUL ab (C-String-Semantik der Zeilenleser).
fn c_str(s: &[u8]) -> &[u8] {
    match s.iter().position(|&b| b == 0) {
        Some(p) => &s[..p],
        None => s,
    }
}

fn find_from(hay: &[u8], needle: &[u8], pos: usize) -> bool {
    // std::string_view::find(needle, pos) != npos
    if needle.len() + pos > hay.len() {
        return false;
    }
    hay[pos..].windows(needle.len()).any(|w| w == needle)
}

impl GRecord {
    /// Entspricht `Initialize()`.
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            md5: [
                Md5::with_state(G_KEY[0]),
                Md5::with_state(G_KEY[1]),
                Md5::with_state(G_KEY[2]),
                Md5::with_state(G_KEY[3]),
            ],
            ignore_comma: true,
        }
    }

    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    pub fn initialize(&mut self) {
        self.ignore_comma = true;
        for i in 0..N_MD5 {
            self.md5[i].initialise(G_KEY[i]);
        }
    }

    /// `AppendRecordToBuffer`: true, wenn die Zeile aufgenommen wurde.
    pub fn append_record_to_buffer(&mut self, input: &[u8]) -> bool {
        if !Self::include_record_in_gcalc(input) {
            return false;
        }

        if input.starts_with(b"HFFTYFRTYPE:XCSOAR,XCSOAR ") && find_from(input, b" 6.5 ", 25) {
            /* this is XCSoar 6.5: enable the G record workaround */
            self.ignore_comma = false;
        }

        self.append_string_to_buffer(input);
        true
    }

    fn append_igc_string(md5: &mut Md5, s: &[u8], ignore_comma: bool) {
        for &ch in s {
            if ignore_comma && ch == b',' {
                continue;
            }
            if is_valid_igc_char(ch) {
                md5.append(ch);
            }
        }
    }

    fn append_string_to_buffer(&mut self, input: &[u8]) {
        let ic = self.ignore_comma;
        for m in &mut self.md5 {
            Self::append_igc_string(m, input, ic);
        }
    }

    pub fn finalize_buffer(&mut self) {
        for m in &mut self.md5 {
            m.finalize();
        }
    }

    /// `GetDigest`: DIGEST_LENGTH (128) Hex-Zeichen.
    pub fn get_digest(&self) -> String {
        let mut s = String::with_capacity(DIGEST_LENGTH);
        for m in &self.md5 {
            s.push_str(&m.get_digest());
        }
        s
    }

    fn include_record_in_gcalc(input: &[u8]) -> bool {
        if input.is_empty() {
            return false;
        }
        match input[0] {
            b'L' => input[1..].starts_with(XCSOAR_IGC_CODE),
            b'G' => false,
            b'H' => !input[1..].starts_with(b"OP"),
            _ => true,
        }
    }

    /// `LoadFileToBuffer`: liest zeilenweise (Trenner LF, ein CR vor dem LF
    /// wird entfernt, letzte Zeile ohne LF zählt, NUL beendet die Zeile).
    pub fn load_file_to_buffer(&mut self, path: &Path) -> io::Result<()> {
        let mut data = Vec::new();
        File::open(path)?.read_to_end(&mut data)?;
        for line in split_lines(&data) {
            self.append_record_to_buffer(c_str(&line));
        }
        Ok(())
    }

    /// `WriteTo`: 8 Zeilen "G" + 16 Zeichen.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        let digest = self.get_digest();
        const CHARS_PER_LINE: usize = 16;
        for chunk in digest.as_bytes().chunks(CHARS_PER_LINE) {
            writer.write_all(b"G")?;
            writer.write_all(chunk)?;
            writer.write_all(b"\n")?;
        }
        Ok(())
    }

    /// `AppendGRecordToFile` (APPEND_EXISTING: Datei muss existieren).
    pub fn append_grecord_to_file(&self, path: &Path) -> io::Result<()> {
        let file = OpenOptions::new().append(true).open(path)?;
        let mut writer = BufferedOutputStream::new(file);
        self.write_to(&mut writer)?;
        writer.flush()
    }

    /// `ReadGRecordFromFile`: liefert die G-Zeilen (ohne das 'G') aneinandergehängt;
    /// Fehler "G record too large" wenn `max_length` erreicht wird.
    pub fn read_grecord_from_file(path: &Path, max_length: usize) -> io::Result<Vec<u8>> {
        let mut data = Vec::new();
        File::open(path)?.read_to_end(&mut data)?;
        let mut out = Vec::new();
        for line in split_lines(&data) {
            let line = c_str(&line);
            if line.is_empty() || line[0] != b'G' {
                continue;
            }
            for &ch in &line[1..] {
                out.push(ch);
                if out.len() >= max_length {
                    return Err(io::Error::other("G record too large"));
                }
            }
        }
        Ok(out)
    }

    /// `VerifyGRecordInFile`: Fehler "Invalid G record" bei Abweichung.
    pub fn verify_grecord_in_file(&mut self, path: &Path) -> io::Result<()> {
        self.load_file_to_buffer(path)?;
        let old = Self::read_grecord_from_file(path, DIGEST_LENGTH + 1)?;
        self.finalize_buffer();
        let new = self.get_digest();
        if old != new.as_bytes() {
            return Err(io::Error::other("Invalid G record"));
        }
        Ok(())
    }
}

/// `BufferedReader::MAX_SIZE` (io/BufferedReader.hxx): größter Lesepuffer.
const BUFFERED_READER_MAX_SIZE: usize = 512 * 1024;

/// Zeilentrennung wie `BufferedReader::ReadLine`/`ReadBufferedLine`.
/// Passt eine Zeile samt LF nicht mehr in den auf `MAX_SIZE` gewachsenen
/// Puffer (bzw. eine unterminierte letzte Zeile hat `MAX_SIZE` Bytes), liefert
/// `ReadLine()` im Original nullptr: das Lesen endet, alles Weitere geht verloren.
fn split_lines(data: &[u8]) -> Vec<Vec<u8>> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    loop {
        match data[start..].iter().position(|&b| b == b'\n') {
            Some(off) => {
                if off >= BUFFERED_READER_MAX_SIZE {
                    break;
                }
                let nl = start + off;
                let mut end = nl;
                if nl > start && data[nl - 1] == b'\r' {
                    end -= 1;
                }
                lines.push(data[start..end].to_vec());
                start = nl + 1;
            }
            None => {
                let rest = data.len() - start;
                if rest > 0 && rest < BUFFERED_READER_MAX_SIZE {
                    lines.push(data[start..].to_vec());
                }
                break;
            }
        }
    }
    lines
}
