// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! ui/canvas/Icon.cpp (OpenGL-Zweig, `MaskedIcon`) mit Bitmap-Stummel: eine Ressource ist nur ihre Nummer, die
//! Bitmap-Größe wird aus der Nummer abgeleitet (Breite 16 + (id*37)%48, Höhe 12 + (id*53)%40, wie ref/rec/ui/canvas/Bitmap.hpp).
//! Das Textur-Zeichnen schreibt `GL USE <shader> | ScopeAlphaBlend | TEXDRAW id l t r b 0 0 w h`.

use canvas_core::{GlApi, Log, ScopeAlphaBlend, emit};
use projection_core::dim::{PixelPoint, PixelRect, PixelSize};
use projection_core::layout::Layout;

/// `ResourceId` (Stummel): 0 = nicht definiert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceId(pub u32);

impl ResourceId {
    pub const NULL: ResourceId = ResourceId(0);

    pub const fn is_defined(&self) -> bool {
        self.0 != 0
    }
}

pub const IDB_TARGET: ResourceId = ResourceId(225);
pub const IDB_TARGET_HD: ResourceId = ResourceId(226);
pub const IDB_TARGET_UHD: ResourceId = ResourceId(227);

// Kartenmaßstab-Pfeile (Nummern aus output/UNIX/include/MakeResource.hpp, wie ref/karte4_stub/Resources.hpp)
pub const IDB_MAPSCALE_LEFT: ResourceId = ResourceId(181);
pub const IDB_MAPSCALE_LEFT_HD: ResourceId = ResourceId(182);
pub const IDB_MAPSCALE_LEFT_UHD: ResourceId = ResourceId(183);
pub const IDB_MAPSCALE_RIGHT: ResourceId = ResourceId(184);
pub const IDB_MAPSCALE_RIGHT_HD: ResourceId = ResourceId(185);
pub const IDB_MAPSCALE_RIGHT_UHD: ResourceId = ResourceId(186);

/// `Bitmap::Load` (Stummel): Größe aus der Nummer.
pub fn bitmap_size(id: ResourceId) -> PixelSize {
    PixelSize::new(16 + id.0.wrapping_mul(37) % 48, 12 + id.0.wrapping_mul(53) % 40)
}

#[derive(Clone, Copy, Debug)]
pub struct MaskedIcon {
    id: u32,
    size: PixelSize,
    origin: PixelPoint,
}

impl Default for MaskedIcon {
    fn default() -> Self {
        Self { id: 0, size: PixelSize::default(), origin: PixelPoint::new(0, 0) }
    }
}

impl MaskedIcon {
    pub fn size(&self) -> PixelSize {
        self.size
    }

    /// `IconStretchFixed10`
    fn stretch_fixed10(layout: &Layout, source_dpi: u32) -> u32 {
        layout.vpt_scale(72 * 1024 * 3 / 2) / source_dpi
    }

    /// `MaskedIcon::LoadResource`; `vdpi` ist `Layout::vdpi`.
    pub fn load_resource(
        &mut self,
        layout: &Layout,
        vdpi: u32,
        mut id: ResourceId,
        big_id: ResourceId,
        ultra_id: ResourceId,
        center: bool,
    ) {
        let mut stretch: u32 = 1024;
        let mut source_dpi: u32 = 96;
        if vdpi >= 120 {
            if vdpi >= 220 && ultra_id.is_defined() {
                id = ultra_id;
                source_dpi = 300;
            } else if big_id.is_defined() {
                id = big_id;
                source_dpi = 192;
            }
            stretch = Self::stretch_fixed10(layout, source_dpi);
        }
        self.id = id.0;
        let bs = bitmap_size(id);
        self.size = PixelSize::new(bs.width.wrapping_mul(stretch) >> 10, bs.height.wrapping_mul(stretch) >> 10);
        if center {
            self.origin = PixelPoint::new((self.size.width / 2) as i32, (self.size.height / 2) as i32);
        } else {
            self.origin = PixelPoint::new(0, 0);
        }
    }

    fn draw_texture<G: GlApi>(&self, log: &Log, gl: &G, shader: &str, dest: PixelRect) {
        emit(log, &format!("GL USE {}", shader));
        let _alpha_blend = ScopeAlphaBlend::new(gl);
        let bs = bitmap_size(ResourceId(self.id));
        emit(
            log,
            &format!(
                "TEXDRAW {} {} {} {} {} 0 0 {} {}",
                self.id, dest.left, dest.top, dest.right, dest.bottom, bs.width, bs.height
            ),
        );
    }

    /// `Draw(canvas, PixelPoint)`
    pub fn draw<G: GlApi>(&self, log: &Log, gl: &G, p: PixelPoint) {
        let p = PixelPoint::new(p.x.wrapping_sub(self.origin.x), p.y.wrapping_sub(self.origin.y));
        self.draw_texture(log, gl, "texture", PixelRect::from_origin_size(p, self.size));
    }

    /// `Draw(canvas, PixelRect, inverse)`
    pub fn draw_rect<G: GlApi>(&self, log: &Log, gl: &G, rc: &PixelRect, inverse: bool) {
        let position = rc.centered_top_left(self.size);
        self.draw_texture(
            log,
            gl,
            if inverse { "invert" } else { "texture" },
            PixelRect::from_origin_size(position, self.size),
        );
    }
}
