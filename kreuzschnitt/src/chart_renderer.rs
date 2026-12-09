// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/ChartRenderer.{hpp,cpp}: nur, was der Vertikalschnitt benutzt (Begin/Finish, Skalierung, DrawLine,
//! DrawNoData, DrawXGrid/DrawYGrid im Modus NUMERIC). int/unsigned-Mischrechnungen laufen wie in C++ modulo 2^32.
//! Das Canvas wird nicht im Struct gehalten, sondern je Aufruf übergeben.

use canvas_core::{Canvas, Color, Pen};
use projection_core::dim::{PixelPoint, PixelRect, PixelSize};
use projection_core::layout::Layout;

use crate::look::{ChartLook, ChartStyle};

/// `ChartRenderer::Axis`
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub scale: f64,
    pub min: f64,
    pub max: f64,
    pub unscaled: bool,
}

impl Axis {
    const fn new() -> Self {
        Self { scale: 0.0, min: 0.0, max: 0.0, unscaled: true }
    }

    /// `Axis::ToScreen`: `int((value - min) * scale)` (sättigend wie auf Android-arm64)
    fn screen_offset(&self, value: f64) -> i32 {
        ((value - self.min) * self.scale) as i32
    }
}

/// `FormatTicText` (NUMERIC): `step < 1` ("%.1f") ist aus dem Vertikalschnitt nie erreichbar (unit_step >= 5)
fn format_tic_text(val: f64) -> String {
    format!("{:.0}", val)
}

pub struct ChartRenderer<'a> {
    look: &'a ChartLook,
    layout: &'a Layout,
    rc: PixelRect,
    rc_chart: PixelRect,
    x: Axis,
    y: Axis,
    x_label_left: i32,
    y_label_bottom: i32,
    x_label: String,
    y_label: String,
    minor_tick_size: u32,
}

impl<'a> ChartRenderer<'a> {
    pub fn new(look: &'a ChartLook, layout: &'a Layout, rc: PixelRect) -> Self {
        Self {
            look,
            layout,
            rc,
            rc_chart: PixelRect::default(),
            x: Axis::new(),
            y: Axis::new(),
            x_label_left: 0,
            y_label_bottom: 0,
            x_label: String::new(),
            y_label: String::new(),
            minor_tick_size: layout.vpt_scale(4),
        }
    }

    pub fn set_x_label(&mut self, text: &str, unit: &str) {
        self.x_label = format!("{} [{}]", text, unit);
    }

    pub fn set_y_label(&mut self, text: &str, unit: &str) {
        self.y_label = format!("{} [{}]", text, unit);
    }

    pub fn chart_rect(&self) -> PixelRect {
        self.rc_chart
    }

    pub fn x_max(&self) -> f64 {
        self.x.max
    }

    pub fn y_min(&self) -> f64 {
        self.y.min
    }

    pub fn y_max(&self) -> f64 {
        self.y.max
    }

    /// `Begin()`
    pub fn begin<C: Canvas>(&mut self, canvas: &mut C) {
        let pad = self.layout.get_text_padding();
        self.rc_chart = self.rc;
        if !self.x_label.is_empty() {
            let (w, h) = self.look.axis_label_font.text_size(&self.x_label);
            self.rc_chart.bottom = self.rc_chart.bottom.wrapping_sub(h.wrapping_add(pad.wrapping_mul(2)) as i32);
            self.x_label_left = self.rc.right.wrapping_sub(w as i32).wrapping_sub(pad.wrapping_mul(2) as i32);
        }
        if !self.y_label.is_empty() {
            let (w, h) = self.look.axis_label_font.text_size(&self.y_label);
            let add = w.wrapping_add(pad.wrapping_mul(2)).max(self.layout.vpt_scale(30));
            self.rc_chart.left = self.rc_chart.left.wrapping_add(add as i32);
            self.y_label_bottom = self.rc.top.wrapping_add(h.wrapping_add(pad.wrapping_mul(2)) as i32);
        }
        if !self.x_label.is_empty() || !self.y_label.is_empty() {
            canvas.draw_filled_rectangle_color(self.rc_chart, Color::white());
        }
    }

