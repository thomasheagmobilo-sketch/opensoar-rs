// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/XShape.cpp (nicht-OpenGL-Fassung: Punkte als GeoPoint; OpenGL-Umrechnung als eigene Funktion)
use crate::convert::import_rect;
use crate::mapprimitive::{
    PointObj, ShapeObj, MS_SHAPE_LINE, MS_SHAPE_POINT, MS_SHAPE_POLYGON,
};
use crate::utf8::{strip_left, validate_utf8};
use crate::xshape_point::{ShapePoint, ShapeScalar};
use geo_core::geo_bounds::GeoBounds;
use geo_core::GeoPoint;
use math_core::Angle;

pub const MAX_LINES: usize = 32;

pub struct XShape {
    bounds: GeoBounds,
    type_: u8,
    num_lines: u8,
    lines: [u16; MAX_LINES],
    points: Vec<GeoPoint>,
    label: Option<Vec<u8>>,
}

/// ImportLabel; None entspricht nullptr
fn import_label(src: Option<&[u8]>) -> Option<Vec<u8>> {
    let src = src?;
    let src = strip_left(src);
    if src == b"RAILWAY STATION" || src == b"RAILROAD STATION" || src == b"UNK" {
        return None;
    }
    if !validate_utf8(src) {
        return None;
    }
    Some(src.to_vec())
}

fn get_min_points_for_shape_type(t: i32) -> i32 {
    match t {
        MS_SHAPE_POINT => 1,
        MS_SHAPE_LINE => 2,
        MS_SHAPE_POLYGON => 3,
        _ => -1,
    }
}

/// ToGeoPoint(pointObj)
pub fn to_geo_point(src: &PointObj) -> GeoPoint {
    GeoPoint::new(Angle::degrees(src.x), Angle::degrees(src.y))
}

impl XShape {
    /// XShape::XShape; Err entspricht der geworfenen Ausnahme
    pub fn new(shape: &ShapeObj, _file_center: &GeoPoint, label: Option<&[u8]>) -> Result<XShape, String> {
        let label = import_label(label);
        let bounds = import_rect(&shape.bounds);
        if !bounds.check() {
            return Err("Malformed shape bounds".to_string());
        }
        let mut x = XShape {
            bounds,
            type_: shape.type_ as u8,
            num_lines: 0,
            lines: [0; MAX_LINES],
            points: Vec::new(),
            label,
        };
        let min_points = get_min_points_for_shape_type(shape.type_);
        if min_points < 0 {
            return Ok(x);
        }
        let numlines = shape.line.len();
        let input_lines = std::cmp::min(numlines, MAX_LINES);
        let mut num_points: usize = 0;
        for l in 0..input_lines {
            let np = shape.line[l].point.len() as i32;
            if np < min_points {
                continue;
            }
            x.lines[x.num_lines as usize] = std::cmp::min(np, 16384) as u16;
            num_points += x.lines[x.num_lines as usize] as usize;
            x.num_lines += 1;
        }
        x.points = Vec::with_capacity(num_points);
        for l in 0..x.num_lines as usize {
            let n = x.lines[l] as usize;
            for p in &shape.line[l].point[..n] {
                x.points.push(to_geo_point(p));
            }
        }
        Ok(x)
    }

    pub fn get_bounds(&self) -> &GeoBounds {
        &self.bounds
    }
    /// get_type
    pub fn get_type(&self) -> i32 {
        self.type_ as i32
    }
    pub fn get_lines(&self) -> &[u16] {
        &self.lines[..self.num_lines as usize]
    }
    pub fn get_points(&self) -> &[GeoPoint] {
        &self.points
    }
    /// GetLabel; None = nullptr
    pub fn get_label(&self) -> Option<&[u8]> {
        self.label.as_deref()
    }
}
