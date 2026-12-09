// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/TrailRenderer.cpp (OpenGL-Zweig, `BulkPixelPoint` 16 Bit). `TraceComputer` ist auf den für das
//! Zeichnen gelesenen Teil (die volle `Trace`) verkürzt; die Sperre (Mutex) entfällt, weil hier nur ein Thread läuft.

use canvas_core::Canvas;
use engine_trace_wp::trace::{Trace, TracePoint, TracePointVector};
use geo_core::earth_math::find_latitude_longitude;
use geo_core::{GeoBounds, GeoPoint};
use math_core::Angle;
use projection_core::dim::{BulkPixelPoint, PixelPoint};
use projection_core::projection::Projection;
use projection_core::window_projection::WindowProjection;
use basis_core::time::stamp::TimeStamp;

use crate::trail_look::{NUMSNAILCOLORS, TrailLength, TrailLook, TrailSettings, TrailType};

/// `TraceComputer` (nur `full` und `LockedCopyTo`)
pub struct TraceComputer {
    pub full: Trace,
}

impl TraceComputer {
    /// `LockedCopyTo(v, min_time, location, resolution)`
    pub fn locked_copy_to(&self, v: &mut TracePointVector, min_time: u32, location: &GeoPoint, resolution: f64) {
        self.full.get_points_resolution(v, min_time, location, resolution);
    }
}

/// Die von `Draw` gelesenen Felder von `NMEAInfo`.
#[derive(Clone, Copy, Debug)]
pub struct TrailBasic {
    pub location_available: bool,
    pub location: GeoPoint,
    pub time: TimeStamp,
}

/// Die von `Draw` gelesenen Felder von `DerivedInfo`.
#[derive(Clone, Copy, Debug)]
pub struct TrailDerived {
    pub wind_available: bool,
    pub wind_bearing: Angle,
    pub wind_norm: f64,
}

fn get_snail_color_index(vario: f64, min_vario: f64, max_vario: f64) -> usize {
    let cv = if vario < 0.0 { -vario / min_vario } else { vario / max_vario };
    ((((cv + 1.0) / 2.0 * NUMSNAILCOLORS as f64) as i32).clamp(0, NUMSNAILCOLORS as i32 - 1)) as usize
}

fn get_altitude_color_index(alt: f64, min_alt: f64, max_alt: f64) -> usize {
    let relative_altitude = (alt - min_alt) / (max_alt - min_alt);
    let max = NUMSNAILCOLORS as i32 - 1;
    ((relative_altitude * max as f64) as i32).clamp(0, max) as usize
}

fn get_min_max(type_: TrailType, trace: &[TracePoint]) -> (f64, f64) {
    let (mut value_min, mut value_max);
    if type_ == TrailType::Altitude {
        value_max = 1000.0;
        value_min = 500.0;
        for i in trace {
            value_max = i.get_altitude().max(value_max);
            value_min = i.get_altitude().min(value_min);
        }
    } else {
        value_max = 0.75;
        value_min = -2.0;
        for i in trace {
            value_max = i.get_vario().max(value_max);
            value_min = i.get_vario().min(value_min);
        }
        value_max = 7.5f64.min(value_max);
        value_min = (-5.0f64).max(value_min);
    }
    (value_min, value_max)
}

pub struct TrailRenderer<'a> {
    look: &'a TrailLook,
    trace: Vec<TracePoint>,
    points: Vec<BulkPixelPoint>,
}

impl<'a> TrailRenderer<'a> {
    pub fn new(look: &'a TrailLook) -> Self {
        Self { look, trace: Vec::new(), points: Vec::new() }
    }

    /// Die geladene Spur (für Tests/Treiber).
    pub fn trace(&self) -> &[TracePoint] {
        &self.trace
    }

    /// `LoadTrace(trace_computer)`
    pub fn load_trace_all(&mut self, trace_computer: &TraceComputer) -> bool {
        self.trace.clear();
        let mut v = TracePointVector(Vec::new());
        trace_computer.full.get_points(&mut v);
        self.trace = v.0;
        !self.trace.is_empty()
    }

    /// `LoadTrace(trace_computer, min_time, projection)`
    pub fn load_trace(&mut self, trace_computer: &TraceComputer, min_time: TimeStamp, projection: &WindowProjection) -> bool {
        self.trace.clear();
        let mut v = TracePointVector(Vec::new());
        trace_computer.locked_copy_to(
            &mut v,
            min_time.to_duration() as u32,
            &projection.get_geo_screen_center(),
            projection.distance_pixels_to_meters(3),
        );
        self.trace = v.0;
        !self.trace.is_empty()
    }

