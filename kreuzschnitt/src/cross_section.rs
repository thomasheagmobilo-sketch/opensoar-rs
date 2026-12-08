// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! CrossSection/CrossSectionRenderer.{hpp,cpp} (ohne CrossSectionWidget/-Window)

use basis_core::units::units::{get_altitude_name, get_distance_name, to_sys_altitude, to_sys_distance};
use canvas_core::{Canvas, Color, GlApi};
use computer::state::{DerivedInfo, MoreData};
use engine_airspace::Airspaces;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use engine_glide::glide_solvers::glide_state::GlideState;
use engine_glide::glide_solvers::mac_cready::MacCready;
use engine_glide::AltitudeState;
use geo_core::{GeoPoint, GeoVector};
use projection_core::dim::{BulkPixelPoint, PixelRect};
use projection_core::layout::Layout;
use terrain_core::types::TerrainHeight;

use crate::aircraft_state::to_aircraft_state;
use crate::airspace_xs;
use crate::chart_renderer::ChartRenderer;
use crate::look::{AirspaceLook, ChartLook, ChartStyle, CrossSectionLook};
use crate::settings::AirspaceRendererSettings;
use crate::terrain_xs::{NUM_SLICES, TerrainXsRenderer};

/// Höhenquelle (`RasterTerrain::Lease` -> `RasterMap::GetHeight`)
pub trait HeightSource {
    fn get_height(&self, p: &GeoPoint) -> TerrainHeight;
}

pub struct CrossSectionRenderer<'a> {
    pub inverse: bool,
    pub look: &'a CrossSectionLook,
    pub chart_look: &'a ChartLook,
    pub airspace_look: &'a AirspaceLook,
    pub layout: &'a Layout,
    pub gps_info: MoreData,
    pub calculated_info: DerivedInfo,
    pub glide_settings: GlideSettings,
    pub glide_polar: GlidePolar,
    pub airspace_settings: AirspaceRendererSettings,
    pub vec: GeoVector,
    pub start: GeoPoint,
    pub terrain: Option<&'a dyn HeightSource>,
    pub airspace_database: Option<&'a Airspaces>,
}