    /// `Finish()`
    pub fn finish<C: Canvas>(&mut self, canvas: &mut C) {
        let pad = self.layout.get_text_padding();
        if !self.x_label.is_empty() {
            canvas.select_font(&self.look.axis_label_font);
            canvas.set_background_transparent();
            let t = canvas.calc_text_size(&self.x_label);
            let x = self.rc.right.wrapping_sub(t.width as i32).wrapping_sub(pad as i32);
            let y = self.rc.bottom.wrapping_sub(t.height as i32).wrapping_sub(pad as i32);
            canvas.draw_text(PixelPoint::new(x, y), &self.x_label);
        }
        if !self.y_label.is_empty() {
            canvas.select_font(&self.look.axis_label_font);
            canvas.set_background_transparent();
            canvas.draw_text(self.rc.with_padding(pad as i32).get_top_left(), &self.y_label);
        }
    }

    pub fn screen_x(&self, v: f64) -> i32 {
        self.rc_chart.left.wrapping_add(self.x.screen_offset(v))
    }

    pub fn screen_y(&self, v: f64) -> i32 {
        self.rc_chart.bottom.wrapping_sub(self.y.screen_offset(v))
    }

    pub fn to_screen(&self, x: f64, y: f64) -> PixelPoint {
        PixelPoint::new(self.screen_x(x), self.screen_y(y))
    }

    /// `ScaleXFromValue`
    pub fn scale_x_from_value(&mut self, value: f64) {
        if self.x.unscaled {
            self.x.min = value;
            self.x.max = value;
            self.x.unscaled = false;
        } else {
            self.x.min = value.min(self.x.min);
            self.x.max = value.max(self.x.max);
        }
        self.x.scale = self.x.max - self.x.min;
        if self.x.scale > 0.0 {
            self.x.scale = self.rc_chart.get_width() as f64 / self.x.scale;
        }
    }

    /// `ScaleYFromValue`
    pub fn scale_y_from_value(&mut self, value: f64) {
        if self.y.unscaled {
            self.y.min = value;
            self.y.max = value;
            self.y.unscaled = false;
        } else {
            self.y.min = value.min(self.y.min);
            self.y.max = value.max(self.y.max);
        }
        self.y.scale = self.y.max - self.y.min;
        if self.y.scale > 0.0 {
            self.y.scale = self.rc_chart.get_height() as f64 / self.y.scale;
        }
    }

    /// `DrawLine(min, max, pen)`; der Wächter `unscaled` (ChartRenderer.cpp:265) ist im Vertikalschnitt unerreichbar,
    /// weil vorher beide Achsen skaliert wurden
    pub fn draw_line<C: Canvas>(&self, canvas: &mut C, min: (f64, f64), max: (f64, f64), style: ChartStyle) {
        let pen: Pen = self.look.get_pen(style);
        canvas.select_pen(pen);
        canvas.draw_line(self.to_screen(min.0, min.1), self.to_screen(max.0, max.1));
    }

    /// `DrawNoData(text)`
    pub fn draw_no_data<C: Canvas>(&self, canvas: &mut C, text: &str) {
        canvas.select_font(&self.look.label_font);
        canvas.set_background_transparent();
        let s: PixelSize = canvas.calc_text_size(text);
        canvas.draw_text(self.rc.centered_top_left(s), text);
    }

