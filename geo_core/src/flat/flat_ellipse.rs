// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use math_core::Angle;
use super::{FlatLine, FlatPoint};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatEllipse {
    pub f1: FlatPoint,
    pub f2: FlatPoint,
    pub ap: FlatPoint,
    pub p: FlatPoint,
    pub a: f64,
    pub b: f64,
    pub theta: Angle,
    pub theta_initial: Angle,
}

impl FlatEllipse {
    pub fn new(f1: FlatPoint, f2: FlatPoint, ap: FlatPoint) -> Self {
        let f12 = FlatLine::new(f1, f2);
        let p = f12.get_middle();
        let theta = f12.get_angle();
        let csq = f12.get_squared_distance();
        let mut a = f1.distance(ap) + f2.distance(ap);
        let mut b = (a * a - csq).sqrt() / 2.0;
        a /= 2.0;

        let mut op = ap - p;
        op.rotate(-theta);
        let theta_initial = Angle::from_xy(op.x * b, op.y * a).as_delta();

        Self { f1, f2, ap, p, a, b, theta, theta_initial }
    }

    pub fn parametric(&self, t: f64) -> FlatPoint {
        let at = (Angle::full_circle() * t + self.theta_initial).as_delta();
        let (sat, cat) = at.sin_cos();
        let mut res = FlatPoint::new(self.a * cat, self.b * sat);
        res.rotate(self.theta);
        res += self.p;
        res
    }

    fn intersect(&self, line: &FlatLine) -> Option<(FlatPoint, FlatPoint)> {
        let er = self.a / self.b;
        let ier = self.b / self.a;
        let mut s_line = *line - self.p;
        s_line.rotate(self.theta.reciprocal());
        s_line.multiply_y(er);

        s_line.intersect_origin_circle(self.a).map(|(mut p1, mut p2)| {
            p1.multiply_y(ier);
            p1.rotate(self.theta);
            p1 += self.p;
            p2.multiply_y(ier);
            p2.rotate(self.theta);
            p2 += self.p;
            (p1, p2)
        })
    }

    pub fn intersect_extended(&self, pe: FlatPoint) -> Option<(FlatPoint, FlatPoint)> {
        let l_f1p = FlatLine::new(self.f1, pe);
        let l_pf2 = FlatLine::new(pe, self.f2);
        let ang = l_f1p.get_angle();
        let d = l_pf2.distance() + if self.a < self.b { self.b } else { self.a };
        let (san, can) = ang.sin_cos();
        let e_l = FlatLine::new(pe, FlatPoint::new(pe.x + d * can, pe.y + d * san));
        self.intersect(&e_l)
    }
}
