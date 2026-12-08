// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! ui/canvas/Pen.hpp und Brush.hpp (OpenGL-Fassung): Stiftbreite ist `uint8_t` (Abschneiden!).

use crate::color::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenStyle {
    Solid = 0,
    Dash1 = 1,
    Dash2 = 2,
    Dash3 = 3,
}

impl PenStyle {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Solid,
            1 => Self::Dash1,
            2 => Self::Dash2,
            _ => Self::Dash3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pen {
    color: Color,
    width: u8,
    style: u8,
}

impl Pen {
    /// `Pen(Style, unsigned width, Color)`: Breite wird auf 8 Bit abgeschnitten.
    pub fn new(style: PenStyle, width: u32, color: Color) -> Self {
        Self { color, width: width as u8, style: style as u8 }
    }

    /// `Pen(unsigned width, Color)`: durchgezogen
    pub fn solid(width: u32, color: Color) -> Self {
        Self::new(PenStyle::Solid, width, color)
    }

    pub fn is_defined(&self) -> bool {
        self.width > 0
    }

    pub fn width(&self) -> u32 {
        self.width as u32
    }

    pub fn color(&self) -> Color {
        self.color
    }

    pub fn style(&self) -> u32 {
        self.style as u32
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Brush {
    color: Color,
}

impl Default for Brush {
    /// `Color color = Color::Transparent()`
    fn default() -> Self {
        Self { color: Color::transparent() }
    }
}

impl Brush {
    pub fn new(color: Color) -> Self {
        Self { color }
    }

    pub fn is_hollow(&self) -> bool {
        self.color.is_transparent()
    }

    pub fn color(&self) -> Color {
        self.color
    }
}
