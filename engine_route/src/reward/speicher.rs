// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w11 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Zwischenspeicher fertiger Teilstrecken. Schluessel: gerasterte Start-/Zielknoten, Starthoehe in Stufen, Stunde des
// Uhr-Versatzes. Aendern sich die Randbedingungen (Parameter oder Gebiet), wird geleert. Die Felder kann der
// Speicher nicht vergleichen: wechselt ein Feld, muss der Aufrufer `leeren()` rufen.

use std::collections::HashMap;

use super::felder::Felder;
use super::parameter::{Aufgabe, Parameter, PlanerFehler};
use super::planer::{Abbruch, Ergebnis, plane};

type Schluessel = (i32, i32, i64, i32, i32, i64);

#[derive(Default)]
pub struct Zwischenspeicher {
    rand: Option<String>,
    karte: HashMap<Schluessel, Ergebnis>,
    pub treffer: usize,
    pub fehlgriffe: usize,
}

impl Zwischenspeicher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn leeren(&mut self) {
        self.karte.clear();
    }

    pub fn len(&self) -> usize {
        self.karte.len()
    }

    pub fn is_empty(&self) -> bool {
        self.karte.is_empty()
    }

    /// Wie `plane`, aber mit Zwischenspeicher. Abgebrochene Laeufe (Knotengrenze/Marke) werden nicht gespeichert.
    pub fn plane(
        &mut self,
        p: &Parameter,
        a: &Aufgabe,
        felder: &Felder<'_>,
        marke: Option<&dyn Fn() -> bool>,
    ) -> Result<Ergebnis, PlanerFehler> {
        p.pruefe(a)?;
        let rand = format!("{:?}|{:?}", p, a.gebiet);
        if self.rand.as_deref() != Some(rand.as_str()) {
            self.karte.clear();
            self.rand = Some(rand);
        }
        let k = (
            a.start.0,
            a.start.1,
            (a.start_hoehe_m / p.hoehenstufe_m + 1e-9).floor() as i64,
            a.ziel.0,
            a.ziel.1,
            (p.uhr_versatz_s / 3600.0).floor() as i64,
        );
        if let Some(e) = self.karte.get(&k) {
            self.treffer += 1;
            return Ok(e.clone());
        }
        self.fehlgriffe += 1;
        let e = plane(p, a, felder, marke)?;
        if e.abbruch == Abbruch::Keiner {
            self.karte.insert(k, e.clone());
        }
        Ok(e)
    }
}