    #[allow(clippy::too_many_arguments)] // Signatur 1:1 zum Original
    pub fn draw<C: Canvas>(
        &mut self,
        canvas: &mut C,
        trace_computer: &TraceComputer,
        projection: &WindowProjection,
        min_time: TimeStamp,
        mut enable_traildrift: bool,
        pos: PixelPoint,
        basic: &TrailBasic,
        calculated: &TrailDerived,
        settings: &TrailSettings,
    ) {
        if settings.length == TrailLength::Off {
            return;
        }
        if !self.load_trace(trace_computer, min_time, projection) {
            return;
        }
        if !basic.location_available || !calculated.wind_available {
            enable_traildrift = false;
        }
        let mut traildrift = GeoPoint::new(Angle::zero(), Angle::zero());
        if enable_traildrift {
            let tp1 = find_latitude_longitude(&basic.location, calculated.wind_bearing, calculated.wind_norm);
            traildrift = basic.location - tp1;
        }
        let (value_min, value_max) = get_min_max(settings.type_, &self.trace);
        let scaled_trail = settings.scaling_enabled && projection.get_map_scale() <= 6000.0;
        let bounds: GeoBounds = projection.get_screen_bounds().scale(4.0);

        let mut last_point = PixelPoint::new(0, 0);
        let mut last_valid = false;
        for i in &self.trace {
            let gp = if enable_traildrift {
                i.get_location().parametric(&traildrift, i.calculate_drift(basic.time))
            } else {
                i.get_location()
            };
            if !bounds.is_inside_point(gp) {
                // the point is outside of the MapWindow; don't paint it
                last_valid = false;
                continue;
            }
            let pt = projection.geo_to_screen(&gp);
            if last_valid {
                if settings.type_ == TrailType::Altitude {
                    let index = get_altitude_color_index(i.get_altitude(), value_min, value_max);
                    canvas.select_pen(self.look.trail_pens[index]);
                    canvas.draw_line_piece(last_point, pt);
                } else {
                    let color_index = get_snail_color_index(i.get_vario(), value_min, value_max);
                    let mid = PixelPoint::new(
                        pt.x.wrapping_add(last_point.x) / 2,
                        pt.y.wrapping_add(last_point.y) / 2,
                    );
                    if i.get_vario() < 0.0
                        && matches!(
                            settings.type_,
                            TrailType::Vario1Dots
                                | TrailType::Vario2Dots
                                | TrailType::VarioDotsAndLines
                                | TrailType::VarioEink
                        )
                    {
                        canvas.select_null_pen();
                        canvas.select_brush(self.look.trail_brushes[color_index]);
                        canvas.draw_circle(mid, self.look.trail_widths[color_index]);
                    } else {
                        // positive vario case
                        if matches!(settings.type_, TrailType::VarioDotsAndLines | TrailType::VarioEink) {
                            canvas.select_brush(self.look.trail_brushes[color_index]);
                            canvas.select_pen(self.look.trail_pens[color_index]); // fixed-width pen
                            canvas.draw_circle(mid, self.look.trail_widths[color_index]);
                        } else if scaled_trail {
                            // width scaled to vario
                            canvas.select_pen(self.look.scaled_trail_pens[color_index]);
                        } else {
                            // fixed-width pen
                            canvas.select_pen(self.look.trail_pens[color_index]);
                        }
                        canvas.draw_line_piece(last_point, pt);
                    }
                }
            }
            last_point = pt;
            last_valid = true;
        }
        if last_valid {
            canvas.draw_line(last_point, pos);
        }
    }

    /// `Draw(canvas, projection)`: die mit `LoadTrace` geladene Spur mit dem `trace_pen`.
    pub fn draw_loaded<C: Canvas>(&mut self, canvas: &mut C, projection: &Projection) {
        canvas.select_pen(self.look.trace_pen);
        let locs: Vec<GeoPoint> = self.trace.iter().map(|i| i.get_location()).collect();
        self.draw_trace_vector(canvas, projection, &locs);
    }

    /// `Draw(canvas, trace_computer, projection, min_time)`
    pub fn draw_computer<C: Canvas>(
        &mut self,
        canvas: &mut C,
        trace_computer: &TraceComputer,
        projection: &WindowProjection,
        min_time: TimeStamp,
    ) {
        if self.load_trace(trace_computer, min_time, projection) {
            self.draw_loaded(canvas, projection);
        }
    }

    /// `Prepare(n)`: Puffer der Länge n (Inhalt verworfen).
    pub fn prepare(&mut self, n: usize) -> &mut [BulkPixelPoint] {
        self.points.clear();
        self.points.resize(n, BulkPixelPoint::new(0, 0));
        &mut self.points
    }

    pub fn draw_prepared_polyline<C: Canvas>(&mut self, canvas: &mut C, n: usize) {
        canvas.draw_polyline(&self.points[..n]);
    }

    pub fn draw_prepared_polygon<C: Canvas>(&mut self, canvas: &mut C, n: usize) {
        canvas.draw_polygon(&self.points[..n]);
    }

    /// `DrawTraceVector(canvas, projection, trace)` (ContestTraceVector bzw. TracePointVector, nur die Orte)
    pub fn draw_trace_vector<C: Canvas>(&mut self, canvas: &mut C, projection: &Projection, locations: &[GeoPoint]) {
        let n = locations.len();
        let p = self.prepare(n);
        for (d, l) in p.iter_mut().zip(locations.iter()) {
            let s = projection.geo_to_screen(l);
            *d = BulkPixelPoint::new(s.x, s.y);
        }
        self.draw_prepared_polyline(canvas, n);
    }

    /// `DrawTriangle`: Spurindizes 1..3 einer Spur der Länge 5.
    pub fn draw_triangle<C: Canvas>(&mut self, canvas: &mut C, projection: &Projection, locations: &[GeoPoint]) {
        let start = 1;
        let n = 3;
        let p = self.prepare(n);
        for (k, d) in p.iter_mut().enumerate() {
            let s = projection.geo_to_screen(&locations[start + k]);
            *d = BulkPixelPoint::new(s.x, s.y);
        }
        self.draw_prepared_polygon(canvas, n);
    }
}
