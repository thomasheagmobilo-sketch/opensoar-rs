// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// mapsearch.c (nur der außerhalb von SHAPELIB_DISABLED übersetzte Teil)
use crate::mapprimitive::{PointObj, RectObj};

pub const MS_TRUE: i32 = 1;
pub const MS_FALSE: i32 = 0;

/// msRectOverlap
pub fn ms_rect_overlap(a: &RectObj, b: &RectObj) -> i32 {
    if a.minx > b.maxx {
        return MS_FALSE;
    }
    if a.maxx < b.minx {
        return MS_FALSE;
    }
    if a.miny > b.maxy {
        return MS_FALSE;
    }
    if a.maxy < b.miny {
        return MS_FALSE;
    }
    MS_TRUE
}

/// msRectIntersect (verändert a)
pub fn ms_rect_intersect(a: &mut RectObj, b: &RectObj) -> i32 {
    if a.maxx > b.maxx {
        a.maxx = b.maxx;
    }
    if a.minx < b.minx {
        a.minx = b.minx;
    }
    if a.maxy > b.maxy {
        a.maxy = b.maxy;
    }
    if a.miny < b.miny {
        a.miny = b.miny;
    }
    if a.maxx < a.minx || b.maxx < b.minx { MS_FALSE } else { MS_TRUE }
}

/// msRectContained
pub fn ms_rect_contained(a: &RectObj, b: &RectObj) -> i32 {
    if a.minx >= b.minx && a.maxx <= b.maxx && a.miny >= b.miny && a.maxy <= b.maxy {
        return MS_TRUE;
    }
    MS_FALSE
}

/// msPointInRect
pub fn ms_point_in_rect(p: &PointObj, rect: &RectObj) -> i32 {
    if p.x < rect.minx {
        return MS_FALSE;
    }
    if p.x > rect.maxx {
        return MS_FALSE;
    }
    if p.y < rect.miny {
        return MS_FALSE;
    }
    if p.y > rect.maxy {
        return MS_FALSE;
    }
    MS_TRUE
}
