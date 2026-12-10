// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! InfoBoxes/InfoBoxLayout.{hpp,cpp} und Border.hpp: Rechteckberechnung der InfoBoxen.
//! `PixelSize` ist in C++ `unsigned`, `PixelRect` `int`; Mischungen int/unsigned rechnen modulo 2^32
//! (`add_u`/`sub_u`). Die „obsoleten“ Geometrien erreichen in C++ `gcc_unreachable()` (undefiniertes Verhalten):
//! hier `unreachable!()`, der Treiber erzeugt sie nie.

pub const BORDER_TOP: i32 = 1 << 1;
pub const BORDER_RIGHT: i32 = 1 << 2;
pub const BORDER_BOTTOM: i32 = 1 << 3;
pub const BORDER_LEFT: i32 = 1 << 4;

/// `InfoBoxSettings::MAX_CONTENTS` (Panel::MAX_CONTENTS)
pub const MAX_CONTENTS: usize = 24;

const CONTROLHEIGHTRATIO: f64 = 7.4;

/// `geometry_counts`
const GEOMETRY_COUNTS: [u8; 31] = [
    8, 8, 8, 8, 8, 8, 9, 5, 12, 24, 12, 12, 9, 8, 4, 4, 4, 4, 8, 16, 15, 10, 10, 10, 12, 15, 18, 13, 18, 12, 16,
];

/// `InfoBoxSettings::Geometry`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Geometry {
    Split8 = 0,
    BottomRight8 = 1,
    TopLeft8 = 2,
    ObsoleteSplit8 = 3,
    ObsoleteTopLeft8 = 4,
    ObsoleteBottomRight8 = 5,
    Right9Vario = 6,
    Right5 = 7,
    BottomRight12 = 8,
    Right24 = 9,
    ObsoleteBottomRight12 = 10,
    TopLeft12 = 11,
    Left6Right3Vario = 12,
    Bottom8Vario = 13,
    TopLeft4 = 14,
    BottomRight4 = 15,
    ObsoleteBottomRight4 = 16,
    ObsoleteTopLeft4 = 17,
    Top8Vario = 18,
    Right16 = 19,
    Left12Right3Vario = 20,
    TopLeft10 = 21,
    BottomRight10 = 22,
    Split10 = 23,
    Split3x4 = 24,
    Split3x5 = 25,
    Split3x6 = 26,
    Top8VarioBottom5 = 27,
    Top8VarioBottom10 = 28,
    Top12Vario = 29,
    Top16Vario = 30,
}

impl Geometry {
    /// Wert 0..=30 als Geometrie, sonst `None` (C++: Wert ausserhalb der Aufzählung).
    pub fn from_u8(v: u8) -> Option<Self> {
        use Geometry::*;
        const ALLE: [Geometry; 31] = [
            Split8, BottomRight8, TopLeft8, ObsoleteSplit8, ObsoleteTopLeft8, ObsoleteBottomRight8, Right9Vario, Right5,
            BottomRight12, Right24, ObsoleteBottomRight12, TopLeft12, Left6Right3Vario, Bottom8Vario, TopLeft4, BottomRight4,
            ObsoleteBottomRight4, ObsoleteTopLeft4, Top8Vario, Right16, Left12Right3Vario, TopLeft10, BottomRight10, Split10,
            Split3x4, Split3x5, Split3x6, Top8VarioBottom5, Top8VarioBottom10, Top12Vario, Top16Vario,
        ];
        ALLE.get(v as usize).copied()
    }
}

/// `PixelRect`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl PixelRect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }
}

/// `InfoBoxLayout::Layout`
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub geometry: Geometry,
    pub landscape: bool,
    pub control_width: u32,
    pub control_height: u32,
    pub count: u32,
    pub positions: [PixelRect; MAX_CONTENTS],
    pub vario: PixelRect,
    pub remaining: PixelRect,
}

impl Layout {
    /// `HasVario()`
    pub fn has_vario(&self) -> bool {
        self.vario.right > self.vario.left && self.vario.bottom > self.vario.top
    }

    /// `ClearVario()`
    pub fn clear_vario(&mut self) {
        self.vario = PixelRect::new(0, 0, 0, 0);
    }
}

