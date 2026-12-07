// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! ui/dim/Point.hpp, Size.hpp, Rect.hpp, BulkPoint.hpp (OpenGL-Fassung = Android).
//!
//! Alle int/unsigned-Rechnungen laufen wie im C++-Original modulo 2^32 (`wrapping_*`);
//! Umwandlungen int <-> unsigned sind Bitumdeutungen.

use math_core::fast_rotation::IntPoint2D;
use math_core::point2d::UnsignedPoint2D;

/// `struct PixelPoint : IntPoint2D`
pub type PixelPoint = IntPoint2D;

pub trait PixelPointExt {
    /// `PixelPoint::At(dx, dy)`
    fn at(self, delta_x: i32, delta_y: i32) -> PixelPoint;
}

impl PixelPointExt for PixelPoint {
    fn at(self, delta_x: i32, delta_y: i32) -> PixelPoint {
        PixelPoint::new(self.x.wrapping_add(delta_x), self.y.wrapping_add(delta_y))
    }
}

/// `struct PixelSize { unsigned width, height; }`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PixelSize {
    pub width: u32,
    pub height: u32,
}

impl PixelSize {
    /// `PixelSize(unsigned _width, unsigned _height)`
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// `explicit PixelSize(unsigned _size)`
    pub const fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }

    /// `PixelSize(int, int)`
    pub const fn from_i32(width: i32, height: i32) -> Self {
        Self { width: width as u32, height: height as u32 }
    }

    /// `PixelSize(long, long)` (64 Bit auf Android arm64)
    pub const fn from_i64(width: i64, height: i64) -> Self {
        Self { width: width as u32, height: height as u32 }
    }

    /// `explicit PixelSize(UnsignedPoint2D)`
    pub const fn from_unsigned_point(src: UnsignedPoint2D) -> Self {
        Self { width: src.x, height: src.y }
    }

    /// `explicit operator UnsignedPoint2D()`
    pub const fn to_unsigned_point(self) -> UnsignedPoint2D {
        UnsignedPoint2D { x: self.width, y: self.height }
    }

    /// `operator+(PixelSize)`
    pub const fn add(self, other: PixelSize) -> PixelSize {
        PixelSize {
            width: self.width.wrapping_add(other.width),
            height: self.height.wrapping_add(other.height),
        }
    }

    /// `operator*(unsigned)`
    pub const fn mul_u32(self, v: u32) -> PixelSize {
        PixelSize { width: self.width.wrapping_mul(v), height: self.height.wrapping_mul(v) }
    }

    /// `operator/(unsigned)`
    pub const fn div_u32(self, v: u32) -> PixelSize {
        PixelSize { width: self.width / v, height: self.height / v }
    }

    /// `operator*(float)`: `unsigned(width * v)` mit float-Rechnung.
    pub fn mul_f32(self, v: f32) -> PixelSize {
        PixelSize { width: (self.width as f32 * v) as u32, height: (self.height as f32 * v) as u32 }
    }

    /// `operator/(float)`
    pub fn div_f32(self, v: f32) -> PixelSize {
        PixelSize { width: (self.width as f32 / v) as u32, height: (self.height as f32 / v) as u32 }
    }
}

/// `operator+(PixelPoint, PixelSize)`
pub const fn point_add_size(p: PixelPoint, size: PixelSize) -> PixelPoint {
    PixelPoint { x: p.x.wrapping_add(size.width as i32), y: p.y.wrapping_add(size.height as i32) }
}

/// `operator-(PixelPoint, PixelSize)`: `p.At(-int(width), -int(height))`
pub const fn point_sub_size(p: PixelPoint, size: PixelSize) -> PixelPoint {
    PixelPoint {
        x: p.x.wrapping_add((size.width as i32).wrapping_neg()),
        y: p.y.wrapping_add((size.height as i32).wrapping_neg()),
    }
}

/// Kante eines Rechtecks oder ein Zahlenwert: die C++-Überladungen `RemainingLeftOf(int)` /
/// `RemainingLeftOf(const PixelRect &)` usw. (und `const auto &` in den *Safe-Varianten).
pub trait EdgeOrInt {
    fn edge_left(&self) -> i32;
    fn edge_right(&self) -> i32;
    fn edge_top(&self) -> i32;
    fn edge_bottom(&self) -> i32;
}