impl CrossSectionRenderer<'_> {
    /// `Paint(canvas, rc)`
    pub fn paint<C: Canvas, G: GlApi>(&self, canvas: &mut C, gl: &G, rc: PixelRect) {
        let mut chart = ChartRenderer::new(self.chart_look, self.layout, rc);
        chart.set_x_label("D", get_distance_name());
        chart.set_y_label("h", get_altitude_name());
        chart.begin(canvas);

        if !self.vec.is_valid() || !self.start.is_valid() {
            chart.draw_no_data(canvas, "Not moving");
            chart.finish(canvas);
            return;
        }

        // DrawVerticalGradient: ohne EYE_CANDY nur `DrawFilledRectangle(rc, fallback_color)`
        canvas.draw_filled_rectangle_color(chart.chart_rect(), self.look.background_color);

        let nav_altitude = if self.gps_info.nav_altitude_available() { self.gps_info.nav_altitude } else { 0.0 };
        let hmin = if nav_altitude > 3300.0 { nav_altitude - 3300.0 } else { 0.0 }; // fdim
        let hmax = f64::max(3300.0, nav_altitude + 1000.0);

        chart.scale_x_from_value(0.0);
        chart.scale_x_from_value(self.vec.distance);
        chart.scale_y_from_value(hmin);
        chart.scale_y_from_value(hmax);

        let elevations = self.update_terrain();

        if let Some(db) = self.airspace_database {
            let a = to_aircraft_state(&self.gps_info, &self.calculated_info);
            let state = AltitudeState {
                altitude: a.altitude,
                working_band_fraction: a.working_band_fraction,
                altitude_agl: a.altitude_agl,
            };
            airspace_xs::draw(
                canvas,
                gl,
                self.layout,
                self.airspace_look,
                &self.airspace_settings,
                &chart,
                db,
                &self.start,
                &self.vec,
                state,
            );
        }

        TerrainXsRenderer { terrain_brush: &self.look.terrain_brush, sea_brush: &self.look.sea_brush }
            .draw(canvas, &chart, &elevations);
        self.paint_working(canvas, &chart);
        self.paint_glide(canvas, &chart);
        self.paint_aircraft(canvas, &chart, rc);

        canvas.set_text_color(if self.inverse { Color::white() } else { self.look.text_color });
        canvas.select_font(&self.look.grid_font);

        self.paint_grid(canvas, &chart);
        chart.finish(canvas);
    }

    /// `UpdateTerrain`
    fn update_terrain(&self) -> [TerrainHeight; NUM_SLICES] {
        let Some(terrain) = self.terrain else {
            return [TerrainHeight::INVALID; NUM_SLICES];
        };
        let point_diff = self.vec.end_point(&self.start) - self.start;
        let mut out = [TerrainHeight::INVALID; NUM_SLICES];
        for (i, slot) in out.iter_mut().enumerate() {
            let factor = i as f64 / (NUM_SLICES - 1) as f64;
            let slice_point = self.start + point_diff * factor;
            *slot = terrain.get_height(&slice_point);
        }
        out
    }

    /// `PaintGlide`
    fn paint_glide<C: Canvas>(&self, canvas: &mut C, chart: &ChartRenderer) {
        if !self.gps_info.nav_altitude_available() || !self.glide_polar.is_valid() {
            return;
        }
        let altitude = self.gps_info.nav_altitude;
        let mc = MacCready::new_with_settings(&self.glide_settings, &self.glide_polar);
        let task = GlideState::new(self.vec, 0.0, altitude, self.calculated_info.get_wind_or_zero());
        let result = mc.solve_straight(&task);
        if !result.is_ok() {
            return;
        }
        let arrival = result.get_arrival_altitude_self();
        if arrival > 0.0 {
            chart.draw_line(canvas, (0.0, altitude), (result.vector.distance, arrival), ChartStyle::Blue);
        } else {
            let dh = altitude - arrival;
            if dh > 0.0 {
                let p = altitude / dh;
                chart.draw_line(canvas, (0.0, altitude), (result.vector.distance * p, 0.0), ChartStyle::Blue);
            }
        }
    }

    /// `PaintWorking`
    fn paint_working<C: Canvas>(&self, canvas: &mut C, chart: &ChartRenderer) {
        let h_max = self.calculated_info.common_stats.height_max_working;
        if h_max > chart.y_min() && h_max < chart.y_max() {
            chart.draw_line(canvas, (0.0, h_max), (chart.x_max(), h_max), ChartStyle::BlueThinDash);
        }
        let h_min = self.calculated_info.common_stats.height_min_working;
        if h_min > chart.y_min() && h_min < chart.y_max() {
            chart.draw_line(canvas, (0.0, h_min), (chart.x_max(), h_min), ChartStyle::BlueThinDash);
        }
    }

    /// `PaintAircraft`
    fn paint_aircraft<C: Canvas>(&self, canvas: &mut C, chart: &ChartRenderer, rc: PixelRect) {
        if !self.gps_info.nav_altitude_available() {
            return;
        }
        canvas.select_brush(self.look.aircraft_brush);
        canvas.select_null_pen();
        let l0 = BulkPixelPoint::from_pixel_point(chart.to_screen(0.0, self.gps_info.nav_altitude));
        let (l0x, l0y) = (l0.x as i32, l0.y as i32);
        let l1 = BulkPixelPoint::new(rc.left, l0y);
        let l1x = l1.x as i32;
        let l2 = BulkPixelPoint::new(l1x, l0y - (l0x - l1x) / 2);
        let l3 = BulkPixelPoint::new((l1x + l0x) / 2, l0y);
        canvas.draw_triangle_fan(&[l0, l1, l2, l3]);
    }

    /// `PaintGrid`
    fn paint_grid<C: Canvas>(&self, canvas: &mut C, chart: &ChartRenderer) {
        canvas.set_text_color(if self.inverse { Color::white() } else { self.look.text_color });
        chart.draw_x_grid(canvas, to_sys_distance(5.0), 5.0);
        chart.draw_y_grid(canvas, to_sys_altitude(1000.0), 1000.0);
    }
}
