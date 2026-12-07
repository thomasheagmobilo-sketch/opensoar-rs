// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! ui/canvas/opengl/Color.hpp: Farbe mit vier `f32`-Komponenten (Import v/255.f, Export abschneidend).

#[derive(Clone, Copy, Debug)]
pub struct Color {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Color {
    fn import(value: u8) -> f32 {
        value as f32 / 255.0
    }

    fn export(value: f32) -> u8 {
        (value * 255.0) as u8
    }

    /// `Color(uint8_t r, g, b)`: Alpha 1.0
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r: Self::import(r), g: Self::import(g), b: Self::import(b), a: 1.0 }
    }

    /// `Color(r, g, b, a)`
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r: Self::import(r), g: Self::import(g), b: Self::import(b), a: Self::import(a) }
    }

    pub fn red(&self) -> u8 {
        Self::export(self.r)
    }

    pub fn green(&self) -> u8 {
        Self::export(self.g)
    }

    pub fn blue(&self) -> u8 {
        Self::export(self.b)
    }

    pub fn alpha(&self) -> u8 {
        Self::export(self.a)
    }

    pub fn with_alpha(&self, alpha: u8) -> Self {
        Self { a: Self::import(alpha), ..*self }
    }

    pub fn is_opaque(&self) -> bool {
        self.a >= 0.99
    }

    pub fn is_transparent(&self) -> bool {
        self.a <= 0.0
    }

    pub fn transparent() -> Self {
        Self::rgba(0, 0, 0, 0)
    }

    pub fn white() -> Self {
        Self::rgb(0xff, 0xff, 0xff)
    }

    pub fn black() -> Self {
        Self::rgb(0, 0, 0)
    }

    pub fn gray() -> Self {
        Self::rgb(0x80, 0x80, 0x80)
    }

    /// `Color::operator==`: vergleicht nur Rot, Grün, Blau (nicht Alpha).
    pub fn same_rgb(&self, other: Color) -> bool {
        self.r == other.r && self.g == other.g && self.b == other.b
    }
}

impl Default for Color {
    /// Im Original uninitialisiert; hier schwarz (die aufzeichnende Canvas protokolliert Farben erst beim Setzen).
    fn default() -> Self {
        Self::black()
    }
}

/// `LightColor(Color)`: je Kanal `((c ^ 0xff) >> 1) ^ 0xff`
pub fn light_color(c: Color) -> Color {
    let f = |v: u8| ((v ^ 0xff) >> 1) ^ 0xff;
    Color::rgb(f(c.red()), f(c.green()), f(c.blue()))
}

/// `DarkColor(Color)`: je Kanal `c >> 1`
pub fn dark_color(c: Color) -> Color {
    Color::rgb(c.red() >> 1, c.green() >> 1, c.blue() >> 1)
}
