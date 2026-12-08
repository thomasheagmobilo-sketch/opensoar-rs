// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! `trait Canvas` (ui/canvas/opengl/Canvas.hpp, nur die Blattaufrufe der Karte) und `RecordingCanvas`.
//! Die Zusammensetzungen, die im Original inline im Kopf stehen (DrawRectangle, DrawFilledRectangle(r,brush),
//! Clear*, DrawClippedText(rc), TextAutoClipped), sind Standardmethoden und rufen nur Blattaufrufe auf.

use math_core::Angle;
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelRect, PixelSize};

use crate::color::Color;
use crate::font_metric::Font;
use crate::log::{Log, emit, hex_bytes, hex_d};
use crate::pen_brush::{Brush, Pen};

pub trait Canvas {
    fn size(&self) -> PixelSize;
    fn pen(&self) -> Pen;
    fn brush(&self) -> Brush;
    fn font_height(&self) -> u32;
    fn calc_text_size(&self, text: &str) -> PixelSize;

    // Zustand
    fn select_pen(&mut self, pen: Pen);
    fn select_brush(&mut self, brush: Brush);
    fn select_font(&mut self, font: &Font);
    fn set_text_color(&mut self, c: Color);
    fn text_color(&self) -> Color;
    fn set_background_color(&mut self, c: Color);
    fn background_color(&self) -> Color;
    fn set_background_opaque(&mut self);
    fn set_background_transparent(&mut self);

    // Blattaufrufe
    fn invert_rectangle(&mut self, r: PixelRect);
    fn draw_filled_rectangle_color(&mut self, r: PixelRect, color: Color);
    fn draw_outline_rectangle_gl(&mut self, r: PixelRect);
    fn draw_outline_rectangle(&mut self, r: PixelRect);
    fn draw_outline_rectangle_color(&mut self, r: PixelRect, color: Color);
    fn fade_to_white_rect(&mut self, rc: PixelRect, alpha: u8);
    fn fade_to_white(&mut self, alpha: u8);
    fn draw_round_rectangle(&mut self, r: PixelRect, ellipse_size: PixelSize);
    fn draw_polyline(&mut self, points: &[BulkPixelPoint]);
    fn draw_line_segments(&mut self, points: &[BulkPixelPoint]);
    fn draw_polygon(&mut self, points: &[BulkPixelPoint]);
    fn draw_triangle_fan(&mut self, points: &[BulkPixelPoint]);
    fn draw_hline(&mut self, x1: i32, x2: i32, y: i32, color: Color);
    fn draw_line(&mut self, a: PixelPoint, b: PixelPoint);
    fn draw_exact_line(&mut self, a: PixelPoint, b: PixelPoint);
    fn draw_line_piece(&mut self, a: PixelPoint, b: PixelPoint);
    fn draw_two_lines(&mut self, a: PixelPoint, b: PixelPoint, c: PixelPoint);
    fn draw_two_lines_exact(&mut self, a: PixelPoint, b: PixelPoint, c: PixelPoint);
    fn draw_circle(&mut self, center: PixelPoint, radius: u32);
    fn draw_segment(&mut self, center: PixelPoint, radius: u32, start: Angle, end: Angle, horizon: bool);
    fn draw_annulus(&mut self, center: PixelPoint, small_radius: u32, big_radius: u32, start: Angle, end: Angle);
    fn draw_keyhole(&mut self, center: PixelPoint, small_radius: u32, big_radius: u32, start: Angle, end: Angle);
    fn draw_arc(&mut self, center: PixelPoint, radius: u32, start: Angle, end: Angle);
    fn draw_focus_rectangle(&mut self, rc: PixelRect);
    fn draw_text(&mut self, p: PixelPoint, text: &str);
    fn draw_transparent_text(&mut self, p: PixelPoint, text: &str);
    fn draw_opaque_text(&mut self, p: PixelPoint, rc: &PixelRect, text: &str);
    fn draw_clipped_text_size(&mut self, p: PixelPoint, size: PixelSize, text: &str);
    fn draw_formatted_text(&mut self, r: PixelRect, text: &str, format: u32) -> u32;

