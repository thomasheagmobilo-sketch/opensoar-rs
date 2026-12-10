// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/AircraftRenderer.cpp (OpenGL-Zweig) und Look/AircraftLook.cpp. `BulkPixelPoint` ist 16 Bit,
//! `IsDithered()` = false. `CanvasRotateShift` und die GL-Aufrufe der Bitmap-Zeichnung werden aufgezeichnet
//! (Zeilen `ROTSHIFT x y rad(f32) scale(f32)` / `ROTSHIFT END`, `SHADER ALPHA`, `GL VATTR4`, `GL BINDTEX`,
//! `GL ENVA`, `GL VAP`, `GL DRAW`, `GL DISVA`), Format wie ref/karte4_stub/rec/Rec.cpp.

use canvas_core::{Brush, Canvas, Color, GlApi, Log, Pen, ScopeAlphaBlend, dark_color, emit};
use canvas_core::log::{hex4, hex_f};
use math_core::Angle;
use projection_core::dim::{BulkPixelPoint, PixelPoint, PixelSize};
use projection_core::layout::Layout;

/// `AircraftSymbol` (MapSettings.hpp), Reihenfolge wie im Original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AircraftSymbol {
    Simple,
    Detailed,
    SimpleLarge,
    HangGlider,
    ParaGlider,
}

impl AircraftSymbol {
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Simple,
            1 => Self::Detailed,
            2 => Self::SimpleLarge,
            3 => Self::HangGlider,
            4 => Self::ParaGlider,
            _ => return None,
        })
    }
}

/// Der benutzte Ausschnitt aus `MapSettings`.
#[derive(Clone, Copy, Debug)]
pub struct AircraftMapSettings {
    pub terrain_enable: bool,
    pub aircraft_symbol: AircraftSymbol,
}

/// Geladene Textur (`GLTexture`): sichtbare Größe, zugewiesene Größe, Spiegelung.
#[derive(Clone, Copy, Debug)]
pub struct GliderTexture {
    pub size: PixelSize,
    pub allocated: PixelSize,
    pub flipped: bool,
}

/// `AircraftLook`
pub struct AircraftLook {
    pub aircraft_pen: Pen,
    pub aircraft_simple1_pen: Pen,
    pub aircraft_simple2_pen: Pen,
    pub canopy_pen: Pen,
    pub canopy_brush: Brush,
    /// `glider_bitmap` (None = nicht definiert)
    pub glider_bitmap: Option<GliderTexture>,
    pub glider_bitmap_loaded: bool,
}

impl AircraftLook {
    /// `AircraftLook::Initialise()`: keine Skalierung (CanvasRotateShift skaliert).
    pub fn initialise() -> Self {
        Self {
            aircraft_pen: Pen::solid(1, Color::rgb(0x40, 0x40, 0x40)),
            aircraft_simple1_pen: Pen::solid(1, Color::black()),
            aircraft_simple2_pen: Pen::solid(3, Color::white()),
            canopy_pen: Pen::solid(1, dark_color(Color::rgb(0x00, 0xff, 0xff))),
            canopy_brush: Brush::new(Color::rgb(0x00, 0xff, 0xff)),
            glider_bitmap: None,
            glider_bitmap_loaded: false,
        }
    }
}

/// `CanvasRotateShift`: zeichnet Anfang und (beim Verlassen) Ende auf.
struct RotateShift<'a> {
    log: &'a Log,
}

impl<'a> RotateShift<'a> {
    fn new(log: &'a Log, pos: PixelPoint, angle: Angle, scale: f32) -> Self {
        emit(
            log,
            &format!("ROTSHIFT {} {} {} {}", pos.x, pos.y, hex_f(angle.radians_value() as f32), hex_f(scale)),
        );
        Self { log }
    }
}

impl Drop for RotateShift<'_> {
    fn drop(&mut self) {
        emit(self.log, "ROTSHIFT END");
    }
}

