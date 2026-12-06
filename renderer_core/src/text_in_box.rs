// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/TextInBox.cpp (OpenGL-Zweig): Text mit Hintergrundform, optional in die Karte geschoben.
//! int/unsigned-Rechnung wie im Original modulo 2^32.

use canvas_core::{Brush, Canvas, Color, GlApi, ScopeAlphaBlend};
use projection_core::dim::{PixelPoint, PixelRect, PixelSize};
use projection_core::layout::Layout;

use crate::label_block::LabelBlock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelShape {
    Simple = 0,
    Filled = 1,
    Outlined = 2,
    OutlinedInverted = 3,
    RoundedWhite = 4,
    RoundedBlack = 5,
}

impl LabelShape {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Simple,
            1 => Self::Filled,
            2 => Self::Outlined,
            3 => Self::OutlinedInverted,
            4 => Self::RoundedWhite,
            _ => Self::RoundedBlack,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalPosition {
    Above,
    Centered,
    Below,
}

#[derive(Clone, Copy, Debug)]
pub struct TextInBoxMode {
    pub shape: LabelShape,
    pub align: Alignment,
    pub vertical_position: VerticalPosition,
    pub move_in_view: bool,
}

impl Default for TextInBoxMode {
    fn default() -> Self {
        Self {
            shape: LabelShape::Simple,
            align: Alignment::Left,
            vertical_position: VerticalPosition::Below,
            move_in_view: false,
        }
    }
}

fn text_in_box_move_in_view(rc: &mut PixelRect, map_rc: &PixelRect) -> PixelPoint {
    let mut offset = PixelPoint::new(0, 0);

    // If label is above maprect: move label down into maprect
    if map_rc.top > rc.top {
        let d = map_rc.top.wrapping_sub(rc.top) as u32 as i32;
        rc.top = rc.top.wrapping_add(d);
        rc.bottom = rc.bottom.wrapping_add(d);
        offset.y = offset.y.wrapping_add(d);
    }

    // If label is right of maprect
    if map_rc.right < rc.right {
        let d = map_rc.right.wrapping_sub(rc.right) as u32 as i32;
        rc.right = rc.right.wrapping_add(d);
        rc.left = rc.left.wrapping_add(d);
        offset.x = offset.x.wrapping_add(d);
    }

    // If label is below maprect
    if map_rc.bottom < rc.bottom {
        let d = map_rc.bottom.wrapping_sub(rc.bottom) as u32 as i32;
        rc.top = rc.top.wrapping_add(d);
        rc.bottom = rc.bottom.wrapping_add(d);
        offset.y = offset.y.wrapping_add(d);
    }

    // If label is left of maprect
    if map_rc.left > rc.left {
        let d = map_rc.left.wrapping_sub(rc.left) as u32 as i32;
        rc.right = rc.right.wrapping_add(d);
        rc.left = rc.left.wrapping_add(d);
        offset.x = offset.x.wrapping_add(d);
    }

    offset
}

pub fn render_shadowed_text<C: Canvas>(canvas: &mut C, text: &str, p: PixelPoint, inverted: bool) {
    canvas.set_background_transparent();

    canvas.set_text_color(if inverted { Color::black() } else { Color::white() });
    let offset = (canvas.font_height() / 12) as i32;
    canvas.draw_text(PixelPoint::new(p.x.wrapping_add(offset), p.y.wrapping_add(offset)), text);
    canvas.draw_text(PixelPoint::new(p.x.wrapping_sub(offset), p.y.wrapping_add(offset)), text);
    canvas.draw_text(PixelPoint::new(p.x.wrapping_add(offset), p.y.wrapping_sub(offset)), text);
    canvas.draw_text(PixelPoint::new(p.x.wrapping_sub(offset), p.y.wrapping_sub(offset)), text);

    canvas.set_text_color(if inverted { Color::white() } else { Color::black() });
    canvas.draw_text(p, text);
}

/// Rückgabe: true, wenn wirklich geschrieben wurde.
#[allow(clippy::too_many_arguments)] // Signatur 1:1 zum Original
pub fn text_in_box<C: Canvas, G: GlApi>(
    canvas: &mut C,
    gl: &G,
    layout: &Layout,
    text: &str,
    mut p: PixelPoint,
    mode: TextInBoxMode,
    map_rc: &PixelRect,
    label_block: Option<&mut LabelBlock>,
) -> bool {
    // landable waypoint label inside white box
    let tsize = canvas.calc_text_size(text);

    if mode.align == Alignment::Right {
        p.x = p.x.wrapping_sub(tsize.width as i32);
    } else if mode.align == Alignment::Center {
        p.x = p.x.wrapping_sub((tsize.width / 2) as i32);
    }

    if mode.vertical_position == VerticalPosition::Above {
        p.y = p.y.wrapping_sub(tsize.height as i32);
    } else if mode.vertical_position == VerticalPosition::Centered {
        p.y = p.y.wrapping_sub((tsize.height / 2) as i32);
    }

    let padding = layout.get_text_padding() as i32;
    let mut rc = PixelRect {
        left: p.x.wrapping_sub(padding).wrapping_sub(1),
        right: p.x.wrapping_add(tsize.width as i32).wrapping_add(padding),
        top: p.y,
        bottom: p.y.wrapping_add(tsize.height as i32).wrapping_add(1),
    };

    if mode.move_in_view {
        let offset = text_in_box_move_in_view(&mut rc, map_rc);
        p.x = p.x.wrapping_add(offset.x);
        p.y = p.y.wrapping_add(offset.y);
    }

    if let Some(lb) = label_block
        && !lb.check(rc)
    {
        return false;
    }

    if mode.shape == LabelShape::RoundedBlack || mode.shape == LabelShape::RoundedWhite {
        if mode.shape == LabelShape::RoundedBlack {
            canvas.select_black_pen();
        } else {
            canvas.select_white_pen();
        }

        {
            let _alpha_blend = ScopeAlphaBlend::new(gl);
            canvas.select_brush(Brush::new(Color::white().with_alpha(0xa0)));

            canvas.draw_round_rectangle(rc, PixelSize::new(layout.vpt_scale(8), layout.vpt_scale(8)));
        }

        canvas.set_background_transparent();
        canvas.set_text_color(Color::black());
        canvas.draw_text(p, text);
    } else if mode.shape == LabelShape::Filled {
        canvas.set_background_color(Color::white());
        canvas.set_text_color(Color::black());
        canvas.draw_opaque_text(p, &rc, text);
    } else if mode.shape == LabelShape::Outlined {
        render_shadowed_text(canvas, text, p, false);
    } else if mode.shape == LabelShape::OutlinedInverted {
        render_shadowed_text(canvas, text, p, true);
    } else {
        canvas.set_background_transparent();
        canvas.set_text_color(Color::black());
        canvas.draw_text(p, text);
    }

    true
}

/// Überladung mit `PixelSize screen_size`: `TextInBox(..., PixelRect{screen_size}, label_block)`
#[allow(clippy::too_many_arguments)] // Signatur 1:1 zum Original
pub fn text_in_box_size<C: Canvas, G: GlApi>(
    canvas: &mut C,
    gl: &G,
    layout: &Layout,
    text: &str,
    p: PixelPoint,
    mode: TextInBoxMode,
    screen_size: PixelSize,
    label_block: Option<&mut LabelBlock>,
) -> bool {
    text_in_box(canvas, gl, layout, text, p, mode, &PixelRect::from_size(screen_size), label_block)
}
