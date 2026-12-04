// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Height.hpp, RasterTraits.hpp, RasterLocation.hpp.

/// Art eines Höhenwerts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TerrainType {
    Ground,
    Water,
    Unknown,
}

/// `TerrainHeight`: int16, `-32768` ungültig, `<= -30000` Sonderwert/Wasser.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TerrainHeight {
    value: i16,
}

impl TerrainHeight {
    pub const INVALID_VALUE: i16 = i16::MIN;
    pub const WATER_THRESHOLD: i16 = -30000;
    pub const INVALID: TerrainHeight = TerrainHeight { value: Self::INVALID_VALUE };

    pub const fn new(value: i16) -> Self {
        TerrainHeight { value }
    }
    pub const fn is_invalid(self) -> bool {
        self.value == Self::INVALID_VALUE
    }
    pub const fn is_water(self) -> bool {
        self.value <= Self::WATER_THRESHOLD && !self.is_invalid()
    }
    pub const fn is_special(self) -> bool {
        self.value <= Self::WATER_THRESHOLD
    }
    pub const fn get_type(self) -> TerrainType {
        if !self.is_special() {
            TerrainType::Ground
        } else if self.is_water() {
            TerrainType::Water
        } else {
            TerrainType::Unknown
        }
    }
    pub const fn get_value(self) -> i16 {
        self.value
    }
    pub const fn get_value_or_0(self) -> i16 {
        if self.is_special() { 0 } else { self.value }
    }
    pub fn to_double(self, invalid: f64, water: f64) -> f64 {
        if self.is_invalid() {
            invalid
        } else if self.is_water() {
            water
        } else {
            self.value as f64
        }
    }
}

/// RasterTraits: Überblicks- und Subpixel-Bits.
pub const OVERVIEW_BITS: u32 = 4;
pub const OVERVIEW_MASK: u32 = (1 << OVERVIEW_BITS) - 1;
pub const SUBPIXEL_BITS: u32 = 8;
pub const SUBPIXEL_MASK: u32 = (1 << SUBPIXEL_BITS) - 1;

pub const fn to_overview(x: u32) -> u32 {
    x >> OVERVIEW_BITS
}
pub const fn to_overview_ceil(x: u32) -> u32 {
    x.wrapping_add(OVERVIEW_MASK) >> OVERVIEW_BITS
}
/// `(Pixel, Subpixel)`
pub const fn calc_subpixel(fine: u32) -> (u32, u32) {
    (fine >> SUBPIXEL_BITS, fine & SUBPIXEL_MASK)
}

/// `RasterLocation` (unsigned).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RasterLocation {
    pub x: u32,
    pub y: u32,
}

impl RasterLocation {
    pub const fn new(x: u32, y: u32) -> Self {
        RasterLocation { x, y }
    }
    pub const fn shr(self, bits: u32) -> Self {
        RasterLocation { x: self.x >> bits, y: self.y >> bits }
    }
    pub const fn shl(self, bits: u32) -> Self {
        RasterLocation { x: self.x << bits, y: self.y << bits }
    }
    pub const fn rounding_right_shift(self, bits: u32) -> Self {
        let r = 1u32 << (bits - 1);
        RasterLocation {
            x: self.x.wrapping_add(r) >> bits,
            y: self.y.wrapping_add(r) >> bits,
        }
    }
    pub const fn wrapping_sub(self, o: Self) -> Self {
        RasterLocation { x: self.x.wrapping_sub(o.x), y: self.y.wrapping_sub(o.y) }
    }
    pub const fn wrapping_add(self, o: Self) -> Self {
        RasterLocation { x: self.x.wrapping_add(o.x), y: self.y.wrapping_add(o.y) }
    }
    /// `ManhattanDistance` mit `AbsoluteDifference` ohne Vorzeichen.
    pub const fn manhattan_distance(self, o: Self) -> u32 {
        let dx = if self.x > o.x { self.x - o.x } else { o.x - self.x };
        let dy = if self.y > o.y { self.y - o.y } else { o.y - self.y };
        dx.wrapping_add(dy)
    }
}

/// `SignedRasterLocation` (int32).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SignedRasterLocation {
    pub x: i32,
    pub y: i32,
}

impl SignedRasterLocation {
    pub const fn new(x: i32, y: i32) -> Self {
        SignedRasterLocation { x, y }
    }
    pub const fn shr(self, bits: u32) -> Self {
        SignedRasterLocation { x: self.x >> bits, y: self.y >> bits }
    }
    pub const fn shl(self, bits: u32) -> Self {
        SignedRasterLocation { x: self.x << bits, y: self.y << bits }
    }
    pub const fn rounding_right_shift(self, bits: u32) -> Self {
        let r = 1i32 << (bits - 1);
        SignedRasterLocation {
            x: self.x.wrapping_add(r) >> bits,
            y: self.y.wrapping_add(r) >> bits,
        }
    }
    pub const fn to_unsigned(self) -> RasterLocation {
        RasterLocation { x: self.x as u32, y: self.y as u32 }
    }
    pub const fn manhattan_distance(self, o: Self) -> i32 {
        let dx = if self.x < o.x { o.x.wrapping_sub(self.x) } else { self.x.wrapping_sub(o.x) };
        let dy = if self.y < o.y { o.y.wrapping_sub(self.y) } else { self.y.wrapping_sub(o.y) };
        dx.wrapping_add(dy)
    }
}

impl RasterLocation {
    pub const fn to_signed(self) -> SignedRasterLocation {
        SignedRasterLocation { x: self.x as i32, y: self.y as i32 }
    }
}

/// Fehler beim Lesen/Schreiben des Cache (entspricht `std::runtime_error`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CacheError(pub String);

/// Speicherleser mit `ReadFull`-Semantik von `BufferedReader`:
/// zu wenige Bytes ergeben einen Fehler.
pub struct ByteReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ByteReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        ByteReader { data, pos: 0 }
    }
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }
    /// Liest genau `n` Bytes oder meldet "Premature end of file".
    pub fn read_full(&mut self, n: usize) -> Result<&'a [u8], CacheError> {
        if self.remaining() < n {
            self.pos = self.data.len();
            return Err(CacheError("Premature end of file".to_string()));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    pub fn read_u32(&mut self) -> Result<u32, CacheError> {
        let b = self.read_full(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}
