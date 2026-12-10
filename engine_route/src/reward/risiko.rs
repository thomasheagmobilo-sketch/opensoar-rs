// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w15 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Risikozuschlag (Perkolationsgedanke): Knotengrad = Zahl der Steigfelder im Reichweitenkreis. Formeln und Quelle: `parameter::Risiko`.
// Je Knoten wird einmal die sortierte Liste der Abstaende zu allen anderen Steigknoten angelegt (faul); der Grad bei Hoehe h ist dann
// die Zahl der Abstaende <= Reichweite (eine binaere Suche).

use std::cell::RefCell;

use super::felder::{Felder, Punkt};
use super::parameter::{Aufgabe, Parameter};

pub(crate) struct Grad<'a> {
    p: &'a Parameter,
    a: &'a Aufgabe,
    f: &'a Felder<'a>,
    tab: RefCell<Vec<Option<Vec<f64>>>>,
}

impl<'a> Grad<'a> {
    pub(crate) fn neu(p: &'a Parameter, a: &'a Aufgabe, f: &'a Felder<'a>) -> Self {
        let n = (a.gebiet.nx * a.gebiet.ny).max(0) as usize;
        Grad { p, a, f, tab: RefCell::new(vec![None; n]) }
    }

    pub(crate) fn aktiv(&self) -> bool {
        self.p.risiko.gewicht_s > 0.0
    }

    fn pt(&self, ix: i32, iy: i32) -> Punkt {
        Punkt { x: f64::from(ix) * self.p.gitter_m, y: f64::from(iy) * self.p.gitter_m }
    }

    /// Nutzbares Steigen an einem Knoten (Momentaufnahme zur Zeit 0).
    fn lift(&self, ix: i32, iy: i32) -> bool {
        let Some(rw) = self.f.reward else { return false };
        let o = self.pt(ix, iy);
        let t = self.p.uhr_versatz_s;
        let mut r = rw.steigrate(o, t);
        if let Some(c) = self.f.vertrauen {
            r *= c.vertrauen(o, t).clamp(0.0, 1.0);
        }
        r.is_finite() && r >= self.p.min_steigrate_ms
    }

    fn abstaende(&self, ix: i32, iy: i32) -> Vec<f64> {
        let mut v = Vec::new();
        for jy in 0..self.a.gebiet.ny {
            for jx in 0..self.a.gebiet.nx {
                if (jx, jy) != (ix, iy) && self.lift(jx, jy) {
                    v.push(f64::from(jx - ix).hypot(f64::from(jy - iy)) * self.p.gitter_m);
                }
            }
        }
        v.sort_by(f64::total_cmp);
        v
    }

    /// Knotengrad an Knoten (ix, iy) bei Hoehe `h_m` (m MSL).
    pub(crate) fn grad(&self, ix: i32, iy: i32, h_m: f64) -> usize {
        let boden = self.f.gelaende.map_or(0.0, |g| g.hoehe(self.pt(ix, iy)));
        let reichweite = (h_m - boden - self.p.aussenlande_reserve_m).max(0.0) * self.p.polare.gleitzahl / self.p.polare.sinkfaktor;
        let i = (iy * self.a.gebiet.nx + ix) as usize;
        let mut t = self.tab.borrow_mut();
        if t[i].is_none() {
            t[i] = Some(self.abstaende(ix, iy));
        }
        t[i].as_ref().map_or(0, |v| v.partition_point(|&d| d <= reichweite))
    }

    /// Zuschlag in Sekunden bei Ankunft an (ix, iy) mit Hoehe `h_m`; 0, wenn aus.
    pub(crate) fn zuschlag(&self, ix: i32, iy: i32, h_m: f64) -> f64 {
        if !self.aktiv() {
            return 0.0;
        }
        self.p.risiko.zuschlag(self.grad(ix, iy, h_m))
    }
}
