// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! CrossSection/TerrainXSRenderer.{hpp,cpp}

use canvas_core::{Canvas, Brush};
use projection_core::dim::BulkPixelPoint;
use terrain_core::types::{TerrainHeight, TerrainType};

use crate::chart_renderer::ChartRenderer;

/// `CrossSectionRenderer::NUM_SLICES`
pub const NUM_SLICES: usize = 64;

pub struct TerrainXsRenderer<'a> {
    pub terrain_brush: &'a Brush,
    pub sea_brush: &'a Brush,
}

impl TerrainXsRenderer<'_> {
    /// `TerrainXSRenderer::Draw`
    pub fn draw<C: Canvas>(&self, canvas: &mut C, chart: &ChartRenderer, elevations: &[TerrainHeight; NUM_SLICES]) {
        let mut points: Vec<BulkPixelPoint> = Vec::with_capacity(NUM_SLICES + 2);
        canvas.select_null_pen();
        let mut last_type = TerrainType::Unknown;
        let mut last_distance = 0.0_f64;
        let hmin = chart.y_min();
        let max_distance = chart.x_max();
        let sp = |chart: &ChartRenderer, x: f64, y: f64| BulkPixelPoint::from_pixel_point(chart.to_screen(x, y));

        for (j, &e) in elevations.iter().enumerate().take(NUM_SLICES) {
            let distance_factor = j as f64 / (NUM_SLICES - 1) as f64;
            let distance = distance_factor * max_distance;
            let ty = e.get_type();

            // Close and paint polygon
            if j != 0 && ty != last_type && last_type != TerrainType::Unknown {
                let center = (distance + last_distance) / 2.0;
                points.push(sp(chart, center, hmin));
                points.push(sp(chart, center, hmin));
                self.draw_polygon(canvas, last_type, &points);
            }

            if ty != TerrainType::Unknown {
                let h = (e.get_value_or_0() as f64).max(hmin);
                if j == 0 {
                    points.push(sp(chart, distance, hmin));
                    points.push(sp(chart, distance, h));
                } else if ty != last_type {
                    points.clear();
                    let center = (distance + last_distance) / 2.0;
                    points.push(sp(chart, center, hmin));
                    points.push(sp(chart, center, hmin));
                }

                if j + 1 == NUM_SLICES {
                    points.push(sp(chart, distance, h));
                    points.push(sp(chart, distance, hmin));
                    self.draw_polygon(canvas, ty, &points);
                } else if ty == last_type && j != 0 {
                    points.push(sp(chart, distance, h));
                }
            }

            last_type = ty;
            last_distance = distance;
        }
    }

    fn draw_polygon<C: Canvas>(&self, canvas: &mut C, ty: TerrainType, points: &[BulkPixelPoint]) {
        canvas.select_brush(if ty == TerrainType::Water { *self.sea_brush } else { *self.terrain_brush });
        canvas.draw_polygon(points);
    }
}