    // Zusammensetzungen
    fn is_pen_over_brush(&self) -> bool {
        let pen = self.pen();
        let brush = self.brush();
        pen.is_defined() && (brush.is_hollow() || !brush.color().same_rgb(pen.color()))
    }

    fn select_null_pen(&mut self) {
        self.select_pen(Pen::solid(0, Color::black()));
    }

    fn select_white_pen(&mut self) {
        self.select_pen(Pen::solid(1, Color::white()));
    }

    fn select_white_pen_width(&mut self, width: u32) {
        self.select_pen(Pen::solid(width, Color::white()));
    }

    fn select_black_pen(&mut self) {
        self.select_pen(Pen::solid(1, Color::black()));
    }

    fn select_black_pen_width(&mut self, width: u32) {
        self.select_pen(Pen::solid(width, Color::black()));
    }

    fn select_hollow_brush(&mut self) {
        self.select_brush(Brush::default());
    }

    fn select_white_brush(&mut self) {
        self.select_brush(Brush::new(Color::white()));
    }

    fn select_black_brush(&mut self) {
        self.select_brush(Brush::new(Color::black()));
    }

    fn draw_rectangle(&mut self, r: PixelRect) {
        let brush = self.brush();
        self.draw_filled_rectangle_brush(r, &brush);
        if self.is_pen_over_brush() {
            self.draw_outline_rectangle(r);
        }
    }

    fn draw_filled_rectangle_brush(&mut self, r: PixelRect, brush: &Brush) {
        if !brush.is_hollow() {
            self.draw_filled_rectangle_color(r, brush.color());
        }
    }

    fn clear(&mut self) {
        let size = self.size();
        self.draw_rectangle(PixelRect::from_size(size));
    }

    fn clear_color(&mut self, color: Color) {
        let size = self.size();
        self.draw_filled_rectangle_color(PixelRect::from_size(size), color);
    }

    fn clear_brush(&mut self, brush: &Brush) {
        let size = self.size();
        self.draw_filled_rectangle_brush(PixelRect::from_size(size), brush);
    }

    fn clear_white(&mut self) {
        self.clear_color(Color::white());
    }

    fn calc_text_width(&self, text: &str) -> u32 {
        self.calc_text_size(text).width
    }

    fn draw_clipped_text_rect(&mut self, p: PixelPoint, rc: &PixelRect, text: &str) {
        if p.x < rc.right {
            self.draw_clipped_text_width(p, rc.right.wrapping_sub(p.x) as u32, text);
        }
    }

    fn draw_clipped_text_width(&mut self, p: PixelPoint, width: u32, text: &str) {
        self.draw_clipped_text_size(p, PixelSize::new(width, 16384), text);
    }

    fn text_auto_clipped(&mut self, p: PixelPoint, t: &str) {
        let size = self.size();
        if p.x < size.width as i32 && p.y < size.height as i32 {
            self.draw_clipped_text_size(
                p,
                PixelSize::new(size.width.wrapping_sub(p.x as u32), size.height.wrapping_sub(p.y as u32)),
                t,
            );
        }
    }
}

fn col(c: Color) -> String {
    format!("{:02X}{:02X}{:02X}{:02X}", c.red(), c.green(), c.blue(), c.alpha())
}

fn rc(r: &PixelRect) -> String {
    format!("{} {} {} {}", r.left, r.top, r.right, r.bottom)
}

fn pt(p: PixelPoint) -> String {
    format!("{} {}", p.x, p.y)
}

fn pts(p: &[BulkPixelPoint]) -> String {
    let mut s = format!("{}", p.len());
    for q in p {
        s.push_str(&format!(" {},{}", q.x, q.y));
    }
    s
}

pub struct RecordingCanvas {
    log: Log,
    size: PixelSize,
    pen: Pen,
    brush: Brush,
    font: Option<Font>,
    text_color: Color,
    background_color: Color,
}