    /// `DrawXGrid(tic_step, unit_step, UnitFormat::NUMERIC)`
    pub fn draw_x_grid<C: Canvas>(&self, canvas: &mut C, mut tic_step: f64, mut unit_step: f64) {
        let pad = self.layout.get_text_padding();
        canvas.select_font(&self.look.axis_value_font);
        canvas.set_background_transparent();
        let mut next_text = self.rc.left;
        while (self.x.max - self.x.min) / tic_step > 10.0 {
            tic_step *= 2.0;
            unit_step *= 2.0;
        }
        let top = self.rc_chart.top;
        let bottom = self.rc_chart.bottom;
        let tick = self.minor_tick_size as i32;
        let (y0, y1, y2, y3) = (top, bottom, top.wrapping_add(tick), bottom.wrapping_sub(tick));
        let y = y1.wrapping_add(pad as i32);
        let start = ((self.x.min / tic_step) as i32) as f64 * tic_step;
        let small_tic_step = tic_step / 5.0;

        let mut xval = start;
        while xval <= self.x.max {
            let xmin = self.screen_x(xval);
            if !(xmin < self.rc_chart.left || xmin > self.rc.right) {
                let style = if xval == 0.0 { ChartStyle::GridZero } else { ChartStyle::Grid };
                canvas.select_pen(self.look.get_pen(style));
                canvas.draw_line(PixelPoint::new(xmin, y0), PixelPoint::new(xmin, y1));
                let text = format_tic_text(xval * unit_step / tic_step);
                let w = canvas.calc_text_width(&text);
                let label_x = (xmin as u32).wrapping_sub(w / 2) as i32;
                if label_x >= next_text
                    && ((label_x as u32).wrapping_add(self.layout.vpt_scale(30)) as i32) < self.x_label_left
                {
                    canvas.draw_text(PixelPoint::new(label_x, y), &text);
                    next_text = (label_x as u32).wrapping_add(w).wrapping_add(pad) as i32;
                }
            }
            xval += tic_step;
        }

        let mut xval = start;
        while xval <= self.x.max + tic_step {
            let xmin = self.screen_x(xval);
            if !(xmin < self.rc_chart.left || xmin > self.rc.right) {
                canvas.select_pen(self.look.get_pen(ChartStyle::GridMinor));
                canvas.draw_line(PixelPoint::new(xmin, y0), PixelPoint::new(xmin, y2));
                canvas.draw_line(PixelPoint::new(xmin, y1), PixelPoint::new(xmin, y3));
            }
            xval += small_tic_step;
        }
    }

    /// `DrawYGrid(tic_step, unit_step, UnitFormat::NUMERIC)`
    pub fn draw_y_grid<C: Canvas>(&self, canvas: &mut C, mut tic_step: f64, mut unit_step: f64) {
        let pad = self.layout.get_text_padding();
        canvas.select_font(&self.look.axis_value_font);
        canvas.set_background_transparent();
        while (self.y.max - self.y.min) / tic_step > 10.0 {
            tic_step *= 2.0;
            unit_step *= 2.0;
        }
        let left = self.rc_chart.left;
        let right = self.rc_chart.right;
        let tick = self.minor_tick_size as i32;
        let (x0, x1, x2, x3) = (left, right, left.wrapping_add(tick), right.wrapping_sub(tick));
        let x = x0.wrapping_sub(pad as i32);
        let start = ((self.y.min / tic_step) as i32) as f64 * tic_step;
        let small_tic_step = tic_step / 5.0;

        let mut yval = start;
        while yval <= self.y.max {
            let ymin = self.screen_y(yval);
            if !(ymin < self.rc_chart.top || ymin > self.rc.bottom) {
                let style = if yval == 0.0 { ChartStyle::GridZero } else { ChartStyle::Grid };
                canvas.select_pen(self.look.get_pen(style));
                canvas.draw_line(PixelPoint::new(x0, ymin), PixelPoint::new(x1, ymin));
                if ymin > (self.y_label_bottom as u32).wrapping_add(self.layout.vpt_scale(30)) as i32 {
                    let text = format_tic_text(yval * unit_step / tic_step);
                    let c = canvas.calc_text_size(&text);
                    let tx = x.wrapping_sub(c.width as i32).max(self.rc.left.wrapping_add(pad as i32));
                    canvas.draw_text(PixelPoint::new(tx, ymin.wrapping_sub((c.height as i32) / 2)), &text);
                }
            }
            yval += tic_step;
        }

        let mut yval = start;
        while yval <= self.y.max + tic_step {
            let ymin = self.screen_y(yval);
            if !(ymin < self.rc_chart.top || ymin > self.rc.bottom) {
                canvas.select_pen(self.look.get_pen(ChartStyle::GridMinor));
                canvas.draw_line(PixelPoint::new(x0, ymin), PixelPoint::new(x2, ymin));
                canvas.draw_line(PixelPoint::new(x1, ymin), PixelPoint::new(x3, ymin));
            }
            yval += small_tic_step;
        }
    }
}
