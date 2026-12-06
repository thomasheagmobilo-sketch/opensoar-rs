// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Textmetrik der Aufzeichnungs-Canvas (nur Ganzzahl, identisch zu ref/rec/ui/canvas/Font.hpp):
//! Zeichenbreite cw = (h*5+4)/8, fett (h*6+4)/8; Breite = Zahl der Nicht-Fortsetzungsbytes * cw;
//! ascent = h*4/5, capital = h*7/10, line_spacing = h.

#[derive(Clone, Copy, Debug, Default)]
pub struct Font {
    height: u32,
    bold: bool,
    italic: bool,
}

impl Font {
    pub fn new(height: u32, bold: bool, italic: bool) -> Self {
        Self { height, bold, italic }
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn is_bold(&self) -> bool {
        self.bold
    }

    pub fn is_italic(&self) -> bool {
        self.italic
    }

    pub fn ascent_height(&self) -> u32 {
        self.height.wrapping_mul(4) / 5
    }

    pub fn capital_height(&self) -> u32 {
        self.height.wrapping_mul(7) / 10
    }

    pub fn line_spacing(&self) -> u32 {
        self.height
    }

    /// Rückgabe (Breite, Höhe)
    pub fn text_size(&self, text: &str) -> (u32, u32) {
        let cw = if self.bold {
            self.height.wrapping_mul(6).wrapping_add(4) / 8
        } else {
            self.height.wrapping_mul(5).wrapping_add(4) / 8
        };
        let n = text.bytes().filter(|b| b & 0xC0 != 0x80).count() as u32;
        (n.wrapping_mul(cw), self.height)
    }
}