/// `ScopeVertexPointer`: Position-Attribut 1 an/aus.
struct ScopeVertexPointer<'a> {
    log: &'a Log,
}

impl<'a> ScopeVertexPointer<'a> {
    fn new(log: &'a Log) -> Self {
        emit(log, "GL ENVA 1");
        emit(log, &format!("GL VAP 1 2 {} 0 0", hex4(0x1402)));
        Self { log }
    }
}

impl Drop for ScopeVertexPointer<'_> {
    fn drop(&mut self) {
        emit(self.log, "GL DISVA 1");
    }
}

fn import(v: u8) -> f32 {
    v as f32 / 255.0f32
}

/// `DrawRotatedAlphaBitmap`
fn draw_rotated_alpha_bitmap<G: GlApi>(
    log: &Log,
    gl: &G,
    tex: &GliderTexture,
    centre: PixelPoint,
    angle: Angle,
    draw_size: i32,
    color: (u8, u8, u8),
) {
    let tsize = tex.size;
    if tsize.width == 0 || tsize.height == 0 {
        return;
    }
    let hw = draw_size as f32 * 0.5f32;
    let hh = hw * tsize.height as f32 / tsize.width as f32;
    let (sn, cs) = angle.sin_cos();
    let s = sn as f32;
    let c = cs as f32;
    let rot = |x: f32, y: f32| -> BulkPixelPoint {
        let rx = (x * c - y * s).round() as i64 as i32;
        let ry = (x * s + y * c).round() as i64 as i32;
        BulkPixelPoint::new(centre.x.wrapping_add(rx), centre.y.wrapping_add(ry))
    };
    let vertices = [rot(-hw, -hh), rot(hw, -hh), rot(-hw, hh), rot(hw, hh)];
    let alloc = tex.allocated;
    let x1 = tsize.width as f32 / alloc.width as f32;
    let y1 = tsize.height as f32 / alloc.height as f32;
    let fl = tex.flipped;
    let coord: [f32; 8] = [
        0.0, if fl { y1 } else { 0.0 },
        x1, if fl { y1 } else { 0.0 },
        0.0, if fl { 0.0 } else { y1 },
        x1, if fl { 0.0 } else { y1 },
    ];
    emit(log, "SHADER ALPHA");
    emit(
        log,
        &format!(
            "GL VATTR4 3 {} {} {} {}",
            hex_f(import(color.0)),
            hex_f(import(color.1)),
            hex_f(import(color.2)),
            hex_f(1.0f32)
        ),
    );
    let _alpha_blend = ScopeAlphaBlend::new(gl);
    emit(log, &format!("GL BINDTEX {} 1", hex4(0x0DE1)));
    let _vp = ScopeVertexPointer::new(log);
    emit(log, "GL ENVA 2");
    emit(log, &format!("GL VAP 2 2 {} 0 0", hex4(0x1406)));
    let mut draw = format!("GL DRAW {} 0 4 V", hex4(0x0005));
    for v in &vertices {
        draw.push_str(&format!(" {} {}", v.x, v.y));
    }
    draw.push_str(" T");
    for t in &coord {
        draw.push_str(&format!(" {}", hex_f(*t)));
    }
    emit(log, &draw);
    emit(log, "GL DISVA 2");
}

/// `DrawGliderBitmap`: false, wenn die Bitmap fehlt (Aufrufer fällt auf das Polygon zurück).
fn draw_glider_bitmap<G: GlApi>(
    log: &Log,
    gl: &G,
    layout: &Layout,
    look: &mut AircraftLook,
    loader: &dyn Fn() -> Option<GliderTexture>,
    angle: Angle,
    pos: PixelPoint,
) -> bool {
    if !look.glider_bitmap_loaded {
        look.glider_bitmap = loader();
        look.glider_bitmap_loaded = true;
    }
    let Some(tex) = look.glider_bitmap else {
        return false;
    };
    let size = layout.scale_int(38);
    draw_rotated_alpha_bitmap(log, gl, &tex, pos, angle, size.wrapping_add(layout.scale_int(3)), (255, 255, 255));
    draw_rotated_alpha_bitmap(log, gl, &tex, pos, angle, size, (0, 0, 0));
    true
}

