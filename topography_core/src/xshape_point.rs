// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Topography/XShapePoint.hpp (ShapePoint = FloatPoint2D, ShapeScalar = float)
// Nur im OpenGL-Zweig der App benutzt; hier als Typ für die Umrechnung bereitgestellt.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ShapePoint {
    pub x: f32,
    pub y: f32,
}

pub type ShapeScalar = f32;
