// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// mapprimitive.c / mapprimitive.h (Teil außerhalb von SHAPELIB_DISABLED): rectObj, pointObj, lineObj, shapeObj.

pub const MS_SHAPE_POINT: i32 = 0;
pub const MS_SHAPE_LINE: i32 = 1;
pub const MS_SHAPE_POLYGON: i32 = 2;
pub const MS_SHAPE_NULL: i32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectObj {
    pub minx: f64,
    pub miny: f64,
    pub maxx: f64,
    pub maxy: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointObj {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub m: f64,
}

#[derive(Clone, Debug, Default)]
pub struct LineObj {
    pub point: Vec<PointObj>,
}

impl LineObj {
    pub fn numpoints(&self) -> i32 {
        self.point.len() as i32
    }
}

#[derive(Clone, Debug)]
pub struct ShapeObj {
    pub line: Vec<LineObj>,
    pub bounds: RectObj,
    pub type_: i32,
    pub index: i32,
}

impl ShapeObj {
    pub fn numlines(&self) -> i32 {
        self.line.len() as i32
    }
}

/// msInitShape
pub fn ms_init_shape() -> ShapeObj {
    ShapeObj {
        line: Vec::new(),
        type_: MS_SHAPE_NULL,
        bounds: RectObj { minx: -1.0, miny: -1.0, maxx: -1.0, maxy: -1.0 },
        index: -1,
    }
}

/// msFreeShape (setzt zurück)
pub fn ms_free_shape(shape: &mut ShapeObj) {
    *shape = ms_init_shape();
}