/// int + unsigned (rechnet als unsigned, Ergebnis wieder int)
fn add_u(a: i32, b: u32) -> i32 {
    (a as u32).wrapping_add(b) as i32
}

/// int - unsigned
fn sub_u(a: i32, b: u32) -> i32 {
    (a as u32).wrapping_sub(b) as i32
}

/// `MakeTopRow`
fn make_top_row(w: u32, h: u32, p: &mut [PixelRect], mut left: i32, right: i32, top: i32) -> i32 {
    let bottom = add_u(top, h);
    for r in p.iter_mut() {
        r.left = left;
        left = add_u(left, w);
        r.right = left;
        r.top = top;
        r.bottom = bottom;
    }
    /* assign remaining pixels to last InfoBox */
    let n = p.len();
    p[n - 1].right = right;
    bottom
}

/// `MakeBottomRow`
fn make_bottom_row(w: u32, h: u32, p: &mut [PixelRect], left: i32, right: i32, bottom: i32) -> i32 {
    let top = sub_u(bottom, h);
    make_top_row(w, h, p, left, right, top);
    top
}

/// `MakeLeftColumn`
fn make_left_column(w: u32, h: u32, p: &mut [PixelRect], left: i32, mut top: i32, bottom: i32) -> i32 {
    let right = add_u(left, w);
    for r in p.iter_mut() {
        r.left = left;
        r.right = right;
        r.top = top;
        top = add_u(top, h);
        r.bottom = top;
    }
    /* assign remaining pixels to last InfoBox */
    let n = p.len();
    p[n - 1].bottom = bottom;
    right
}

/// `MakeRightColumn`
fn make_right_column(w: u32, h: u32, p: &mut [PixelRect], right: i32, top: i32, bottom: i32) -> i32 {
    let left = sub_u(right, w);
    make_left_column(w, h, p, left, top, bottom);
    left
}