const fn p(x: i32, y: i32) -> BulkPixelPoint {
    BulkPixelPoint::new(x, y)
}

fn draw_mirrored_polygon<C: Canvas>(
    src: &[BulkPixelPoint],
    canvas: &mut C,
    log: &Log,
    layout: &Layout,
    angle: Angle,
    pos: PixelPoint,
) {
    let n = src.len();
    let mut dst = vec![BulkPixelPoint::default(); 2 * n];
    dst[..n].copy_from_slice(src);
    for i in 0..n {
        dst[2 * n - i - 1].x = dst[i].x.wrapping_neg();
        dst[2 * n - i - 1].y = dst[i].y;
    }
    let _rotate_shift = RotateShift::new(log, pos, angle, layout.scale_double(0.5) as f32);
    canvas.draw_polygon(&dst);
}

fn draw_detailed_aircraft<C: Canvas>(
    canvas: &mut C,
    log: &Log,
    layout: &Layout,
    inverse: bool,
    look: &AircraftLook,
    angle: Angle,
    pos: PixelPoint,
) {
    {
        const AIRCRAFT: [BulkPixelPoint; 12] = [
            p(0, -10), p(-2, -7), p(-2, -2), p(-16, -2), p(-32, -1), p(-32, 2),
            p(-1, 3), p(-1, 15), p(-3, 15), p(-5, 17), p(-5, 18), p(0, 18),
        ];
        if !inverse {
            canvas.select_white_brush();
            canvas.select_pen(look.aircraft_pen);
        } else {
            canvas.select_black_brush();
            canvas.select_white_pen();
        }
        draw_mirrored_polygon(&AIRCRAFT, canvas, log, layout, angle, pos);
    }
    {
        const CANOPY: [BulkPixelPoint; 4] = [p(0, -7), p(-1, -7), p(-1, -2), p(0, -1)];
        canvas.select_pen(look.canopy_pen);
        canvas.select_brush(look.canopy_brush);
        draw_mirrored_polygon(&CANOPY, canvas, log, layout, angle, pos);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_simple_aircraft<C: Canvas, G: GlApi>(
    canvas: &mut C,
    log: &Log,
    gl: &G,
    layout: &Layout,
    look: &mut AircraftLook,
    loader: &dyn Fn() -> Option<GliderTexture>,
    angle: Angle,
    pos: PixelPoint,
    large: bool,
) {
    if draw_glider_bitmap(log, gl, layout, look, loader, angle, pos) {
        return;
    }
    const AIRCRAFT_LARGE: [BulkPixelPoint; 16] = [
        p(1, -7), p(1, -1), p(17, -1), p(17, 1), p(1, 1), p(1, 10), p(5, 10), p(5, 12),
        p(-5, 12), p(-5, 10), p(-1, 10), p(-1, 1), p(-17, 1), p(-17, -1), p(-1, -1), p(-1, -7),
    ];
    const AIRCRAFT_SMALL: [BulkPixelPoint; 18] = [
        p(0, -7), p(1, -6), p(1, -1), p(12, 0), p(12, 1), p(1, 2), p(1, 5), p(4, 5), p(4, 6), p(0, 6),
        p(-4, 6), p(-4, 5), p(-1, 5), p(-1, 2), p(-12, 1), p(-12, 0), p(-1, -1), p(-1, -6),
    ];
    let aircraft: &[BulkPixelPoint] = if large { &AIRCRAFT_LARGE } else { &AIRCRAFT_SMALL };
    // RotatedPolygonRenderer (OpenGL): Scale(100 / 100.) -> double -> float
    let _rotate_shift = RotateShift::new(log, pos, angle, layout.scale_double(1.0) as f32);
    canvas.select_hollow_brush();
    canvas.select_pen(look.aircraft_simple2_pen);
    canvas.draw_polygon(aircraft);
    canvas.select_black_brush();
    canvas.select_pen(look.aircraft_simple1_pen);
    canvas.draw_polygon(aircraft);
}

fn draw_hang_glider<C: Canvas>(
    canvas: &mut C,
    log: &Log,
    layout: &Layout,
    angle: Angle,
    pos: PixelPoint,
    inverse: bool,
) {
    const AIRCRAFT: [BulkPixelPoint; 12] = [
        p(1, -3), p(7, 0), p(13, 4), p(13, 6), p(6, 3), p(1, 2),
        p(-1, 2), p(-6, 3), p(-13, 6), p(-13, 4), p(-7, 0), p(-1, -3),
    ];
    if inverse {
        canvas.select_black_brush();
        canvas.select_white_pen();
    } else {
        canvas.select_white_brush();
        canvas.select_black_pen();
    }
    let _rotate_shift = RotateShift::new(log, pos, angle, layout.scale_double(1.0) as f32);
    canvas.draw_polygon(&AIRCRAFT);
}

fn draw_para_glider<C: Canvas>(
    canvas: &mut C,
    log: &Log,
    layout: &Layout,
    angle: Angle,
    pos: PixelPoint,
    inverse: bool,
) {
    const AIRCRAFT: [BulkPixelPoint; 15] = [
        // Wing
        p(-5, 3), p(-11, 2), p(-14, 1), p(-14, -1), p(-11, -2), p(-5, -3),
        p(5, -3), p(11, -2), p(14, -1), p(14, 1), p(11, 2), p(5, 3),
        // Arrow on wing
        p(2, 3), p(-2, 3), p(0, -3),
    ];
    let _rotate_shift = RotateShift::new(log, pos, angle, layout.scale_double(1.0) as f32);
    if inverse {
        canvas.select_black_brush();
        canvas.select_white_pen();
    } else {
        canvas.select_white_brush();
        canvas.select_black_pen();
    }
    canvas.draw_polygon(&AIRCRAFT[..AIRCRAFT.len() - 3]);
    canvas.select_null_pen();
    if inverse {
        canvas.select_white_brush();
    } else {
        canvas.select_black_brush();
    }
    canvas.draw_polygon(&AIRCRAFT[AIRCRAFT.len() - 3..]);
}

/// `AircraftRenderer::Draw`. `loader` ersetzt `Bitmap::LoadFile(LocalPath("glider_mono64.png"), MONO)`
/// (None = Datei fehlt/Fehler).
#[allow(clippy::too_many_arguments)]
pub fn draw_aircraft<C: Canvas, G: GlApi>(
    canvas: &mut C,
    log: &Log,
    gl: &G,
    layout: &Layout,
    settings: &AircraftMapSettings,
    look: &mut AircraftLook,
    loader: &dyn Fn() -> Option<GliderTexture>,
    angle: Angle,
    pos: PixelPoint,
) {
    // IsDithered() ist false
    let inverse = !settings.terrain_enable;
    match settings.aircraft_symbol {
        AircraftSymbol::Detailed => draw_detailed_aircraft(canvas, log, layout, inverse, look, angle, pos),
        AircraftSymbol::SimpleLarge => draw_simple_aircraft(canvas, log, gl, layout, look, loader, angle, pos, true),
        AircraftSymbol::Simple => draw_simple_aircraft(canvas, log, gl, layout, look, loader, angle, pos, false),
        AircraftSymbol::HangGlider => draw_hang_glider(canvas, log, layout, angle, pos, inverse),
        AircraftSymbol::ParaGlider => draw_para_glider(canvas, log, layout, angle, pos, inverse),
    }
}
