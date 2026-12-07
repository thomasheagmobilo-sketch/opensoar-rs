// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von `io/BufferedCsvReader.cpp` (`ReadCsvRecord`) und `io/StringConverter.cpp`
//! (eigene schlanke Fassung für k2d; NICHT aus k2b/k2c übernommen, Vereinheitlichung später).
//!
//! Die Feldsichten des Originals (`std::string_view` in den Lesepuffer) werden als Versatz
//! (Start, Länge) relativ zum Pufferanfang geführt. Der Versatz bleibt gültig, wenn der Puffer
//! beim Nachfüllen verschoben oder vergrößert wird (das Original rechnet die Zeiger genauso um).
//! Am Ende werden die Felder aus dem Puffer in eigene Vektoren kopiert, bevor `Consume` läuft.

use profile_core::line_reader::BufferedReader;
use profile_core::utf8::{latin1_to_utf8_view, validate_utf8, Latin1Result};

/// `ReadCsvRecord(reader, views)`: liefert die Zahl der gelesenen Felder und die Felder
/// (nicht gelesene Felder sind leer). `Err` = `std::runtime_error`.
pub fn read_csv_record<const N: usize>(reader: &mut BufferedReader) -> Result<(usize, [Vec<u8>; N]), String> {
    let mut prior_return = false;
    let mut prior_quote = false;
    let mut field_quoted = false;
    let mut fields_parsed: usize = 0;
    let mut input_offset: usize = 0;
    let mut input_shift: usize = 0;
    let mut field_start: Option<usize> = None;
    let mut field_end: Option<usize> = None;
    let mut views: [(usize, usize); N] = [(0, 0); N];
    let mut input_char: u8 = 0;

    loop {
        {
            let input = reader.data_mut();
            while input_offset < input.len() {
                input_char = input[input_offset];

                // DOS-Zeilenende und verdoppelte Anführungszeichen verkürzen
                if (prior_return && input_char == b'\n') || (prior_quote && input_char == b'"') {
                    input_shift += 1;
                }
                if input_shift != 0 {
                    input[input_offset - input_shift] = input[input_offset];
                }

                // Feldanfang markieren
                if field_start.is_none() && input_char != b' ' {
                    field_quoted = input_char == b'"';
                    prior_quote = field_quoted;
                    field_start = Some(input_offset - input_shift + usize::from(field_quoted));
                }

                // Feldende markieren
                if field_start.is_some()
                    && field_end.is_none()
                    && ((!field_quoted && (input_char == b' ' || input_char == b',' || input_char == b'\n'))
                        || (field_quoted && !prior_quote && input_char == b'"'))
                {
                    field_end = Some(input_offset - input_shift);
                } else if field_end.is_some()
                    && input_char != b' '
                    && input_char != b','
                    && input_char != b'\r'
                    && input_char != b'\n'
                {
                    field_end = None;
                }

                prior_return = input_char == b'\r';
                prior_quote = field_quoted && !prior_quote && input_char == b'"';

                input_offset += 1;

                // Ende des Feldes
                if field_end.is_some() && input_char == b',' {
                    if fields_parsed < N {
                        let fs = field_start.unwrap_or(0);
                        views[fields_parsed] = (fs, field_end.unwrap_or(0).wrapping_sub(fs));
                    }
                    fields_parsed += 1;
                    input_shift = 0;
                    field_start = None;
                    field_end = None;
                }

                // Ende des Datensatzes
                if field_end.is_some() && input_char == b'\n' {
                    break;
                }
            }
        }

        if (field_end.is_some() && input_char == b'\n') || !reader.fill(true) {
            if field_quoted && field_end.is_none() {
                return Err("CSV file ended in middle of quoted field".to_string());
            }
            if field_start.is_none() {
                field_start = Some(input_offset - input_shift);
            }
            if field_end.is_none() {
                field_end = Some(input_offset - input_shift);
            }
            break;
        }
    }

    // Ende des letzten Feldes
    if input_offset != 0 && fields_parsed < N {
        let fs = field_start.unwrap_or(0);
        views[fields_parsed] = (fs, field_end.unwrap_or(0).wrapping_sub(fs));
        fields_parsed += 1;
    }

    let data = reader.data_mut();
    let mut out: [Vec<u8>; N] = std::array::from_fn(|_| Vec::new());
    for (i, v) in views.iter().enumerate().take(fields_parsed.min(N)) {
        let (s, l) = *v;
        // Länge < 0 wäre im Original ein riesiges string_view (UB); hier leer (tritt nie auf:
        // Start und Ende liegen immer im Puffer, `get` ist nur die Absicherung ohne eigenen Zweig)
        out[i] = s.checked_add(l).and_then(|e| data.get(s..e)).map(<[u8]>::to_vec).unwrap_or_default();
    }
    reader.consume(input_offset);
    Ok((fields_parsed, out))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Charset {
    #[default]
    Auto,
    Utf8,
    IsoLatin1,
}

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// `StringConverter` (Zeichensatz-Erkennung, BOM)
#[derive(Default)]
pub struct StringConverter {
    pub charset: Charset,
}

impl StringConverter {
    pub fn new() -> Self {
        Self::default()
    }

    fn detect_strip<'a>(&mut self, mut src: &'a [u8]) -> &'a [u8] {
        if (self.charset == Charset::Auto || self.charset == Charset::Utf8) && src.starts_with(BOM) {
            src = &src[BOM.len()..];
            self.charset = Charset::Utf8;
        }
        if self.charset == Charset::Auto && !validate_utf8(src) {
            self.charset = Charset::IsoLatin1;
        }
        src
    }

    /// `Convert(std::string_view)`; `Err` = `std::runtime_error`
    pub fn convert(&mut self, src: &[u8]) -> Result<Vec<u8>, String> {
        let src = self.detect_strip(src);
        if src.is_empty() {
            return Ok(Vec::new());
        }
        match self.charset {
            Charset::IsoLatin1 => {
                let mut buf = vec![0u8; src.len() * 2];
                match latin1_to_utf8_view(src, &mut buf) {
                    Latin1Result::Source => Ok(src.to_vec()),
                    Latin1Result::Buffer(n) => Ok(buf[..n].to_vec()),
                    Latin1Result::TooSmall => Err("Latin-1 to UTF-8 conversion failed".to_string()),
                }
            }
            Charset::Utf8 => {
                if !validate_utf8(src) {
                    return Err("Invalid UTF-8".to_string());
                }
                Ok(src.to_vec())
            }
            Charset::Auto => Ok(src.to_vec()),
        }
    }
}
