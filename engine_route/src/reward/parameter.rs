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
    /// w15: Winddrift im Steigen. Das Flugzeug versetzt sich im Steigen um Windvektor x Steigzeit (Kreisen im Aufwind). Die Steigkante
    /// endet am Driftpunkt (ausserhalb des Gitters) und geht dort in eine Gleitkante zu einem Nachbarknoten ueber ("zusammengesetzte
    /// Kante"). Bei Windstille wird der alte Pfad ohne Aenderung benutzt (bitgleich). Nicht mit Stufe D (`PlanerFehler::DriftMitZeit`).
    /// Mit `exakt` (und in der Referenz) wird "eifrig" gestiegen (nicht faul): Steigmengen sind Vielfache von `hoehenstufe_m`.
    pub drift: bool,
    /// w17 Hebel 1: Stufenplaner mit EXAKTEN Werten (f64) im Etikett. Hoehe und Kosten werden nie auf Stufen gerundet; die Hoehenstufe
    /// dient nur noch als Eimerschluessel (Knoten, floor(h / hoehenstufe_m)) und als Steigmenge (m * hoehenstufe_m). Je Eimer bleibt
    /// das Etikett mit den kleinsten Kosten. Nur fuer zeitunabhaengige Felder (nicht Stufe D), nicht zusammen mit `exakt`.
    pub wert_exakt: bool,
    /// w17 Hebel 2: stetiges Driftsteigen. Zusaetzlich zu den Steigmengen j * hoehenstufe_m wird je Zielknoten auf genau die Hoehe gestiegen,
    /// die die folgende Gleitkante braucht (Zeit = Menge / Rate + Zentrierverlust, Versatz = Wind x Zeit; Fixpunkt-Iteration). Braucht `drift`
    /// und entweder `exakt` oder `wert_exakt`.
    pub drift_stetig: bool,
}

/// w15: optionaler Risikozuschlag (Perkolationsgedanke), nur in den KOSTEN, nie im Dominanzschluessel. `gewicht_s == 0` = aus.
/// Je Ankunft an einem Knoten B (nicht dem Ziel) mit Hoehe h: Reichweite r = max(0, h - Boden(B) - aussenlande_reserve_m) * gleitzahl / sinkfaktor
/// (Luftlinie, ohne Wind), Knotengrad n = Zahl anderer Gitterknoten im Abstand <= r mit nutzbarer Steigrate (>= Mindeststeigrate, zur Zeit 0),
/// Perkolationswert p = n / schwelle (Bird 2025, Gl. 2/6, S. 4: p = E(n)/n_krit, n_krit = 4.51). Zuschlag = gewicht_s * max(0, 1 - p) Sekunden
/// (EIGENE einfache Form; das Paper liefert nur p, die Schwelle und die Beobachtung, dass Piloten bei p < 1 schwaecheres Steigen akzeptieren).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Risiko {
    pub gewicht_s: f64,
    pub schwelle: f64,
}

impl Default for Risiko {
    fn default() -> Self {
        Risiko { gewicht_s: 0.0, schwelle: 4.51 }
    }
}

impl Risiko {
    /// Zuschlag in Sekunden bei Knotengrad `n` (nie negativ, mit wachsendem Grad nicht steigend).
    pub fn zuschlag(&self, n: usize) -> f64 {
        if self.gewicht_s == 0.0 {
            return 0.0;
        }
        self.gewicht_s * (1.0 - n as f64 / self.schwelle).max(0.0)
    }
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
    pub risiko: Risiko,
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
            risiko: Risiko::default(),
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
    /// w15: Winddrift (`genau.drift`) rechnet zeitunabhaengig und passt nicht zu Stufe D.
    DriftMitZeit,
    /// w15: Risikozuschlag mit Stufe D (Kosten und Zeit getrennt wird dort nicht unterstuetzt).
    RisikoMitZeit,
    /// w15: Risiko-Gewicht < 0 oder keine endliche positive Schwelle.
    RisikoParameter,
    /// w17: `wert_exakt` rechnet zeitunabhaengig und passt nicht zu Stufe D.
    WertMitZeit,
    /// w17: `wert_exakt` und `exakt` schliessen sich aus (zwei verschiedene Planer).
    WertMitExakt,
    /// w17: `drift_stetig` braucht `drift`.
    StetigOhneDrift,
    /// w17: `drift_stetig` braucht `exakt` oder `wert_exakt` (stetige Hoehen gibt es nur mit exakten Werten).
    StetigOhneWert,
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
        if self.genau.drift && self.stufen.zeit {
            return Err(PlanerFehler::DriftMitZeit);
        }
        if self.genau.wert_exakt && self.stufen.zeit {
            return Err(PlanerFehler::WertMitZeit);
        }
        if self.genau.wert_exakt && self.genau.exakt {
            return Err(PlanerFehler::WertMitExakt);
        }
        if self.genau.drift_stetig && !self.genau.drift {
            return Err(PlanerFehler::StetigOhneDrift);
        }
        if self.genau.drift_stetig && !(self.genau.exakt || self.genau.wert_exakt) {
            return Err(PlanerFehler::StetigOhneWert);
        }
        let r = &self.risiko;
        if !(r.gewicht_s >= 0.0 && r.gewicht_s.is_finite() && r.schwelle > 0.0 && r.schwelle.is_finite()) {
            return Err(PlanerFehler::RisikoParameter);
        }
        if r.gewicht_s > 0.0 && self.stufen.zeit {
            return Err(PlanerFehler::RisikoMitZeit);
        }
        if a.start_hoehe_m.is_nan() || a.start_hoehe_m < 0.0 {
            return Err(PlanerFehler::StartHoehe);
        }
        Ok(())
    }
}
