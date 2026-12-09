// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w11 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)

/// Gleitpolare: feste beste Gleitgeschwindigkeit `fahrt_ms` (Fluggeschwindigkeit) mit Gleitzahl `gleitzahl`.
/// Sinken = fahrt/gleitzahl, mal `sinkfaktor` (>= 1 = Sicherheitsaufschlag der Gleiteinstellung).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gleitpolare {
    pub gleitzahl: f64,
    pub fahrt_ms: f64,
    pub sinkfaktor: f64,
}

/// Konstanter Wind als Vektor (Richtung, in die er weht), m/s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    pub x_ms: f64,
    pub y_ms: f64,
}

/// Schaltbare Ausbaustufen. A = alles aus; B = `heuristik`; C = `dominanz` + `reserve`; D = `zeit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stufen {
    pub heuristik: bool,
    pub dominanz: bool,
    pub reserve: bool,
    pub zeit: bool,
}

impl Stufen {
    pub const A: Stufen = Stufen { heuristik: false, dominanz: false, reserve: false, zeit: false };
    pub const B: Stufen = Stufen { heuristik: true, ..Stufen::A };
    pub const C: Stufen = Stufen { heuristik: true, dominanz: true, reserve: true, zeit: false };
    pub const D: Stufen = Stufen { zeit: true, ..Stufen::C };
}

/// w13: Genauigkeitsschalter, einzeln zuschaltbar (Standard: alles aus = Verhalten wie w12).
/// - `exakt`: Label-Setting mit EXAKTEN Hoehen (f64) und Steigen "faul" (nur so viel, wie gebraucht, an der besten bisherigen
///   Steigstelle). Nur fuer zeitunabhaengige Felder (Stufe D nicht gesetzt); schliesst die Hoehenstufe als Rechengroesse aus.
/// - `direktkante`: zusaetzlich Gleitkante von jedem Knoten direkt zum Ziel (nur mit `exakt`).
/// - `delfin`: Verlust der Gleitkante sinkt um `clamp(Steigen_Kantenmitte / 5, 0, 0.8)` (nur mit `exakt`).
/// - `reserve_luftlinie`: Reserve = Luftlinie zum naechsten Landeplatz <= (Hoehe - Boden) * Gleitzahl statt Gitterweg (nur mit `exakt`).
/// - `zeit_exakt`: Stufe D fuehrt die Kosten in exakten Sekunden, nur der Knotenschluessel wird auf Zeitstufen gerundet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Genau {
    pub exakt: bool,
    pub direktkante: bool,
    pub delfin: bool,
    pub reserve_luftlinie: bool,
    pub zeit_exakt: bool,
}

/// Alle Parameter des Planers (Werte und Begruendung: berichte/w11.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameter {
    pub polare: Gleitpolare,
    pub wind: Wind,
    pub hoehenstufe_m: f64,
    pub min_steigrate_ms: f64,
    pub gitter_m: f64,
    pub steigdecke_m: f64,
    pub knotengrenze: usize,
    pub zeitstufe_s: f64,
    pub zeithorizont_s: f64,
    pub zentrierverlust_s: f64,
    pub min_ankunft_m: f64,
    pub bodenabstand_m: f64,
    pub aussenlande_reserve_m: f64,
    pub uhr_versatz_s: f64,
    pub stufen: Stufen,
    pub genau: Genau,
}

impl Default for Parameter {
    fn default() -> Self {
        Parameter {
            polare: Gleitpolare { gleitzahl: 40.0, fahrt_ms: 33.0, sinkfaktor: 1.0 },
            wind: Wind { x_ms: 0.0, y_ms: 0.0 },
            hoehenstufe_m: 100.0,
            min_steigrate_ms: 0.5,
            gitter_m: 5000.0,
            steigdecke_m: 3000.0,
            knotengrenze: 2_000_000,
            zeitstufe_s: 60.0,
            zeithorizont_s: 28_800.0,
            zentrierverlust_s: 30.0,
            min_ankunft_m: 0.0,
            bodenabstand_m: 150.0,
            aussenlande_reserve_m: 300.0,
            uhr_versatz_s: 0.0,
            stufen: Stufen::C,
            genau: Genau::default(),
        }
    }
}

/// Rechteckiges Planungsgitter: Knoten (ix, iy) mit 0 <= ix < nx, 0 <= iy < ny, Ort = (ix, iy) * gitter_m.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gebiet {
    pub nx: i32,
    pub ny: i32,
}

/// Start (Gitterknoten + Hoehe) und festes Ziel (Gitterknoten).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aufgabe {
    pub gebiet: Gebiet,
    pub start: (i32, i32),
    pub start_hoehe_m: f64,
    pub ziel: (i32, i32),
}

/// Ungueltige Eingaben (der Planer rechnet dann gar nicht erst).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanerFehler {
    Hoehenstufe,
    Gitter,
    Zeitstufe,
    Steigrate,
    Polare,
    Gebiet,
    StartAusserhalb,
    ZielAusserhalb,
    StartHoehe,
    /// `genau.exakt` rechnet zeitunabhaengig und passt nicht zu Stufe D.
    ExaktMitZeit,
}

fn pos(x: f64) -> bool {
    x > 0.0
}

impl Parameter {
    /// Prueft Parameter und Aufgabe.
    pub fn pruefe(&self, a: &Aufgabe) -> Result<(), PlanerFehler> {
        let pl = &self.polare;
        let w = (self.wind.x_ms * self.wind.x_ms + self.wind.y_ms * self.wind.y_ms).sqrt();
        if !pos(self.hoehenstufe_m) {
            return Err(PlanerFehler::Hoehenstufe);
        }
        if !pos(self.gitter_m) {
            return Err(PlanerFehler::Gitter);
        }
        if !pos(self.zeitstufe_s) {
            return Err(PlanerFehler::Zeitstufe);
        }
        if !pos(self.min_steigrate_ms) {
            return Err(PlanerFehler::Steigrate);
        }
        if !(pos(pl.gleitzahl) && pos(pl.sinkfaktor) && pl.fahrt_ms > w) {
            return Err(PlanerFehler::Polare);
        }
        if a.gebiet.nx < 1 || a.gebiet.ny < 1 {
            return Err(PlanerFehler::Gebiet);
        }
        let innen = |p: (i32, i32)| p.0 >= 0 && p.0 < a.gebiet.nx && p.1 >= 0 && p.1 < a.gebiet.ny;
        if !innen(a.start) {
            return Err(PlanerFehler::StartAusserhalb);
        }
        if !innen(a.ziel) {
            return Err(PlanerFehler::ZielAusserhalb);
        }
        if self.genau.exakt && self.stufen.zeit {
            return Err(PlanerFehler::ExaktMitZeit);
        }
        if a.start_hoehe_m.is_nan() || a.start_hoehe_m < 0.0 {
            return Err(PlanerFehler::StartHoehe);
        }
        Ok(())
    }
}