/// `InfoBoxLayout::Calculate`; `geometry` ist der rohe Wert (uint8_t) wie in C++.
pub fn calculate(mut rc: PixelRect, geometry: u8) -> Layout {
    use Geometry as G;
    let sw = rc.right.wrapping_sub(rc.left) as u32;
    let sh = rc.bottom.wrapping_sub(rc.top) as u32;

    let geometry = validate_geometry(geometry, sw, sh);
    let landscape = sw > sh;
    let count = u32::from(GEOMETRY_COUNTS[geometry as usize]);
    let (mut w, h) = calc_info_box_sizes(sw, sh, geometry, count);

    let mut l = Layout {
        geometry,
        landscape,
        control_width: w,
        control_height: h,
        count,
        positions: [PixelRect::default(); MAX_CONTENTS],
        vario: PixelRect::default(),
        remaining: PixelRect::default(),
    };
    l.clear_vario();

    let mut right = rc.right as u32 as i32;
    let pos = &mut l.positions;

    match geometry {
        G::Split8 | G::ObsoleteSplit8 => {
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..4], rc.left, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[4..8], rc.right, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, rc.right, rc.top);
                rc.bottom = make_bottom_row(w, h, &mut pos[4..8], rc.left, rc.right, rc.bottom);
            }
        }
        G::Split10 => {
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..5], rc.left, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[5..10], rc.right, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..5], rc.left, rc.right, rc.top);
                rc.bottom = make_bottom_row(w, h, &mut pos[5..10], rc.left, rc.right, rc.bottom);
            }
        }
        G::Bottom8Vario | G::BottomRight8 | G::ObsoleteBottomRight8 => {
            if geometry == G::Bottom8Vario {
                l.vario.left = sub_u(rc.right, w);
                l.vario.right = rc.right;
                l.vario.top = sub_u(rc.bottom, h.wrapping_mul(2));
                l.vario.bottom = rc.bottom;
                right = l.vario.left;
            }
            if landscape {
                rc.right = make_right_column(w, h, &mut pos[4..8], rc.right, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[0..4], rc.right, rc.top, rc.bottom);
            } else {
                rc.bottom = make_bottom_row(w, h, &mut pos[4..8], rc.left, right, rc.bottom);
                rc.bottom = make_bottom_row(w, h, &mut pos[0..4], rc.left, right, rc.bottom);
            }
        }
        G::Top8Vario | G::TopLeft8 | G::ObsoleteTopLeft8 => {
            if geometry == G::Top8Vario {
                l.vario.left = sub_u(rc.right, w);
                l.vario.right = rc.right;
                l.vario.top = rc.top;
                l.vario.bottom = add_u(rc.top, h.wrapping_mul(2));
                right = l.vario.left;
            }
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..4], rc.left, rc.top, rc.bottom);
                rc.left = make_left_column(w, h, &mut pos[4..8], rc.left, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, right, rc.top);
                rc.top = make_top_row(w, h, &mut pos[4..8], rc.left, right, rc.top);
            }
        }
        G::Left6Right3Vario => {
            l.vario.left = sub_u(rc.right, w);
            l.vario.right = rc.right;
            l.vario.top = 0;
            l.vario.bottom = add_u(l.vario.top, h.wrapping_mul(3));

            rc.left = make_left_column(w, h, &mut pos[0..6], rc.left, rc.top, rc.bottom);
            rc.right = make_right_column(w, h, &mut pos[6..9], rc.right, add_u(rc.top, h.wrapping_mul(3)), rc.bottom);
        }
        G::Left12Right3Vario => {
            l.vario.left = sub_u(rc.right, w);
            l.vario.right = rc.right;
            l.vario.top = 0;
            l.vario.bottom = add_u(l.vario.top, h.wrapping_mul(3));

            rc.right = make_right_column(w, h, &mut pos[6..9], rc.right, add_u(rc.top, h.wrapping_mul(3)), rc.bottom);

            w = (f64::from(h) * 1.1) as u32;
            rc.left = make_left_column(w, h, &mut pos[0..6], rc.left, rc.top, rc.bottom);
            rc.left = make_left_column(w, h, &mut pos[9..15], rc.left, rc.top, rc.bottom);
        }
        G::Top8VarioBottom5 => {
            l.vario.left = sub_u(rc.right, w);
            l.vario.right = rc.right;
            l.vario.top = rc.top;
            l.vario.bottom = add_u(rc.top, h.wrapping_mul(2));

            right = l.vario.left;
            rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[4..8], rc.left, right, rc.top);
            rc.bottom = make_bottom_row(w, h, &mut pos[8..13], rc.left, rc.right, rc.bottom);
        }
        G::Top8VarioBottom10 => {
            l.vario.left = sub_u(rc.right, w);
            l.vario.right = rc.right;
            l.vario.top = rc.top;
            l.vario.bottom = add_u(rc.top, h.wrapping_mul(2));

            right = l.vario.left;
            rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[4..8], rc.left, right, rc.top);
            rc.bottom = make_bottom_row(w, h, &mut pos[8..13], rc.left, rc.right, rc.bottom);
            rc.bottom = make_bottom_row(w, h, &mut pos[13..18], rc.left, rc.right, rc.bottom);
        }
        G::Top12Vario => {
            l.vario.left = sub_u(rc.right, w.wrapping_mul(3) / 2);
            l.vario.right = rc.right;
            l.vario.top = rc.top;
            l.vario.bottom = add_u(rc.top, h.wrapping_mul(4));

            right = l.vario.left;
            rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[4..8], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[8..12], rc.left, right, rc.top);
        }
        G::Top16Vario => {
            l.vario.left = sub_u(rc.right, w.wrapping_mul(3) / 2);
            l.vario.right = rc.right;
            l.vario.top = rc.top;
            l.vario.bottom = add_u(rc.top, h.wrapping_mul(4));

            right = l.vario.left;
            rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[4..8], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[8..12], rc.left, right, rc.top);
            rc.top = make_top_row(w, h, &mut pos[12..16], rc.left, right, rc.top);
        }
        G::BottomRight12 | G::ObsoleteBottomRight12 => {
            if landscape {
                rc.right = make_right_column(w, h, &mut pos[6..12], rc.right, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[0..6], rc.right, rc.top, rc.bottom);
            } else {
                rc.bottom = make_bottom_row(w, h, &mut pos[6..12], rc.left, rc.right, rc.bottom);
                rc.bottom = make_bottom_row(w, h, &mut pos[0..6], rc.left, rc.right, rc.bottom);
            }
        }
        G::BottomRight10 => {
            if landscape {
                rc.right = make_right_column(w, h, &mut pos[5..10], rc.right, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[0..5], rc.right, rc.top, rc.bottom);
            } else {
                rc.bottom = make_bottom_row(w, h, &mut pos[5..10], rc.left, rc.right, rc.bottom);
                rc.bottom = make_bottom_row(w, h, &mut pos[0..5], rc.left, rc.right, rc.bottom);
            }
        }
        G::TopLeft10 => {
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..5], rc.left, rc.top, rc.bottom);
                rc.left = make_left_column(w, h, &mut pos[5..10], rc.left, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..5], rc.left, rc.right, rc.top);
                rc.top = make_top_row(w, h, &mut pos[5..10], rc.left, rc.right, rc.top);
            }
        }
        G::TopLeft12 => {
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..6], rc.left, rc.top, rc.bottom);
                rc.left = make_left_column(w, h, &mut pos[6..12], rc.left, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..6], rc.left, rc.right, rc.top);
                rc.top = make_top_row(w, h, &mut pos[6..12], rc.left, rc.right, rc.top);
            }
        }
        G::Split3x4 | G::Split3x5 | G::Split3x6 => {
            let n = match geometry {
                G::Split3x4 => 4,
                G::Split3x5 => 5,
                _ => 6,
            };
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..n], rc.left, rc.top, rc.bottom);
                rc.left = make_left_column(w, h, &mut pos[n..2 * n], rc.left, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[2 * n..3 * n], rc.right, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..n], rc.left, rc.right, rc.top);
                rc.top = make_top_row(w, h, &mut pos[n..2 * n], rc.left, rc.right, rc.top);
                rc.bottom = make_bottom_row(w, h, &mut pos[2 * n..3 * n], rc.left, rc.right, rc.bottom);
            }
        }
        G::Right16 => {
            rc.right = make_right_column(w, h, &mut pos[8..16], rc.right, rc.top, rc.bottom);
            rc.right = make_right_column(w, h, &mut pos[0..8], rc.right, rc.top, rc.bottom);
        }
        G::Right24 => {
            if landscape {
                rc.right = make_right_column(w, h, &mut pos[16..24], rc.right, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[8..16], rc.right, rc.top, rc.bottom);
                rc.right = make_right_column(w, h, &mut pos[0..8], rc.right, rc.top, rc.bottom);
            } else {
                rc.bottom = make_bottom_row(w, h, &mut pos[16..24], rc.left, rc.right, rc.bottom);
                rc.bottom = make_bottom_row(w, h, &mut pos[8..16], rc.left, rc.right, rc.bottom);
                rc.bottom = make_bottom_row(w, h, &mut pos[0..8], rc.left, rc.right, rc.bottom);
            }
        }
        G::Right9Vario => {
            l.vario.left = sub_u(rc.right, w);
            l.vario.right = rc.right;
            l.vario.top = 0;
            l.vario.bottom = add_u(l.vario.top, h.wrapping_mul(3));

            rc.right = make_right_column(w, h, &mut pos[6..9], rc.right, add_u(rc.top, h.wrapping_mul(3)), rc.bottom);
            rc.right = make_right_column(w, h, &mut pos[0..6], rc.right, rc.top, rc.bottom);
        }
        G::Right5 => {
            rc.right = make_right_column(w, h, &mut pos[0..5], rc.right, rc.top, rc.bottom);
        }
        G::TopLeft4 | G::ObsoleteTopLeft4 => {
            if landscape {
                rc.left = make_left_column(w, h, &mut pos[0..4], rc.left, rc.top, rc.bottom);
            } else {
                rc.top = make_top_row(w, h, &mut pos[0..4], rc.left, rc.right, rc.top);
            }
        }
        G::BottomRight4 | G::ObsoleteBottomRight4 => {
            if landscape {
                rc.right = make_right_column(w, h, &mut pos[0..4], rc.right, rc.top, rc.bottom);
            } else {
                rc.bottom = make_bottom_row(w, h, &mut pos[0..4], rc.left, rc.right, rc.bottom);
            }
        }
    }

    l.control_width = w;
    l.remaining = rc;
    l
}

