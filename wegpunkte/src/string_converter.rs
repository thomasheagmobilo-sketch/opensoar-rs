// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/StringConverter (Charset AUTO / UTF8 / ISO_LATIN_1)

use profile_core::utf8::{Latin1Result, latin1_to_utf8_cstr, latin1_to_utf8_view, validate_utf8, validate_utf8_cstr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    Auto,
    Utf8,
    IsoLatin1,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConvertError(pub &'static str);

const BOM: &[u8] = b"\xEF\xBB\xBF";

pub struct StringConverter {
    charset: Charset,
}

impl Default for StringConverter {
    fn default() -> Self {
        Self::new(Charset::Auto)
    }
}

fn cstr(src: &[u8]) -> &[u8] {
    match src.iter().position(|&c| c == 0) {
        Some(i) => &src[..i],
        None => src,
    }
}

impl StringConverter {
    pub fn new(charset: Charset) -> Self {
        Self { charset }
    }

    pub fn is_auto(&self) -> bool {
        self.charset == Charset::Auto
    }

    pub fn set_charset(&mut self, c: Charset) {
        self.charset = c;
    }

    pub fn get_charset(&self) -> Charset {
        self.charset
    }

    /// DetectStrip(char *): `src` ist ein C-String (endet am ersten NUL)
    pub fn detect_strip_cstr<'a>(&mut self, src: &'a [u8]) -> &'a [u8] {
        let mut src = cstr(src);
        if (self.charset == Charset::Auto || self.charset == Charset::Utf8) && src.starts_with(BOM) {
            src = &src[BOM.len()..];
            self.charset = Charset::Utf8;
        }
        if self.charset == Charset::Auto && !validate_utf8_cstr(src) {
            self.charset = Charset::IsoLatin1;
        }
        src
    }

    /// DetectStrip(std::string_view)
    pub fn detect_strip<'a>(&mut self, mut src: &'a [u8]) -> &'a [u8] {
        if (self.charset == Charset::Auto || self.charset == Charset::Utf8) && src.starts_with(BOM) {
            src = &src[BOM.len()..];
            self.charset = Charset::Utf8;
        }
        if self.charset == Charset::Auto && !validate_utf8(src) {
            self.charset = Charset::IsoLatin1;
        }
        src
    }

    /// Convert(char *)
    pub fn convert_cstr(&mut self, narrow: &[u8]) -> Result<Vec<u8>, ConvertError> {
        let narrow = self.detect_strip_cstr(narrow);
        match self.charset {
            Charset::IsoLatin1 => {
                let buffer_size = narrow.len() * 2 + 1;
                let mut buf = vec![0u8; buffer_size];
                match latin1_to_utf8_cstr(narrow, &mut buf) {
                    Latin1Result::Source => Ok(narrow.to_vec()),
                    Latin1Result::Buffer(n) => Ok(buf[..n].to_vec()),
                    Latin1Result::TooSmall => Err(ConvertError("Latin-1 to UTF-8 conversion failed")),
                }
            }
            Charset::Utf8 => {
                if !validate_utf8_cstr(narrow) {
                    return Err(ConvertError("Invalid UTF-8"));
                }
                Ok(narrow.to_vec())
            }
            Charset::Auto => Ok(narrow.to_vec()),
        }
    }

    /// Convert(std::string_view)
    pub fn convert(&mut self, src: &[u8]) -> Result<Vec<u8>, ConvertError> {
        let src = self.detect_strip(src);
        if src.is_empty() {
            return Ok(Vec::new());
        }
        match self.charset {
            Charset::IsoLatin1 => {
                let buffer_size = src.len() * 2;
                let mut buf = vec![0u8; buffer_size];
                match latin1_to_utf8_view(src, &mut buf) {
                    Latin1Result::Source => Ok(src.to_vec()),
                    Latin1Result::Buffer(n) => Ok(buf[..n].to_vec()),
                    Latin1Result::TooSmall => Err(ConvertError("Latin-1 to UTF-8 conversion failed")),
                }
            }
            Charset::Utf8 => {
                if !validate_utf8(src) {
                    return Err(ConvertError("Invalid UTF-8"));
                }
                Ok(src.to_vec())
            }
            Charset::Auto => Ok(src.to_vec()),
        }
    }
}