impl RecordingCanvas {
    pub fn new(log: Log) -> Self {
        Self {
            log,
            size: PixelSize::new(0, 0),
            pen: Pen::default(),
            brush: Brush::default(),
            font: None,
            text_color: Color::black(),
            background_color: Color::black(),
        }
    }

    /// `Canvas(PixelSize)`
    pub fn with_size(log: Log, size: PixelSize) -> Self {
        let mut c = Self::new(log);
        c.size = size;
        c
    }

    fn e(&self, s: String) {
        emit(&self.log, &s);
    }

    fn log_pen(&self) {
        self.e(format!("PEN {} {} {}", self.pen.width(), col(self.pen.color()), self.pen.style()));
    }

    fn log_brush(&self) {
        self.e(format!("BRUSH {}", col(self.brush.color())));
    }
}

impl Canvas for RecordingCanvas {
    fn size(&self) -> PixelSize {
        self.size
    }

    fn pen(&self) -> Pen {
        self.pen
    }

    fn brush(&self) -> Brush {
        self.brush
    }

    fn font_height(&self) -> u32 {
        self.font.map_or(0, |f| f.height())
    }

    fn calc_text_size(&self, text: &str) -> PixelSize {
        match self.font {
            Some(f) => {
                let (w, h) = f.text_size(text);
                PixelSize::new(w, h)
            }
            None => PixelSize::new(0, 0),
        }
    }

    fn select_pen(&mut self, pen: Pen) {
        self.pen = pen;
        self.log_pen();
    }

    fn select_brush(&mut self, brush: Brush) {
        self.brush = brush;
        self.log_brush();
    }

    fn select_font(&mut self, font: &Font) {
        self.font = Some(*font);
        self.e(format!(
            "FONT {} {} {}",
            font.height(),
            if font.is_bold() { 1 } else { 0 },
            if font.is_italic() { 1 } else { 0 }
        ));
    }

    fn set_text_color(&mut self, c: Color) {
        self.text_color = c;
        self.e(format!("TCOL {}", col(c)));
    }

    fn text_color(&self) -> Color {
        self.text_color
    }

    fn set_background_color(&mut self, c: Color) {
        self.background_color = c;
        self.e(format!("BKCOL {}", col(c)));
    }

    fn background_color(&self) -> Color {
        self.background_color
    }

    fn set_background_opaque(&mut self) {
        self.e("BKO".to_string());
    }

    fn set_background_transparent(&mut self) {
        self.e("BKT".to_string());
    }

    fn invert_rectangle(&mut self, r: PixelRect) {
        self.e(format!("INVRECT {}", rc(&r)));
    }

    fn draw_filled_rectangle_color(&mut self, r: PixelRect, color: Color) {
        self.e(format!("FRECT {} {}", rc(&r), col(color)));
    }

    fn draw_outline_rectangle_gl(&mut self, r: PixelRect) {
        self.e(format!("ORECTGL {}", rc(&r)));
    }

    fn draw_outline_rectangle(&mut self, r: PixelRect) {
        self.e(format!("ORECT {}", rc(&r)));
    }

    fn draw_outline_rectangle_color(&mut self, r: PixelRect, color: Color) {
        self.e(format!("ORECTC {} {}", rc(&r), col(color)));
    }

    fn fade_to_white_rect(&mut self, r: PixelRect, alpha: u8) {
        self.e(format!("FADE {} {}", rc(&r), alpha));
    }

    fn fade_to_white(&mut self, alpha: u8) {
        self.e(format!("FADEALL {}", alpha));
    }

    fn draw_round_rectangle(&mut self, r: PixelRect, e: PixelSize) {
        self.e(format!("RRECT {} {} {}", rc(&r), e.width, e.height));
    }

    fn draw_polyline(&mut self, p: &[BulkPixelPoint]) {
        self.e(format!("POLYLINE {}", pts(p)));
    }

    fn draw_line_segments(&mut self, p: &[BulkPixelPoint]) {
        self.e(format!("SEGS {}", pts(p)));
    }