/// `ValidateGeometry` (statisch in C++)
fn validate_geometry(geometry: u8, sw: u32, sh: u32) -> Geometry {
    use Geometry as G;
    let geometry = G::from_u8(geometry).unwrap_or(G::Split8);
    if sw > sh {
        /* landscape */
        match geometry {
            G::Bottom8Vario => G::Right9Vario,
            G::Top8Vario => G::Left6Right3Vario,
            G::Top8VarioBottom5 | G::Top8VarioBottom10 | G::Top12Vario | G::Top16Vario => G::Left12Right3Vario,
            g => g,
        }
    } else {
        /* portrait and square */
        match geometry {
            G::Right9Vario => G::Bottom8Vario,
            G::Right16 => G::BottomRight12,
            G::Left6Right3Vario | G::Left12Right3Vario => G::Bottom8Vario,
            g => g,
        }
    }
}

/// `CalculateInfoBoxRowHeight`
fn row_height(screen_height: u32, control_width: u32) -> u32 {
    clamp(
        (f64::from(screen_height) / CONTROLHEIGHTRATIO) as u32,
        control_width.wrapping_mul(5) / 7,
        control_width,
    )
}

/// `CalculateInfoBoxColumnWidth`
fn column_width(screen_width: u32, control_height: u32) -> u32 {
    clamp(
        (f64::from(screen_width) / CONTROLHEIGHTRATIO * 1.3) as u32,
        control_height,
        control_height.wrapping_mul(7) / 5,
    )
}

