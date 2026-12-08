// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! CrossSection/AirspaceXSRenderer.{hpp,cpp}

use canvas_core::{Canvas, Color, GlApi};
use engine_airspace::airspace::AirspacePtr;
use engine_airspace::visitor::{AirspaceIntersectionVisitor, AirspaceVisitor, IntersectionVisitorBase};
use engine_airspace::{AbstractAirspace, Airspaces};
use engine_glide::AltitudeState;
use geo_core::{GeoPoint, GeoVector};
use projection_core::dim::{PixelPoint, PixelRect};
use projection_core::layout::Layout;

use crate::airspace_preview::{prepare_fill, prepare_outline, unprepare_fill};
use crate::chart_renderer::ChartRenderer;
use crate::look::AirspaceLook;
use crate::settings::{AirspaceRendererSettings, ClassFillMode};

struct Slice<'a, C: Canvas, G: GlApi> {
    canvas: &'a mut C,
    gl: &'a G,
    chart: &'a ChartRenderer<'a>,
    settings: &'a AirspaceRendererSettings,
    look: &'a AirspaceLook,
    layout: &'a Layout,
    start: GeoPoint,
    state: AltitudeState,
    base: IntersectionVisitorBase,
}

impl<C: Canvas, G: GlApi> Slice<'_, C, G> {
    /// `RenderBox`
    fn render_box(&mut self, rc: PixelRect, ty: engine_airspace::class::AirspaceClass) {
        if prepare_fill(self.canvas, self.gl, ty, self.look, self.settings) {
            let class_settings = &self.settings.classes[ty as usize];
            let border_width =
                if class_settings.fill_mode == ClassFillMode::Padding { self.layout.scale_pen_width(10) } else { 0 };
            if border_width > 0
                && rc.get_width() > border_width.wrapping_mul(2)
                && rc.get_height() > border_width.wrapping_mul(2)
            {
                let mut border = rc;
                border.grow((border_width as i32).wrapping_neg());
                self.canvas.draw_rectangle(PixelRect::new(rc.left, rc.top, border.left, rc.bottom));
                self.canvas.draw_rectangle(PixelRect::new(border.right, rc.top, rc.right, rc.bottom));
                self.canvas.draw_rectangle(PixelRect::new(border.left, border.bottom, border.right, rc.bottom));
                self.canvas.draw_rectangle(PixelRect::new(border.left, rc.top, border.right, border.top));
            } else {
                self.canvas.draw_rectangle(rc);
            }
            unprepare_fill(self.gl);
        }
        if prepare_outline(self.canvas, ty, self.look, self.settings) {
            self.canvas.draw_rectangle(rc);
        }
    }

    /// `Render`
    fn render(&mut self, a: &AbstractAirspace) {
        let asclass = a.get_type_or_class();
        if self.base.intersections.is_empty() {
            return;
        }
        // IsAirspaceTypeVisible
        if !self.settings.classes[a.get_class_or_type() as usize].display {
            return;
        }
        let mut rcd = PixelRect {
            top: self.chart.screen_y(a.get_top_altitude(&self.state)),
            bottom: if a.is_base_terrain() { self.chart.screen_y(0.0) } else { self.chart.screen_y(a.get_base_altitude(&self.state)) },
            ..PixelRect::default()
        };

        let mut min_x = self.canvas.size().width as i32;
        let mut max_x = 0_i32;

        let intersections = self.base.intersections.clone();
        for (p_start, p_end) in intersections.iter() {
            rcd.left = self.chart.screen_x(self.start.distance(p_start));
            rcd.right = if p_start == p_end {
                self.chart.screen_x(self.chart.x_max())
            } else {
                self.chart.screen_x(self.start.distance(p_end))
            };
            if rcd.left < min_x {
                min_x = rcd.left;
            }
            if rcd.right > max_x {
                max_x = rcd.right;
            }
            self.render_box(rcd, asclass);
        }

        let pad = self.layout.get_text_padding() as i32;
        min_x = min_x.wrapping_add(pad);
        max_x = max_x.wrapping_sub(pad);

        let name = a.get_name();
        if !name.is_empty() && min_x < max_x {
            self.canvas.set_background_transparent();
            self.canvas.set_text_color(Color::black());
            let max_width = max_x.wrapping_sub(min_x) as u32;
            let name_size = self.canvas.calc_text_size(name);
            let x = if name_size.width >= max_width {
                min_x
            } else {
                min_x.wrapping_add(max_x).wrapping_sub(name_size.width as i32) / 2
            };
            let y = rcd.top.wrapping_add(rcd.bottom).wrapping_sub(name_size.height as i32) / 2;
            self.canvas.draw_clipped_text_width(PixelPoint::new(x, y), max_x.wrapping_sub(x) as u32, name);
        }
    }
}

impl<C: Canvas, G: GlApi> AirspaceVisitor for Slice<'_, C, G> {
    fn visit(&mut self, airspace: AirspacePtr) {
        self.render(&airspace.borrow());
    }
}

impl<C: Canvas, G: GlApi> AirspaceIntersectionVisitor for Slice<'_, C, G> {
    fn base(&mut self) -> &mut IntersectionVisitorBase {
        &mut self.base
    }
}

/// `AirspaceXSRenderer::Draw`
#[allow(clippy::too_many_arguments)]
pub fn draw<C: Canvas, G: GlApi>(
    canvas: &mut C,
    gl: &G,
    layout: &Layout,
    look: &AirspaceLook,
    settings: &AirspaceRendererSettings,
    chart: &ChartRenderer,
    database: &Airspaces,
    start: &GeoPoint,
    vec: &GeoVector,
    state: AltitudeState,
) {
    canvas.select_font(&look.name_font);
    let mut v = Slice {
        canvas,
        gl,
        chart,
        settings,
        look,
        layout,
        start: *start,
        state,
        base: IntersectionVisitorBase::default(),
    };
    database.visit_intersecting(start, &vec.end_point(start), true, &mut v);
}
