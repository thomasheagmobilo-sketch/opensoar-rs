// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use crate::polar::{PolarInfo, parser::{format_polar, parse_polar}};

pub trait LineReader {
    fn read_line(&mut self) -> Option<String>;
}

pub struct StringLineReader {
    lines: std::vec::IntoIter<String>,
}

impl StringLineReader {
    pub fn new(text: &str) -> Self {
        Self {
            lines: text.lines().map(str::to_owned).collect::<Vec<_>>().into_iter(),
        }
    }
}

impl LineReader for StringLineReader {
    fn read_line(&mut self) -> Option<String> {
        self.lines.next()
    }
}

pub struct StdLineReader<R: BufRead> {
    reader: R,
}

impl<R: BufRead> StdLineReader<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }
}

impl<R: BufRead> LineReader for StdLineReader<R> {
    fn read_line(&mut self) -> Option<String> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                while line.ends_with('\n') || line.ends_with('\r') {
                    line.pop();
                }
                Some(line)
            }
        }
    }
}

pub fn load_from_reader<R: LineReader>(polar: &mut PolarInfo, reader: &mut R) -> bool {
    while let Some(line) = reader.read_line() {
        if parse_polar(polar, &line) {
            return true;
        }
    }
    false
}

pub fn load_from_lines(polar: &mut PolarInfo, lines: &[&str]) -> bool {
    let mut reader = StringLineReader::new(&lines.join("\n"));
    load_from_reader(polar, &mut reader)
}

pub fn save_to_string(polar: &PolarInfo) -> String {
    format!("{}\n", format_polar(polar, false))
}

pub fn load_from_file(polar: &mut PolarInfo, path: &Path) -> std::io::Result<bool> {
    let file = std::fs::File::open(path)?;
    let mut reader = StdLineReader::new(BufReader::new(file));
    Ok(load_from_reader(polar, &mut reader))
}

pub fn save_to_file(polar: &PolarInfo, path: &Path) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    file.write_all(save_to_string(polar).as_bytes())
}