/// `std::clamp` (libc++: `v < lo ? lo : hi < v ? hi : v`)
fn clamp(v: u32, lo: u32, hi: u32) -> u32 {
    if v < lo {
        lo
    } else if hi < v {
        hi
    } else {
        v
    }
}

/// `CalcInfoBoxSizes` (statisch in C++): liefert (Breite, Höhe)
fn calc_info_box_sizes(sw: u32, sh: u32, geometry: Geometry, count: u32) -> (u32, u32) {
    use Geometry as G;
    let landscape = sw > sh;
    let (w, h);
    match geometry {
        G::Split8 | G::Split10 | G::BottomRight8 | G::BottomRight12 | G::BottomRight10 | G::TopLeft8 | G::TopLeft12 | G::TopLeft10 => {
            if landscape {
                h = 2u32.wrapping_mul(sh) / count;
                w = column_width(sw, h);
            } else {
                w = 2u32.wrapping_mul(sw) / count;
                h = row_height(sh, w);
            }
        }
        G::Split3x4 | G::Split3x5 | G::Split3x6 => {
            if landscape {
                h = 3u32.wrapping_mul(sh) / count;
                w = column_width(sw, h);
            } else {
                w = 3u32.wrapping_mul(sw) / count;
                h = row_height(sh, w);
            }
        }
        G::TopLeft4 | G::BottomRight4 => {
            if landscape {
                h = sh / count;
                w = column_width(sw, h);
            } else {
                w = sw / count;
                h = row_height(sh, w);
            }
        }
        G::Bottom8Vario | G::Top8Vario => {
            w = 2u32.wrapping_mul(sw) / (count + 2);
            h = row_height(sh, w);
        }
        G::Top8VarioBottom5 | G::Top8VarioBottom10 => {
            w = sw / 5;
            h = (f64::from(w) * 0.9) as u32;
        }
        G::Top12Vario | G::Top16Vario => {
            w = 2u32.wrapping_mul(sw) / 11;
            h = row_height(sh, w);
        }
        G::Right9Vario | G::Left6Right3Vario => {
            h = sh / 6;
            w = (f64::from(h) * 1.44) as u32;
        }
        G::Left12Right3Vario => {
            h = sh / 6;
            w = (f64::from(h) * 1.35) as u32;
        }
        G::Right5 => {
            w = sw / 5;
            h = sh / 5;
        }
        G::Right16 => {
            h = sh / 8;
            w = (f64::from(h) * 1.44) as u32;
        }
        G::Right24 => {
            if landscape {
                h = sh / 8;
                w = (f64::from(h) * 1.44) as u32;
            } else {
                w = 3u32.wrapping_mul(sw) / count;
                h = row_height(sh, w);
            }
        }
        G::ObsoleteSplit8
        | G::ObsoleteTopLeft8
        | G::ObsoleteTopLeft4
        | G::ObsoleteBottomRight8
        | G::ObsoleteBottomRight4
        | G::ObsoleteBottomRight12 => unreachable!("gcc_unreachable: obsolete Geometrie"),
    }
    (w, h)
}

