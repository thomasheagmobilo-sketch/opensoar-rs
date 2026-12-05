// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/StringConverter.cpp, Überladung `Convert(std::string_view)` (der Luftraum-Parser ruft sie mit
//! `const char *` auf; `Convert(char *)` ist dafür nicht aufrufbar). Charset aus io/Charset.hpp.

use profile_core::utf8::{Latin1Result, latin1_to_utf8_view, validate_utf8};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    Auto,
    Utf8,
    Latin1,
}

const UTF8_BYTE_ORDER_MARK: [u8; 3] = [0xEF, 0xBB, 0xBF];

pub struct StringConverter {
    charset: Charset,
}

impl StringConverter {
    pub fn new(charset: Charset) -> Self {
        StringConverter { charset }
    }

    pub fn is_auto(&self) -> bool {
        self.charset == Charset::Auto
    }

    pub fn set_charset(&mut self, charset: Charset) {
        self.charset = charset;
    }

    pub fn charset(&self) -> Charset {
        self.charset
    }

    /// DetectStrip(std::string_view): BOM entfernen (-> UTF-8), ungültiges UTF-8 in AUTO -> Latin-1
    pub fn detect_strip<'a>(&mut self, mut src: &'a [u8]) -> &'a [u8] {
        if (self.charset == Charset::Auto || self.charset == Charset::Utf8) && src.starts_with(&UTF8_BYTE_ORDER_MARK) {
            src = &src[UTF8_BYTE_ORDER_MARK.len()..];
            self.charset = Charset::Utf8;
        }
        if self.charset == Charset::Auto && !validate_utf8(src) {
            self.charset = Charset::Latin1;
        }
        src
    }

    /// Convert(std::string_view); Err = std::runtime_error mit dieser Meldung
    pub fn convert(&mut self, src: &[u8]) -> Result<Vec<u8>, &'static str> {
        let src = self.detect_strip(src);
        if src.is_empty() {
            return Ok(Vec::new());
        }
        match self.charset {
            Charset::Latin1 => {
                let buffer_size = src.len() * 2;
                let mut buffer = vec![0u8; buffer_size];
                match latin1_to_utf8_view(src, &mut buffer) {
                    Latin1Result::Source => Ok(src.to_vec()),
                    Latin1Result::Buffer(n) => Ok(buffer[..n].to_vec()),
                    Latin1Result::TooSmall => Err("Latin-1 to UTF-8 conversion failed"),
                }
            }
            Charset::Utf8 => {
                if !validate_utf8(src) {
                    return Err("Invalid UTF-8");
                }
                Ok(src.to_vec())
            }
            Charset::Auto => Ok(src.to_vec()),
        }
    }
}
