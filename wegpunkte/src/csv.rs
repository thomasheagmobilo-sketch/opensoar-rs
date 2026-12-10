// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/BufferedCsvReader.cpp: `ReadCsvRecord`. Der Lesepuffer wird an Ort und Stelle verändert
//! (DOS-Zeilenende, doppelte Anführungszeichen). Felder werden als Abstände zum Pufferkopf geführt;
//! das entspricht der Zeigerkorrektur des Originals nach Shift/Grow.

use crate::buffered_reader::BufferedReader;

#[derive(Debug, PartialEq, Eq)]
pub struct CsvError(pub &'static str);

/// Ergebnis: Anzahl Felder (`fields_parsed`, kann > n sein) und die ersten `n` Felder (fehlende leer).
pub fn read_csv_record(reader: &mut BufferedReader, n: usize) -> Result<(usize, Vec<Vec<u8>>), CsvError> {
    let mut prior_return = false;
    let mut prior_quote = false;
    let mut field_quoted = false;
    let mut fields_parsed = 0usize;
    let mut input_offset = 0usize;
    let mut input_shift = 0usize;
    let mut field_start: Option<usize> = None;
    let mut field_end: Option<usize> = None;
    let mut views: Vec<(usize, usize)> = vec![(0, 0); n];
    let mut input_char: u8 = 0;

    loop {
        let size = reader.available();
        while input_offset < size {
            let head = reader.head;
            input_char = reader.buf[head + input_offset];
            let c = input_char;
            if (prior_return && c == b'\n') || (prior_quote && c == b'"') {
                input_shift += 1;
            }
            if input_shift != 0 {
                reader.buf[head + input_offset - input_shift] = reader.buf[head + input_offset];
            }
            if field_start.is_none() && c != b' ' {
                field_quoted = c == b'"';
                prior_quote = field_quoted;
                field_start = Some(input_offset - input_shift + field_quoted as usize);
            }
            if field_start.is_some()
                && field_end.is_none()
                && ((!field_quoted && (c == b' ' || c == b',' || c == b'\n'))
                    || (field_quoted && !prior_quote && c == b'"'))
            {
                field_end = Some(input_offset - input_shift);
            } else if field_end.is_some() && c != b' ' && c != b',' && c != b'\r' && c != b'\n' {
                field_end = None;
            }
            prior_return = c == b'\r';
            prior_quote = field_quoted && !prior_quote && c == b'"';
            input_offset += 1;
            if field_end.is_some() && c == b',' {
                if fields_parsed < n {
                    let s = field_start.unwrap();
                    views[fields_parsed] = (s, field_end.unwrap().wrapping_sub(s));
                }
                fields_parsed += 1;
                input_shift = 0;
                field_start = None;
                field_end = None;
            }
            if field_end.is_some() && c == b'\n' {
                break;
            }
        }
        if (field_end.is_some() && input_char == b'\n') || !reader.fill(true) {
            if reader.has_error() {
                return Err(CsvError("I/O error"));
            }
            if field_quoted && field_end.is_none() {
                return Err(CsvError("CSV file ended in middle of quoted field"));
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
    if input_offset != 0 && fields_parsed < n {
        let s = field_start.unwrap();
        views[fields_parsed] = (s, field_end.unwrap().wrapping_sub(s));
        fields_parsed += 1;
    }
    for v in views.iter_mut().skip(fields_parsed.min(n)) {
        *v = (0, 0);
    }
    let head = reader.head;
    let tail = reader.tail;
    let fields: Vec<Vec<u8>> = views
        .iter()
        .map(|&(s, l)| {
            let a = head + s;
            let b = a.saturating_add(l);
            if l == 0 || b > tail { Vec::new() } else { reader.buf[a..b].to_vec() }
        })
        .collect();
    reader.consume(input_offset);
    Ok((fields_parsed, fields))
}