/// `InfoBoxLayout::GetBorder`; `geometry` roher Wert, ausserhalb 0..=30 liefert C++ 0 (kein case).
#[allow(clippy::manual_is_multiple_of)] // 1:1 wie `i % N` in C++
pub fn get_border(geometry: u8, landscape: bool, i: u32) -> i32 {
    use Geometry as G;
    let mut border = 0;
    let Some(g) = G::from_u8(geometry) else {
        return 0;
    };
    match g {
        G::Split8 => {
            if landscape {
                if i != 3 && i != 7 {
                    border |= BORDER_BOTTOM;
                }
                border |= if i < 4 { BORDER_RIGHT } else { BORDER_LEFT };
            } else {
                border |= if i < 4 { BORDER_BOTTOM } else { BORDER_TOP };
                if i != 3 && i != 7 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::Split3x4 => {
            if landscape {
                if i != 3 && i != 7 && i != 11 {
                    border |= BORDER_BOTTOM;
                }
                border |= if i < 8 { BORDER_RIGHT } else { BORDER_LEFT };
            } else {
                border |= if i < 8 { BORDER_BOTTOM } else { BORDER_TOP };
                if i != 3 && i != 7 && i != 11 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::Split3x5 => {
            if landscape {
                if i != 4 && i != 9 && i != 14 {
                    border |= BORDER_BOTTOM;
                }
                border |= if i < 10 { BORDER_RIGHT } else { BORDER_LEFT };
            } else {
                border |= if i < 10 { BORDER_BOTTOM } else { BORDER_TOP };
                if i != 4 && i != 9 && i != 14 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::Split3x6 => {
            if landscape {
                if i != 5 && i != 11 && i != 17 {
                    border |= BORDER_BOTTOM;
                }
                border |= if i < 12 { BORDER_RIGHT } else { BORDER_LEFT };
            } else {
                border |= if i < 12 { BORDER_BOTTOM } else { BORDER_TOP };
                if i != 5 && i != 11 && i != 17 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::Split10 => {
            if landscape {
                if i != 4 && i != 9 {
                    border |= BORDER_BOTTOM;
                }
                border |= if i < 5 { BORDER_RIGHT } else { BORDER_LEFT };
            } else {
                border |= if i < 5 { BORDER_BOTTOM } else { BORDER_TOP };
                if i != 4 && i != 9 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::BottomRight4 | G::BottomRight8 => {
            if landscape {
                if i != 3 && i != 7 {
                    border |= BORDER_BOTTOM;
                }
                border |= BORDER_LEFT;
            } else {
                border |= BORDER_TOP;
                if i != 3 && i != 7 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::BottomRight10 => {
            if landscape {
                if i % 5 != 0 {
                    border |= BORDER_TOP;
                }
                border |= BORDER_LEFT;
            } else {
                border |= BORDER_TOP;
                if i != 4 && i != 9 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::BottomRight12 => {
            if landscape {
                if i % 6 != 0 {
                    border |= BORDER_TOP;
                }
                border |= BORDER_LEFT;
            } else {
                border |= BORDER_TOP;
                if i != 5 && i != 11 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::TopLeft10 => {
            if landscape {
                if i % 5 != 0 {
                    border |= BORDER_TOP;
                }
                border |= BORDER_RIGHT;
            } else {
                border |= BORDER_BOTTOM;
                if i != 4 && i != 9 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::TopLeft12 => {
            if landscape {
                if i % 6 != 0 {
                    border |= BORDER_TOP;
                }
                border |= BORDER_RIGHT;
            } else {
                border |= BORDER_BOTTOM;
                if i != 5 && i != 11 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::TopLeft8 | G::TopLeft4 => {
            if landscape {
                if i != 3 && i != 7 {
                    border |= BORDER_BOTTOM;
                }
                border |= BORDER_RIGHT;
            } else {
                border |= BORDER_BOTTOM;
                if i != 3 && i != 7 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::Bottom8Vario => border |= BORDER_TOP | BORDER_RIGHT,
        G::Top8Vario | G::Top12Vario | G::Top16Vario => border |= BORDER_BOTTOM | BORDER_RIGHT,
        G::Top8VarioBottom5 | G::Top8VarioBottom10 => {
            if !(i == 0 || i == 4) {
                border |= BORDER_LEFT;
            }
            border |= if i < 8 { BORDER_TOP } else { BORDER_BOTTOM };
        }
        G::Left6Right3Vario => {
            if i != 0 {
                border |= BORDER_TOP;
            }
            border |= if i < 6 { BORDER_RIGHT } else { BORDER_LEFT };
        }
        G::Left12Right3Vario => {
            if !(i == 0 || i == 9) {
                border |= BORDER_TOP;
            }
            border |= if i < 12 { BORDER_RIGHT } else { BORDER_LEFT };
        }
        G::Right9Vario => {
            if i != 0 {
                border |= BORDER_TOP;
            }
            if i < 6 {
                border |= BORDER_LEFT | BORDER_RIGHT;
            }
        }
        G::Right5 => {
            border |= BORDER_LEFT;
            if i != 0 {
                border |= BORDER_TOP;
            }
        }
        G::Right16 => {
            if i % 8 != 0 {
                border |= BORDER_TOP;
            }
            border |= BORDER_LEFT;
        }
        G::Right24 => {
            if landscape {
                if i % 8 != 0 {
                    border |= BORDER_TOP;
                }
                border |= BORDER_LEFT;
            } else {
                border |= BORDER_TOP;
                if i != 7 && i != 15 && i != 23 {
                    border |= BORDER_RIGHT;
                }
            }
        }
        G::ObsoleteSplit8
        | G::ObsoleteTopLeft8
        | G::ObsoleteTopLeft4
        | G::ObsoleteBottomRight8
        | G::ObsoleteBottomRight4
        | G::ObsoleteBottomRight12 => unreachable!("gcc_unreachable: obsolete Geometrie"),
    }
    border
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_hat_24_plaetze() {
        let l = calculate(PixelRect::new(0, 0, 800, 480), 0);
        assert_eq!(l.positions.len(), 24);
        assert_eq!(MAX_CONTENTS, 24);
    }

    #[test]
    fn split8_quer_800x480() {
        let l = calculate(PixelRect::new(0, 0, 800, 480), 0);
        assert!(l.landscape);
        assert_eq!(l.count, 8);
        assert_eq!((l.control_width, l.control_height), (140, 120));
        assert_eq!(l.positions[0], PixelRect::new(0, 0, 140, 120));
        assert_eq!(l.positions[3], PixelRect::new(0, 360, 140, 480));
        assert_eq!(l.positions[4], PixelRect::new(660, 0, 800, 120));
        assert_eq!(l.remaining, PixelRect::new(140, 0, 660, 480));
        assert!(!l.has_vario());
    }

    #[test]
    fn vario_wird_umgebogen() {
        /* quer: BOTTOM_8_VARIO -> RIGHT_9_VARIO, hoch: RIGHT_9_VARIO -> BOTTOM_8_VARIO */
        assert_eq!(calculate(PixelRect::new(0, 0, 800, 480), 13).geometry, Geometry::Right9Vario);
        assert_eq!(calculate(PixelRect::new(0, 0, 480, 800), 6).geometry, Geometry::Bottom8Vario);
        /* quadratisch zaehlt als hoch */
        assert_eq!(calculate(PixelRect::new(0, 0, 500, 500), 6).geometry, Geometry::Bottom8Vario);
        /* Wert ausserhalb der Aufzaehlung -> SPLIT_8 */
        assert_eq!(calculate(PixelRect::new(0, 0, 800, 480), 31).geometry, Geometry::Split8);
    }

    #[test]
    fn border_ausserhalb_ist_null() {
        assert_eq!(get_border(31, true, 0), 0);
        assert_eq!(get_border(0, true, 0), BORDER_BOTTOM | BORDER_RIGHT);
        assert_eq!(get_border(0, false, 7), BORDER_TOP);
    }

    #[test]
    fn clamp_wie_libcpp_bei_vertauschten_grenzen() {
        /* lo > hi: erst die untere Grenze pruefen (libc++: v < lo ? lo : hi < v ? hi : v) */
        assert_eq!(clamp(5, 10, 3), 10);
        assert_eq!(clamp(12, 10, 3), 3);
        assert_eq!(clamp(10, 10, 3), 3);
    }
}