impl EdgeOrInt for i32 {
    fn edge_left(&self) -> i32 { *self }
    fn edge_right(&self) -> i32 { *self }
    fn edge_top(&self) -> i32 { *self }
    fn edge_bottom(&self) -> i32 { *self }
}

impl EdgeOrInt for PixelRect {
    fn edge_left(&self) -> i32 { self.left }
    fn edge_right(&self) -> i32 { self.right }
    fn edge_top(&self) -> i32 { self.top }
    fn edge_bottom(&self) -> i32 { self.bottom }
}

/// `struct PixelRect { int left, top, right, bottom; }`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PixelRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl PixelRect {
    /// `PixelRect(int, int, int, int)`
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }

    /// `PixelRect(PixelPoint top_left, PixelPoint bottom_right)`
    pub const fn from_corners(top_left: PixelPoint, bottom_right: PixelPoint) -> Self {
        Self { left: top_left.x, top: top_left.y, right: bottom_right.x, bottom: bottom_right.y }
    }

    /// `PixelRect(PixelPoint origin, PixelSize size)`
    pub const fn from_origin_size(origin: PixelPoint, size: PixelSize) -> Self {
        Self {
            left: origin.x,
            top: origin.y,
            right: origin.x.wrapping_add(size.width as i32),
            bottom: origin.y.wrapping_add(size.height as i32),
        }
    }

    /// `explicit PixelRect(PixelSize size)`
    pub const fn from_size(size: PixelSize) -> Self {
        Self { left: 0, top: 0, right: size.width as i32, bottom: size.height as i32 }
    }

    /// `explicit PixelRect(PixelPoint origin)`: leeres Rechteck
    pub const fn from_point(origin: PixelPoint) -> Self {
        Self { left: origin.x, top: origin.y, right: origin.x, bottom: origin.y }
    }

    /// `PixelRect::Centered(center, size)`
    pub fn centered(center: PixelPoint, size: PixelSize) -> Self {
        let top_left = point_sub_size(center, size.div_u32(2));
        Self::from_origin_size(top_left, size)
    }

    pub const fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    pub fn set_empty(&mut self) {
        self.left = 0;
        self.top = 0;
        self.right = 0;
        self.bottom = 0;
    }

    pub fn offset(&mut self, dx: i32, dy: i32) {
        self.left = self.left.wrapping_add(dx);
        self.top = self.top.wrapping_add(dy);
        self.right = self.right.wrapping_add(dx);
        self.bottom = self.bottom.wrapping_add(dy);
    }

    pub fn grow_xy(&mut self, dx: i32, dy: i32) {
        self.left = self.left.wrapping_sub(dx);
        self.top = self.top.wrapping_sub(dy);
        self.right = self.right.wrapping_add(dx);
        self.bottom = self.bottom.wrapping_add(dy);
    }

    pub fn grow(&mut self, d: i32) {
        self.grow_xy(d, d);
    }

    pub const fn get_origin(&self) -> PixelPoint {
        PixelPoint { x: self.left, y: self.top }
    }

    pub const fn get_size(&self) -> PixelSize {
        PixelSize {
            width: self.right.wrapping_sub(self.left) as u32,
            height: self.bottom.wrapping_sub(self.top) as u32,
        }
    }

    pub const fn get_center(&self) -> PixelPoint {
        PixelPoint {
            x: self.left.wrapping_add(self.right) / 2,
            y: self.top.wrapping_add(self.bottom) / 2,
        }
    }

    pub const fn get_top_left(&self) -> PixelPoint {
        PixelPoint { x: self.left, y: self.top }
    }

    pub const fn get_top_middle(&self) -> PixelPoint {
        PixelPoint { x: self.left.wrapping_add(self.right) / 2, y: self.top }
    }

    pub const fn get_top_right(&self) -> PixelPoint {
        PixelPoint { x: self.right, y: self.top }
    }

    pub const fn get_middle_left(&self) -> PixelPoint {
        PixelPoint { x: self.left, y: self.top.wrapping_add(self.bottom) / 2 }
    }

    pub const fn get_middle_right(&self) -> PixelPoint {
        PixelPoint { x: self.right, y: self.top.wrapping_add(self.bottom) / 2 }
    }

    pub const fn get_bottom_left(&self) -> PixelPoint {
        PixelPoint { x: self.left, y: self.bottom }
    }

    pub const fn get_bottom_middle(&self) -> PixelPoint {
        PixelPoint { x: self.left.wrapping_add(self.right) / 2, y: self.bottom }
    }

    pub const fn get_bottom_right(&self) -> PixelPoint {
        PixelPoint { x: self.right, y: self.bottom }
    }

    pub const fn get_width(&self) -> u32 {
        self.right.wrapping_sub(self.left) as u32
    }

    pub const fn get_height(&self) -> u32 {
        self.bottom.wrapping_sub(self.top) as u32
    }

    /// `Contains(PixelPoint)`: rechts/unten ausgeschlossen
    pub const fn contains_point(&self, pt: PixelPoint) -> bool {
        pt.x >= self.left && pt.x < self.right && pt.y >= self.top && pt.y < self.bottom
    }

    /// `Contains(PixelRect)`
    pub const fn contains_rect(&self, other: PixelRect) -> bool {
        self.left <= other.left && self.top <= other.top
            && self.right >= other.right && self.bottom >= other.bottom
    }

    pub const fn overlaps_with(&self, other: PixelRect) -> bool {
        self.left < other.right && other.left <= self.right
            && self.top <= other.bottom && other.top <= self.bottom
    }

    /// `WithMargin(PixelSize)`
    pub const fn with_margin_size(&self, margin: PixelSize) -> PixelRect {
        PixelRect {
            left: self.left.wrapping_sub(margin.width as i32),
            top: self.top.wrapping_sub(margin.height as i32),
            right: self.right.wrapping_add(margin.width as i32),
            bottom: self.bottom.wrapping_add(margin.height as i32),
        }
    }

    /// `WithMargin(int)`: `WithMargin({margin, margin})`
    pub const fn with_margin(&self, margin: i32) -> PixelRect {
        self.with_margin_size(PixelSize::from_i32(margin, margin))
    }

    /// `WithPadding(PixelSize)`
    pub const fn with_padding_size(&self, padding: PixelSize) -> PixelRect {
        PixelRect {
            left: self.left.wrapping_add(padding.width as i32),
            top: self.top.wrapping_add(padding.height as i32),
            right: self.right.wrapping_sub(padding.width as i32),
            bottom: self.bottom.wrapping_sub(padding.height as i32),
        }
    }

    /// `WithPadding(int)`
    pub const fn with_padding(&self, padding: i32) -> PixelRect {
        self.with_padding_size(PixelSize::from_i32(padding, padding))
    }

    pub const fn centered_top_left(&self, size: PixelSize) -> PixelPoint {
        PixelPoint {
            x: self.left.wrapping_add(self.right).wrapping_sub(size.width as i32) / 2,
            y: self.top.wrapping_add(self.bottom).wrapping_sub(size.height as i32) / 2,
        }
    }

    pub const fn vertical_split_at(&self, x: i32) -> (PixelRect, PixelRect) {
        let mut a = *self;
        let mut b = *self;
        a.right = x;
        b.left = x;
        (a, b)
    }

    pub const fn vertical_split(&self) -> (PixelRect, PixelRect) {
        self.vertical_split_at(self.left.wrapping_add(self.right) / 2)
    }

    pub const fn horizontal_split_at(&self, y: i32) -> (PixelRect, PixelRect) {
        let mut a = *self;
        let mut b = *self;
        a.bottom = y;
        b.top = y;
        (a, b)
    }

    pub const fn horizontal_split(&self) -> (PixelRect, PixelRect) {
        self.horizontal_split_at(self.top.wrapping_add(self.bottom) / 2)
    }

    pub const fn left_aligned(&self, width: u32) -> PixelRect {
        let mut r = *self;
        r.right = r.left.wrapping_add(width as i32);
        r
    }

    pub const fn right_aligned(&self, width: u32) -> PixelRect {
        let mut r = *self;
        r.left = r.right.wrapping_sub(width as i32);
        r
    }

    pub const fn top_aligned(&self, height: u32) -> PixelRect {
        let mut r = *self;
        r.bottom = r.top.wrapping_add(height as i32);
        r
    }

    pub const fn bottom_aligned(&self, height: u32) -> PixelRect {
        let mut r = *self;
        r.top = r.bottom.wrapping_sub(height as i32);
        r
    }

    /// `RemainingLeftOf(int new_right)`
    pub const fn remaining_left_of(&self, new_right: i32) -> PixelRect {
        let mut r = *self;
        r.right = new_right;
        r
    }

    /// `RemainingLeftOf(const PixelRect &other)`: `RemainingLeftOf(other.left)`
    pub const fn remaining_left_of_rect(&self, other: &PixelRect) -> PixelRect {
        self.remaining_left_of(other.left)
    }

    pub fn remaining_left_of_safe(&self, other: impl EdgeOrInt, min_width: u32) -> PixelRect {
        let mut r = self.remaining_left_of(other.edge_left());
        if r.left > r.right.wrapping_sub(min_width as i32) {
            r.left = r.right.wrapping_sub(min_width as i32);
        }
        r
    }

    pub const fn remaining_right_of(&self, new_left: i32) -> PixelRect {
        let mut r = *self;
        r.left = new_left;
        r
    }

    pub const fn remaining_right_of_rect(&self, other: &PixelRect) -> PixelRect {
        self.remaining_right_of(other.right)
    }

    pub fn remaining_right_of_safe(&self, other: impl EdgeOrInt, min_width: u32) -> PixelRect {
        let mut r = self.remaining_right_of(other.edge_right());
        if r.right < r.left.wrapping_add(min_width as i32) {
            r.right = r.left.wrapping_add(min_width as i32);
        }
        r
    }

    /// `Below(unsigned height)`
    pub const fn below(&self, height: u32) -> PixelRect {
        let mut r = *self;
        r.top = r.bottom;
        r.bottom = r.bottom.wrapping_add(height as i32);
        r
    }

    pub const fn remaining_above(&self, new_bottom: i32) -> PixelRect {
        let mut r = *self;
        r.bottom = new_bottom;
        r
    }

    pub const fn remaining_above_rect(&self, other: &PixelRect) -> PixelRect {
        self.remaining_above(other.top)
    }

    pub fn remaining_above_safe(&self, other: impl EdgeOrInt, min_height: u32) -> PixelRect {
        let mut r = self.remaining_above(other.edge_top());
        if r.top > r.bottom.wrapping_sub(min_height as i32) {
            r.top = r.bottom.wrapping_sub(min_height as i32);
        }
        r
    }

    pub const fn remaining_below(&self, new_top: i32) -> PixelRect {
        let mut r = *self;
        r.top = new_top;
        r
    }

    pub const fn remaining_below_rect(&self, other: &PixelRect) -> PixelRect {
        self.remaining_below(other.bottom)
    }

    pub fn remaining_below_safe(&self, other: impl EdgeOrInt, min_height: u32) -> PixelRect {
        let mut r = self.remaining_below(other.edge_bottom());
        if r.bottom < r.top.wrapping_add(min_height as i32) {
            r.bottom = r.top.wrapping_add(min_height as i32);
        }
        r
    }

    /// `CutLeftSafe`: schneidet links ab und gibt das Abgeschnittene zurück.
    pub fn cut_left_safe(&mut self, width: u32, remaining_min_width: u32) -> PixelRect {
        let r = self.left_aligned(width);
        *self = self.remaining_right_of_safe(r, remaining_min_width);
        r
    }

    pub fn cut_right_safe(&mut self, width: u32, remaining_min_width: u32) -> PixelRect {
        let r = self.right_aligned(width);
        *self = self.remaining_left_of_safe(r, remaining_min_width);
        r
    }

    pub fn cut_top_safe(&mut self, height: u32, remaining_min_height: u32) -> PixelRect {
        let r = self.top_aligned(height);
        *self = self.remaining_below_safe(r, remaining_min_height);
        r
    }

    pub fn cut_bottom_safe(&mut self, height: u32, remaining_min_height: u32) -> PixelRect {
        let r = self.bottom_aligned(height);
        *self = self.remaining_above_safe(r, remaining_min_height);
        r
    }
}

/// `BulkPixelPoint` der OpenGL-Fassung (`ui/dim/opengl/BulkPoint.hpp`, Android): `Point2D<GLvalue, int>`
/// mit `GLvalue = GLshort` (16 Bit). Umwandlung aus `PixelPoint` schneidet auf 16 Bit ab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BulkPixelPoint {
    pub x: i16,
    pub y: i16,
}

impl BulkPixelPoint {
    /// `BulkPixelPoint(int _x, int _y)`
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x: x as i16, y: y as i16 }
    }

    /// `BulkPixelPoint(PixelPoint src)`
    pub const fn from_pixel_point(src: PixelPoint) -> Self {
        Self::new(src.x, src.y)
    }

    /// `operator PixelPoint()`
    pub const fn to_pixel_point(self) -> PixelPoint {
        PixelPoint { x: self.x as i32, y: self.y as i32 }
    }
}
