// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Look/TaskLook.cpp (HasColors() = true, ColorWithAlpha = WithAlpha).

use canvas_core::{Brush, Color, Pen, PenStyle, dark_color, light_color};
use projection_core::layout::Layout;

use crate::icon::{IDB_TARGET, IDB_TARGET_HD, IDB_TARGET_UHD, MaskedIcon};
use crate::wind_arrow_look::ALPHA_OVERLAY;

pub struct TaskLook {
    pub oz_current_pen: Pen,
    pub oz_active_pen: Pen,
    pub oz_inactive_pen: Pen,
    pub leg_active_pen: Pen,
    pub leg_inactive_pen: Pen,
    pub arrow_active_pen: Pen,
    pub arrow_inactive_pen: Pen,
    pub isoline_pen: Pen,
    pub bearing_pen: Pen,
    pub best_cruise_track_pen: Pen,
    pub best_cruise_track_brush: Brush,
    pub highlight_pen: Pen,
    pub target_icon: MaskedIcon,
    pub hb_gray: Brush,
    pub hb_green: Brush,
    pub hb_orange: Brush,
    pub hb_light_gray: Brush,
    pub hb_not_reachable_terrain: Brush,
}

impl TaskLook {
    /// `TaskLook::Initialise`; `vdpi` ist `Layout::vdpi` (für `target_icon`).
    pub fn initialise(layout: &Layout, vdpi: u32) -> Self {
        let task_color = Color::rgb(0x62, 0x4e, 0x90);
        let bearing_color = Color::rgb(0xff, 0x00, 0xff); // COLOR_MAGENTA
        let isoline_color = bearing_color;
        let mut target_icon = MaskedIcon::default();
        target_icon.load_resource(layout, vdpi, IDB_TARGET, IDB_TARGET_HD, IDB_TARGET_UHD, true);
        Self {
            oz_current_pen: Pen::solid(layout.scale_pen_width(2), task_color),
            oz_active_pen: Pen::solid(layout.scale_pen_width(1), task_color),
            oz_inactive_pen: Pen::solid(layout.scale_pen_width(1), dark_color(task_color)),
            leg_active_pen: Pen::new(PenStyle::Dash2, layout.scale_pen_width(2), task_color),
            leg_inactive_pen: Pen::new(PenStyle::Dash2, layout.scale_pen_width(1), task_color),
            arrow_active_pen: Pen::solid(layout.scale_pen_width(2), task_color),
            arrow_inactive_pen: Pen::solid(layout.scale_pen_width(1), task_color),
            isoline_pen: Pen::new(PenStyle::Dash2, layout.scale_pen_width(1), isoline_color),
            bearing_pen: Pen::solid(layout.scale_pen_width(2), bearing_color),
            best_cruise_track_brush: Brush::new(bearing_color.with_alpha(ALPHA_OVERLAY)),
            best_cruise_track_pen: Pen::solid(layout.scale_pen_width(1), dark_color(bearing_color)),
            highlight_pen: Pen::solid(layout.scale_pen_width(4), Color::black()),
            target_icon,
            hb_gray: Brush::new(Color::gray()),
            hb_green: Brush::new(Color::rgb(0x00, 0xff, 0x00)),
            hb_orange: Brush::new(Color::rgb(0xff, 0xa2, 0x00)),
            hb_light_gray: Brush::new(Color::rgb(0xc0, 0xc0, 0xc0)),
            hb_not_reachable_terrain: Brush::new(light_color(Color::rgb(0xff, 0x00, 0x00))),
        }
    }
}