    fn draw_polygon(&mut self, p: &[BulkPixelPoint]) {
        self.e(format!("POLY {}", pts(p)));
    }

    fn draw_triangle_fan(&mut self, p: &[BulkPixelPoint]) {
        self.e(format!("FAN {}", pts(p)));
    }

    fn draw_hline(&mut self, x1: i32, x2: i32, y: i32, color: Color) {
        self.e(format!("HLINE {} {} {} {}", x1, x2, y, col(color)));
    }

    fn draw_line(&mut self, a: PixelPoint, b: PixelPoint) {
        self.e(format!("LINE {} {}", pt(a), pt(b)));
    }

    fn draw_exact_line(&mut self, a: PixelPoint, b: PixelPoint) {
        self.e(format!("XLINE {} {}", pt(a), pt(b)));
    }

    fn draw_line_piece(&mut self, a: PixelPoint, b: PixelPoint) {
        self.e(format!("PIECE {} {}", pt(a), pt(b)));
    }

    fn draw_two_lines(&mut self, a: PixelPoint, b: PixelPoint, c: PixelPoint) {
        self.e(format!("TWO {} {} {}", pt(a), pt(b), pt(c)));
    }

    fn draw_two_lines_exact(&mut self, a: PixelPoint, b: PixelPoint, c: PixelPoint) {
        self.e(format!("TWOX {} {} {}", pt(a), pt(b), pt(c)));
    }

    fn draw_circle(&mut self, center: PixelPoint, radius: u32) {
        self.e(format!("CIRCLE {} {}", pt(center), radius));
    }

    fn draw_segment(&mut self, c: PixelPoint, radius: u32, s: Angle, e: Angle, horizon: bool) {
        self.e(format!(
            "SEG {} {} {} {} {}",
            pt(c),
            radius,
            hex_d(s.native_value()),
            hex_d(e.native_value()),
            if horizon { 1 } else { 0 }
        ));
    }

    fn draw_annulus(&mut self, c: PixelPoint, sr: u32, br: u32, s: Angle, e: Angle) {
        self.e(format!(
            "ANNULUS {} {} {} {} {}",
            pt(c),
            sr,
            br,
            hex_d(s.native_value()),
            hex_d(e.native_value())
        ));
    }

    fn draw_keyhole(&mut self, c: PixelPoint, sr: u32, br: u32, s: Angle, e: Angle) {
        self.e(format!(
            "KEYHOLE {} {} {} {} {}",
            pt(c),
            sr,
            br,
            hex_d(s.native_value()),
            hex_d(e.native_value())
        ));
    }

    fn draw_arc(&mut self, c: PixelPoint, radius: u32, s: Angle, e: Angle) {
        self.e(format!(
            "ARC {} {} {} {}",
            pt(c),
            radius,
            hex_d(s.native_value()),
            hex_d(e.native_value())
        ));
    }

    fn draw_focus_rectangle(&mut self, r: PixelRect) {
        self.e(format!("FOCUS {}", rc(&r)));
    }

    fn draw_text(&mut self, p: PixelPoint, text: &str) {
        self.e(format!("TEXT {} {}", pt(p), hex_bytes(text)));
    }

    fn draw_transparent_text(&mut self, p: PixelPoint, text: &str) {
        self.e(format!("TTEXT {} {}", pt(p), hex_bytes(text)));
    }

    fn draw_opaque_text(&mut self, p: PixelPoint, r: &PixelRect, text: &str) {
        self.e(format!("OTEXT {} {} {}", pt(p), rc(r), hex_bytes(text)));
    }

    fn draw_clipped_text_size(&mut self, p: PixelPoint, s: PixelSize, text: &str) {
        self.e(format!("CTEXT {} {} {} {}", pt(p), s.width, s.height, hex_bytes(text)));
    }

    fn draw_formatted_text(&mut self, r: PixelRect, text: &str, format: u32) -> u32 {
        self.e(format!("FTEXT {} {} {}", rc(&r), format, hex_bytes(text)));
        self.font_height()
    }
}
