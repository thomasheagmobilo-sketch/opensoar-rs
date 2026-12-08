// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/TrackLineRenderer.cpp (OpenGL-Zweig, `BulkPixelPoint` 16 Bit). Von `MapLook` wird nur der Stift
//! `track_line_pen` gebraucht (Look/MapLook.cpp: `Create(3, COLOR_GRAY)`, ungeskaliert); die übrige
//! Look-Kette von `MapLook::Initialise` ist nicht Teil dieser Welle.

use canvas_core::{Canvas, Color, Pen};
use geo_core::GeoPoint;
use geo_core::earth_math::find_latitude_longitude;
use geo_core::geo_vector::GeoVector;
use math_core::Angle;
use math_core::util::iround;
use projection_core::dim::{BulkPixelPoint, PixelPoint};
use projection_core::window_projection::WindowProjection;

const ARC_STEPS: u32 = 10;
const ARC_SWEEP_DEG: f64 = 135.0;
const MIN_RATE_DEG: f64 = 1.0;

/// `DisplayGroundTrack`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayGroundTrack {
    Off = 0,
    On = 1,
    Auto = 2,
}

impl DisplayGroundTrack {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Off,
            1 => Self::On,
            _ => Self::Auto,
        }
    }
}

/// Die von `Draw` gelesenen Felder von `NMEAInfo`.
#[derive(Clone, Copy, Debug)]
pub struct TrackBasic {
    pub track_available: bool,
    pub heading_available: bool,
    pub airspeed_available: bool,
    pub track: Angle,
    pub heading: Angle,
    pub location: GeoPoint,
    pub true_airspeed: f64,
}

/// Die von `Draw` gelesenen Felder von `DerivedInfo`.
#[derive(Clone, Copy, Debug)]
pub struct TrackDerived {
    pub turn_rate_heading_smoothed: Angle,
    pub circling: bool,
    pub wind_available: bool,
    pub wind_bearing: Angle,
    pub wind_norm: f64,
}

/// Der gelesene Teil von `MapLook`.
pub struct TrackLineLook {
    pub track_line_pen: Pen,
}

impl TrackLineLook {
    pub fn initialise() -> Self {
        Self { track_line_pen: Pen::solid(3, Color::gray()) }
    }
}

pub struct TrackLineRenderer<'a> {
    look: &'a TrackLineLook,
}

/// `std::max(a, b)` wie in C++ (`a < b ? b : a`)
fn cpp_max(a: Angle, b: Angle) -> Angle {
    if a < b { b } else { a }
}

impl<'a> TrackLineRenderer<'a> {
    pub fn new(look: &'a TrackLineLook) -> Self {
        Self { look }
    }

    /// `Draw(canvas, screen_angle, track_angle, pos)`
    pub fn draw_simple<C: Canvas>(&self, canvas: &mut C, screen_angle: Angle, track_angle: Angle, pos: PixelPoint) {
        let (x, y) = (track_angle - screen_angle).sin_cos();
        let end = PixelPoint::new(pos.x.wrapping_add(iround(x * 400.0)), pos.y.wrapping_sub(iround(y * 400.0)));
        canvas.select_pen(self.look.track_line_pen);
        canvas.draw_line(pos, end);
    }

    /// `Draw(canvas, projection, pos, basic, calculated, settings, wind_relative)`
    #[allow(clippy::too_many_arguments)] // Signatur 1:1 zum Original
    pub fn draw<C: Canvas>(
        &self,
        canvas: &mut C,
        projection: &WindowProjection,
        pos: PixelPoint,
        basic: &TrackBasic,
        calculated: &TrackDerived,
        display_ground_track: DisplayGroundTrack,
        wind_relative: bool,
    ) {
        if !basic.track_available || !basic.heading_available {
            return;
        }
        if basic.airspeed_available
            && calculated.turn_rate_heading_smoothed.absolute() >= Angle::degrees(MIN_RATE_DEG)
        {
            self.draw_projected(canvas, projection, basic, calculated, wind_relative);
        }
        if display_ground_track == DisplayGroundTrack::Off || calculated.circling {
            return;
        }
        if display_ground_track == DisplayGroundTrack::Auto
            && (basic.track - basic.heading).as_delta().absolute() < Angle::degrees(5.0)
        {
            return;
        }
        self.draw_simple(canvas, projection.get_screen_angle(), basic.track, pos);
    }

    fn draw_projected<C: Canvas>(
        &self,
        canvas: &mut C,
        projection: &WindowProjection,
        basic: &TrackBasic,
        calculated: &TrackDerived,
        wind_relative: bool,
    ) {
        let traildrift = if calculated.wind_available && !wind_relative {
            let tp1 = find_latitude_longitude(&basic.location, calculated.wind_bearing, calculated.wind_norm);
            basic.location - tp1
        } else {
            GeoPoint::new(Angle::zero(), Angle::zero())
        };

        let dt = (Angle::degrees(ARC_SWEEP_DEG) / ARC_STEPS as f64)
            / cpp_max(Angle::degrees(MIN_RATE_DEG), calculated.turn_rate_heading_smoothed.absolute());

        let mut heading = basic.heading;
        let mut loc = basic.location;
        let mut pts = [BulkPixelPoint::new(0, 0); ARC_STEPS as usize + 1];
        let s = projection.geo_to_screen(&loc);
        pts[0] = BulkPixelPoint::new(s.x, s.y);
        let mut i = 1;
        while i <= ARC_STEPS as usize {
            let v = GeoVector { distance: basic.true_airspeed * dt, bearing: heading };
            loc = v.end_point(&loc.parametric(&traildrift, dt));
            let s = projection.geo_to_screen(&loc);
            pts[i] = BulkPixelPoint::new(s.x, s.y);
            heading += calculated.turn_rate_heading_smoothed * dt;
            i += 1;
        }
        canvas.select_pen(self.look.track_line_pen);
        canvas.draw_polyline(&pts[..i]);
    }
}
