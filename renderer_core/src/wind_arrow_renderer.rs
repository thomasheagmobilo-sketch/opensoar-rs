// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/WindArrowRenderer.cpp (OpenGL-Zweig). `BulkPixelPoint` ist 16 Bit: Punkte werden beim Speichern
//! abgeschnitten (wie in C++).

use basis_core::units::units::to_user_wind_speed;
use canvas_core::{Brush, Canvas, Color, GlApi, ScopeAlphaBlend};
use math_core::Angle;
use math_core::fast_rotation::IntPoint2D;
use math_core::screen::polygon_rotate_shift;
use math_core::util::{iround, uround};
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelRect};
use projection_core::layout::Layout;

use crate::text_in_box::{Alignment, LabelShape, TextInBoxMode, VerticalPosition, text_in_box};
use crate::wind_arrow_look::WindArrowLook;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindArrowStyle {
    ArrowHead = 0,
    FullArrow = 1,
    NoArrow = 2,
}

impl WindArrowStyle {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::ArrowHead,
            1 => Self::FullArrow,
            _ => Self::NoArrow,
        }
    }
}

/// `SpeedVector` (nur die beiden benutzten Felder)
#[derive(Clone, Copy, Debug)]
pub struct WindVector {
    pub bearing: Angle,
    pub norm: f64,
}

/// Der von `Draw(..., DerivedInfo, MoreData, MapSettings)` gelesene Ausschnitt.
#[derive(Clone, Copy, Debug)]
pub struct WindInfo {
    pub wind_available: bool,
    pub wind: WindVector,
    /// `calculated.wind_source == WindSource::EXTERNAL`
    pub wind_external: bool,
    pub external_instantaneous_wind_available: bool,
    pub external_instantaneous_wind: WindVector,
    pub wind_arrow_style: WindArrowStyle,
}


pub struct WindArrowRenderer<'a> {
    look: &'a WindArrowLook,
    layout: Layout,
}

fn rotate<const N: usize>(pts: &mut [BulkPixelPoint; N], pos: PixelPoint, angle: Angle, scale: i32) {
    let mut ip: Vec<IntPoint2D> = pts.iter().map(|p| IntPoint2D::new(p.x as i32, p.y as i32)).collect();
    polygon_rotate_shift(&mut ip, IntPoint2D::new(pos.x, pos.y), angle, scale);
    for (d, s) in pts.iter_mut().zip(ip.iter()) {
        *d = BulkPixelPoint::new(s.x, s.y);
    }
}

impl<'a> WindArrowRenderer<'a> {
    pub fn new(look: &'a WindArrowLook, layout: Layout) -> Self {
        Self { look, layout }
    }

    #[allow(clippy::too_many_arguments)] // Signatur 1:1 zum Original
    pub fn draw_arrow<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        pos: PixelPoint,
        angle: Angle,
        width: u32,
        length: u32,
        tail_length: u32,
        arrow_style: WindArrowStyle,
        offset: i32,
        scale: u32,
        brush: &Brush,
    ) {
        // Draw arrow
        let neg_offset = offset.wrapping_neg();
        let mut arrow = [
            BulkPixelPoint::new(0, neg_offset.wrapping_add(tail_length as i32)),
            BulkPixelPoint::new(
                (width as i32).wrapping_neg(),
                neg_offset.wrapping_sub(tail_length.wrapping_add(length) as i32),
            ),
            BulkPixelPoint::new(0, neg_offset.wrapping_sub(length.wrapping_sub(tail_length) as i32)),
            BulkPixelPoint::new(
                width as i32,
                neg_offset.wrapping_sub(tail_length.wrapping_add(length) as i32),
            ),
        ];

        // Rotate the arrow
        rotate(&mut arrow, pos, angle, scale as i32);

        canvas.select_pen(self.look.arrow_pen);
        canvas.select_brush(*brush);
        {
            let _alpha_blend = ScopeAlphaBlend::new(gl);
            canvas.draw_polygon(&arrow);
        }

        // Draw arrow shaft
        if arrow_style == WindArrowStyle::FullArrow {
            let mut shaft = [
                BulkPixelPoint::new(0, neg_offset.wrapping_add(tail_length as i32)),
                BulkPixelPoint::new(
                    0,
                    neg_offset.wrapping_sub(tail_length.wrapping_add(length.min(20).wrapping_mul(3)) as i32),
                ),
            ];

            rotate(&mut shaft, pos, angle, scale as i32);

            canvas.select_pen(self.look.shaft_pen);
            canvas.draw_line(shaft[0].to_pixel_point(), shaft[1].to_pixel_point());
        }
    }

    #[allow(clippy::too_many_arguments)] // Signatur 1:1 zum Original
    pub fn draw<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        screen_angle: Angle,
        wind: WindVector,
        pos: PixelPoint,
        rc: &PixelRect,
        arrow_style: WindArrowStyle,
        brush: &Brush,
    ) {
        const ARROW_WIDTH: u32 = 6;
        const ARROW_TAIL_LENGTH: u32 = 3;
        const ARROW_OFFSET: u32 = 23;

        let scale = self.layout.scale_unsigned(100);
        let angle = wind.bearing - screen_angle;

        // Draw arrow (and shaft)
        let length = uround(4.0 * wind.norm);
        self.draw_arrow(
            canvas,
            gl,
            pos,
            angle,
            ARROW_WIDTH,
            length,
            ARROW_TAIL_LENGTH,
            arrow_style,
            ARROW_OFFSET as i32,
            scale,
            brush,
        );

        // Draw wind speed label
        let buffer = format!("{}", iround(to_user_wind_speed(wind.norm)));

        canvas.set_text_color(Color::black());
        canvas.select_font(&self.look.font);

        let mut label = [BulkPixelPoint::new(
            0,
            (ARROW_OFFSET.wrapping_add(length).wrapping_add(ARROW_TAIL_LENGTH) as i32).wrapping_neg(),
        )];
        rotate(&mut label, pos, angle, scale as i32);

        let style = TextInBoxMode {
            shape: LabelShape::Outlined,
            align: Alignment::Center,
            vertical_position: VerticalPosition::Centered,
            move_in_view: false,
        };

        text_in_box(canvas, gl, &self.layout, &buffer, label[0].to_pixel_point(), style, rc, None);
    }

    pub fn draw_info<C: Canvas, G: GlApi>(
        &self,
        canvas: &mut C,
        gl: &G,
        screen_angle: Angle,
        pos: PixelPoint,
        rc: &PixelRect,
        info: &WindInfo,
    ) {
        if !info.wind_available || info.wind_arrow_style == WindArrowStyle::NoArrow {
            return;
        }

        // don't bother drawing it if not significant
        if info.wind.norm < 1.0 {
            return;
        }

        self.draw(
            canvas,
            gl,
            screen_angle,
            info.wind,
            pos,
            rc,
            info.wind_arrow_style,
            if info.wind_external {
                &self.look.arrow_brush_extern
            } else {
                &self.look.arrow_brush
            },
        );

        if !info.external_instantaneous_wind_available {
            return;
        }

        self.draw(
            canvas,
            gl,
            screen_angle,
            info.external_instantaneous_wind,
            pos,
            rc,
            info.wind_arrow_style,
            &self.look.arrow_brush_instantaneous,
        );
    }
}
