// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w11 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Modell (Details und Parameterwerte: berichte/w11.md)
// - Knoten: Gitterpunkte, 8 Nachbarn. Hoehe in ganzen Stufen k (Hoehe = k * hoehenstufe_m).
// - Gleitkante: feste beste Gleitfahrt, Bodengeschwindigkeit exakt mit Wind (Vorhaltewinkel); Hoehenverlust wird auf
//   ganze Stufen AUFGERUNDET (mindestens 1). Bodenabstand an den Stuetzstellen f = 0, 1/2, 1 (lineare Hoehe).
// - Steigkante: am Knoten, wenn rate = reward * vertrauen >= Mindeststeigrate; m >= 1 Stufen bis zur Steigdecke,
//   Dauer = Zentrierverlust + m * Hoehenstufe / rate (Rate zum Kantenbeginn). Eine Kante = eine Steigphase.
// - Wartekante (nur Stufe D): eine Zeitstufe am selben Ort, gleiche Hoehe; nur dort, wo Steigen >= Mindeststeigen (w12).
// - Stufe D: Zustand enthaelt die Zeitstufe, alle Kantendauern werden auf Zeitstufen AUFGERUNDET.
// - Stufen A-C bewerten Felder zur Ankunftszeit des Zustands (Kosten = Zeit); die Dominanz setzt voraus, dass frueher
//   nie schlechter ist (zeitunabhaengige Felder, sonst Stufe D verwenden).

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use super::felder::{Felder, Punkt};
use super::parameter::{Aufgabe, Parameter, PlanerFehler};
use super::risiko::Grad;

/// Gesamtzeit, wenn es keine Loesung gibt.
pub const KEINE_LOESUNG: f64 = f64::MAX;
const EPS: f64 = 1e-9;
const STUETZ: [f64; 3] = [0.0, 0.5, 1.0];

/// Kantenart, die zu einem Pfadpunkt fuehrte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    Start,
    Gleiten,
    Steigen,
    Warten,
}

/// Warum die Suche endete, ohne zu loesen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abbruch {
    Keiner,
    Knotengrenze,
    Marke,
}

/// Pfadpunkt: Ort, Hoehe (m), Uhrzeit (s, inkl. Uhr-Versatz) beim Erreichen, Kantenart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pfadpunkt {
    pub x: f64,
    pub y: f64,
    pub hoehe_m: f64,
    pub zeit_s: f64,
    pub art: Art,
}

/// Ergebnis. Ohne Loesung: `gesamtzeit_s == KEINE_LOESUNG` und leerer Pfad.
#[derive(Clone, Debug, PartialEq)]
pub struct Ergebnis {
    pub pfad: Vec<Pfadpunkt>,
    pub gesamtzeit_s: f64,
    /// w15: minimierte Kosten = Zeit + Risikozuschlag; ohne Risiko (Standard) gleich `gesamtzeit_s`. Ohne Loesung `KEINE_LOESUNG`.
    pub kosten_s: f64,
    pub expandiert: usize,
    pub abbruch: Abbruch,
}

impl Ergebnis {
    pub(crate) fn leer(expandiert: usize, abbruch: Abbruch) -> Self {
        Ergebnis { pfad: Vec::new(), gesamtzeit_s: KEINE_LOESUNG, kosten_s: KEINE_LOESUNG, expandiert, abbruch }
    }

    pub fn geloest(&self) -> bool {
        self.gesamtzeit_s != KEINE_LOESUNG
    }
}

/// Bodengeschwindigkeit (m/s) bei fester Fluggeschwindigkeit `fahrt` in Richtung (ux, uy) (Einheitsvektor) mit Vorhaltewinkel.
/// `None`, wenn nicht flugbar.
pub fn gleitgeschwindigkeit(fahrt: f64, wind: (f64, f64), u: (f64, f64)) -> Option<f64> {
    let laengs = wind.0 * u.0 + wind.1 * u.1;
    let quer = wind.0 * u.1 - wind.1 * u.0;
    let r = fahrt * fahrt - quer * quer;
    if r <= 0.0 {
        return None;
    }
    let v = laengs + r.sqrt();
    if v > 0.0 { Some(v) } else { None }
}

/// Zulaessige Heuristik (Stufe B): Luftlinien-Restzeit von Knoten `von` zum Ziel mit Wind. Nie groesser als jede
/// erreichbare Restzeit, weil die Bodengeschwindigkeiten eine konvexe Scheibe um den Wind bilden.
pub fn heuristik(p: &Parameter, von: (i32, i32), ziel: (i32, i32)) -> f64 {
    let dx = f64::from(ziel.0 - von.0) * p.gitter_m;
    let dy = f64::from(ziel.1 - von.1) * p.gitter_m;
    let d = dx.hypot(dy);
    if d == 0.0 {
        return 0.0;
    }
    match gleitgeschwindigkeit(p.polare.fahrt_ms, (p.wind.x_ms, p.wind.y_ms), (dx / d, dy / d)) {
        Some(v) => d / v,
        None => 0.0,
    }
}

#[derive(Clone, Copy)]
struct Richtung {
    dx: i32,
    dy: i32,
    dauer: f64,
    verlust: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Zustand {
    ix: i32,
    iy: i32,
    k: i64,
    t: i64,
}

struct Zeile {
    z: Zustand,
    /// Reine Zeit (ohne Risikozuschlag); gleich `g`, solange das Risiko aus ist.
    zeit: f64,
    eltern: usize,
    art: Art,
    /// w15 Drift: Endpunkt des Steigens vor der Gleitkante (nur bei zusammengesetzten Kanten).
    via: Option<Pfadpunkt>,
}

/// Neu erzeugter Zustand einer Expansion: (Zustand, Kosten, Zeit, Kantenart, Driftpunkt).
type Neu = (Zustand, f64, f64, Art, Option<Pfadpunkt>);

#[derive(Clone, Copy)]
struct Eintrag {
    f: f64,
    g: f64,
    z: Zustand,
    id: usize,
}

impl Eintrag {
    fn schluessel(&self, o: &Self) -> Ordering {
        self.f
            .total_cmp(&o.f)
            .then(self.g.total_cmp(&o.g))
            .then(o.z.k.cmp(&self.z.k))
            .then(self.z.ix.cmp(&o.z.ix))
            .then(self.z.iy.cmp(&o.z.iy))
            .then(self.z.t.cmp(&o.z.t))
            .then(self.id.cmp(&o.id))
    }
}

impl PartialEq for Eintrag {
    fn eq(&self, o: &Self) -> bool {
        self.schluessel(o) == Ordering::Equal
    }
}
impl Eq for Eintrag {}
impl PartialOrd for Eintrag {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Eintrag {
    fn cmp(&self, o: &Self) -> Ordering {
        o.schluessel(self) // BinaryHeap ist ein Max-Heap: kleinster Schluessel zuerst
    }
}

struct Kontext<'a> {
    p: &'a Parameter,
    a: &'a Aufgabe,
    felder: &'a Felder<'a>,
    richt: Vec<Richtung>,
    dh: f64,
    decke: i64,
    min_ziel: i64,
    horizont: f64,
    bedarf: Option<Vec<i64>>,
    /// w15: Winddrift im Steigen aktiv (`genau.drift` und Wind ungleich 0).
    drift: bool,
    grad: Grad<'a>,
}

fn aufrunden(x: f64) -> i64 {
    (x - EPS).ceil() as i64
}

impl<'a> Kontext<'a> {
    fn punkt(&self, ix: i32, iy: i32) -> Punkt {
        Punkt { x: f64::from(ix) * self.p.gitter_m, y: f64::from(iy) * self.p.gitter_m }
    }

    fn idx(&self, ix: i32, iy: i32) -> usize {
        (iy * self.a.gebiet.nx + ix) as usize
    }

    fn innen(&self, ix: i32, iy: i32) -> bool {
        ix >= 0 && ix < self.a.gebiet.nx && iy >= 0 && iy < self.a.gebiet.ny
    }

    fn richtungen(&self) -> Vec<Richtung> {
        let w = (self.p.wind.x_ms, self.p.wind.y_ms);
        let sinken = self.p.polare.fahrt_ms / self.p.polare.gleitzahl * self.p.polare.sinkfaktor;
        let mut v = Vec::with_capacity(8);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let l = f64::from(dx).hypot(f64::from(dy));
                let vg = gleitgeschwindigkeit(self.p.polare.fahrt_ms, w, (f64::from(dx) / l, f64::from(dy) / l))
                    .expect("Polare vorab geprueft: Fluggeschwindigkeit > Wind");
                let dauer = l * self.p.gitter_m / vg;
                let verlust = aufrunden(dauer * sinken / self.dh).max(1);
                v.push(Richtung { dx, dy, dauer, verlust });
            }
        }
        v
    }

    /// Kleinste Startstufe, bei der die Gleitkante `r` ab Knoten (ix, iy) den Bodenabstand haelt.
    fn min_start(&self, ix: i32, iy: i32, r: &Richtung) -> i64 {
        let Some(g) = self.felder.gelaende else { return 0 };
        let a = self.punkt(ix, iy);
        let b = self.punkt(ix + r.dx, iy + r.dy);
        let mut m = 0;
        for f in STUETZ {
            let ort = Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) };
            let n = aufrunden((g.hoehe(ort) + self.p.bodenabstand_m) / self.dh + f * r.verlust as f64);
            m = m.max(n);
        }
        m
    }

    /// Kleinste landbare Hoehenstufe je Knoten (Aussenlande-Reserve), `i64::MAX` = kein Landeplatz erreichbar.
    fn reserve_bedarf(&self) -> Vec<i64> {
        let n = (self.a.gebiet.nx * self.a.gebiet.ny) as usize;
        let mut bed = vec![i64::MAX; n];
        let mut heap: BinaryHeap<std::cmp::Reverse<(i64, i32, i32)>> = BinaryHeap::new();
        if let Some(l) = self.felder.landbar {
            for iy in 0..self.a.gebiet.ny {
                for ix in 0..self.a.gebiet.nx {
                    let ort = self.punkt(ix, iy);
                    if l.landbar(ort) {
                        let boden = self.felder.gelaende.map_or(0.0, |g| g.hoehe(ort));
                        let b = aufrunden((boden + self.p.aussenlande_reserve_m.max(self.p.bodenabstand_m)) / self.dh).max(0);
                        bed[self.idx(ix, iy)] = b;
                        heap.push(std::cmp::Reverse((b, ix, iy)));
                    }
                }
            }
        }
        while let Some(std::cmp::Reverse((b, bx, by))) = heap.pop() {
            if b > bed[self.idx(bx, by)] {
                continue;
            }
            for r in &self.richt {
                let (ax, ay) = (bx - r.dx, by - r.dy);
                if !self.innen(ax, ay) {
                    continue;
                }
                let k = (b + r.verlust).max(self.min_start(ax, ay, r));
                let i = self.idx(ax, ay);
                if k < bed[i] {
                    bed[i] = k;
                    heap.push(std::cmp::Reverse((k, ax, ay)));
                }
            }
        }
        bed
    }

    fn gesperrt(&self, ax: i32, ay: i32, bx: i32, by: i32, t0: f64, dauer: f64) -> bool {
        let Some(h) = self.felder.gefahr else { return false };
        let (a, b) = (self.punkt(ax, ay), self.punkt(bx, by));
        STUETZ.iter().any(|&f| {
            let ort = Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) };
            h.gesperrt(ort, self.p.uhr_versatz_s + t0 + f * dauer)
        })
    }

    fn steigrate(&self, ix: i32, iy: i32, t: f64) -> f64 {
        let Some(rw) = self.felder.reward else { return 0.0 };
        let ort = self.punkt(ix, iy);
        let zeit = self.p.uhr_versatz_s + t;
        let mut r = rw.steigrate(ort, zeit);
        if let Some(c) = self.felder.vertrauen {
            r *= c.vertrauen(ort, zeit).clamp(0.0, 1.0);
        }
        r
    }

    /// w15: Risikozuschlag bei Ankunft an (ix, iy) in Hoehenstufe k (am Ziel keiner).
    fn risiko_zuschlag(&self, ix: i32, iy: i32, k: i64) -> f64 {
        if !self.grad.aktiv() || (ix, iy) == self.a.ziel {
            return 0.0;
        }
        self.grad.zuschlag(ix, iy, k as f64 * self.dh)
    }

    /// Zahl der Stuetzstellen einer Strecke der Laenge `l`: Nachbarkanten 0, 1/2, 1; lange Strecken alle 0,2 Gitterlaengen.
    fn stuetz_n(&self, l: f64) -> usize {
        if l <= std::f64::consts::SQRT_2 * self.p.gitter_m * (1.0 + 1e-9) { 2 } else { ((l / (0.2 * self.p.gitter_m)).ceil() as usize).max(2) }
    }

    /// w15: Bodenabstand entlang a -> b bei linearer Hoehe von h_a nach h_b.
    fn hoehe_ok(&self, a: Punkt, b: Punkt, h_a: f64, h_b: f64) -> bool {
        let Some(g) = self.felder.gelaende else { return true };
        let n = self.stuetz_n((b.x - a.x).hypot(b.y - a.y));
        (0..=n).all(|i| {
            let f = i as f64 / n as f64;
            let o = Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) };
            h_a + f * (h_b - h_a) >= g.hoehe(o) + self.p.bodenabstand_m - EPS
        })
    }

    /// w15: Gefahrpruefung entlang a -> b (Zeit t0 bis t0 + dauer, ohne Uhr-Versatz).
    fn gesperrt_pts(&self, a: Punkt, b: Punkt, t0: f64, dauer: f64) -> bool {
        let Some(h) = self.felder.gefahr else { return false };
        let n = self.stuetz_n((b.x - a.x).hypot(b.y - a.y));
        (0..=n).any(|i| {
            let f = i as f64 / n as f64;
            h.gesperrt(Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) }, self.p.uhr_versatz_s + t0 + f * dauer)
        })
    }

    /// w15: zusammengesetzte Kanten bei Winddrift: m Stufen steigen am Knoten (Zeit = Zentrierverlust + m * dh / rate), das Flugzeug
    /// driftet dabei um Wind x Steigzeit zum Driftpunkt und gleitet von dort zu einem der 8 Nachbarknoten.
    fn drift_kanten(&self, z: Zustand, rate: f64, c0: f64, t0: f64, neu: &mut Vec<Neu>) {
        let p = self.p;
        let w = (p.wind.x_ms, p.wind.y_ms);
        let sinken = p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor;
        let a = self.punkt(z.ix, z.iy);
        for m in 1..=(self.decke - z.k) {
            let ts = p.zentrierverlust_s + m as f64 * self.dh / rate;
            let pd = Punkt { x: a.x + w.0 * ts, y: a.y + w.1 * ts };
            let (h0, h1) = (z.k as f64 * self.dh, (z.k + m) as f64 * self.dh);
            // Driftpunkt muss im Gebiet (Knotenzellen: bis 0,45 Gitterlaengen ausserhalb der Randknoten) liegen; die Felder kennen nichts weiter draussen.
            let (xm, ym) = ((f64::from(self.a.gebiet.nx) - 0.55) * p.gitter_m, (f64::from(self.a.gebiet.ny) - 0.55) * p.gitter_m);
            if pd.x < -0.45 * p.gitter_m || pd.y < -0.45 * p.gitter_m || pd.x > xm || pd.y > ym {
                continue;
            }
            if self.gesperrt_pts(a, pd, t0, ts) || !self.hoehe_ok(a, pd, h0, h1) {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (bx, by) = (z.ix + dx, z.iy + dy);
                    // Rueckkehr zum eigenen Knoten nur am Ziel (Hoehe fuer `min_ankunft_m` gewinnen); dort zaehlt l < 1 mm als null.
                    let selbst = (dx, dy) == (0, 0);
                    if (selbst && (z.ix, z.iy) != self.a.ziel) || !self.innen(bx, by) {
                        continue;
                    }
                    let b = self.punkt(bx, by);
                    let l = (b.x - pd.x).hypot(b.y - pd.y);
                    let (dauer, verlust) = if l < if selbst { 1e-3 } else { 1e-9 } {
                        (0.0, 0)
                    } else {
                        let Some(vg) = gleitgeschwindigkeit(p.polare.fahrt_ms, w, ((b.x - pd.x) / l, (b.y - pd.y) / l)) else { continue };
                        let d = l / vg;
                        (d, aufrunden(d * sinken / self.dh).max(1))
                    };
                    let kn = z.k + m - verlust;
                    if kn < 0 || self.bedarf.as_ref().is_some_and(|bd| kn < bd[self.idx(bx, by)]) {
                        continue;
                    }
                    if !self.hoehe_ok(pd, b, h1, kn as f64 * self.dh) || self.gesperrt_pts(pd, b, t0 + ts, dauer) {
                        continue;
                    }
                    let pen = self.risiko_zuschlag(bx, by, kn);
                    let via = Pfadpunkt { x: pd.x, y: pd.y, hoehe_m: h1, zeit_s: p.uhr_versatz_s + t0 + ts, art: Art::Steigen };
                    neu.push((Zustand { ix: bx, iy: by, k: kn, t: z.t }, c0 + (ts + dauer) + pen, t0 + (ts + dauer), Art::Gleiten, Some(via)));
                }
            }
        }
    }

    fn zeit_von(&self, t: i64, g: f64) -> f64 {
        if self.p.stufen.zeit { t as f64 * self.p.zeitstufe_s } else { g }
    }
}

/// Plant die Route. `marke` wird vor jeder Expansion gefragt (kooperativer Abbruch, true = abbrechen).
pub fn plane(
    p: &Parameter,
    a: &Aufgabe,
    felder: &Felder<'_>,
    marke: Option<&dyn Fn() -> bool>,
) -> Result<Ergebnis, PlanerFehler> {
    p.pruefe(a)?;
    if p.genau.exakt {
        return Ok(super::planer_exakt::plane_exakt(p, a, felder, marke));
    }
    if p.genau.wert_exakt {
        return Ok(super::planer_wert::plane_wert(p, a, felder, marke, super::planer_wert::Modus::Oben));
    }
    let mut ctx = Kontext {
        p,
        a,
        felder,
        richt: Vec::new(),
        dh: p.hoehenstufe_m,
        decke: (p.steigdecke_m / p.hoehenstufe_m + EPS).floor() as i64,
        min_ziel: aufrunden(p.min_ankunft_m / p.hoehenstufe_m).max(0),
        horizont: p.zeithorizont_s,
        bedarf: None,
        drift: p.genau.drift && (p.wind.x_ms != 0.0 || p.wind.y_ms != 0.0),
        grad: Grad::neu(p, a, felder),
    };
    ctx.richt = ctx.richtungen();
    if p.stufen.reserve && felder.landbar.is_some() {
        ctx.bedarf = Some(ctx.reserve_bedarf());
    }
    Ok(suche(&ctx, marke))
}

fn suche(ctx: &Kontext<'_>, marke: Option<&dyn Fn() -> bool>) -> Ergebnis {
    let (p, a) = (ctx.p, ctx.a);
    let k0 = (a.start_hoehe_m / ctx.dh + EPS).floor() as i64;
    let start = Zustand { ix: a.start.0, iy: a.start.1, k: k0, t: 0 };
    // Startzustand muss gueltig sein
    let boden_ok = ctx.felder.gelaende.is_none_or(|g| {
        (k0 as f64) * ctx.dh >= g.hoehe(ctx.punkt(start.ix, start.iy)) + p.bodenabstand_m - EPS
    });
    let reserve_ok = ctx.bedarf.as_ref().is_none_or(|b| k0 >= b[ctx.idx(start.ix, start.iy)]);
    if !boden_ok || !reserve_ok || ctx.gesperrt(start.ix, start.iy, start.ix, start.iy, 0.0, 0.0) {
        return Ergebnis::leer(0, Abbruch::Keiner);
    }
    let h = |ix: i32, iy: i32| if p.stufen.heuristik { heuristik(p, (ix, iy), a.ziel) } else { 0.0 };

    let mut arena: Vec<Zeile> = vec![Zeile { z: start, zeit: 0.0, eltern: usize::MAX, art: Art::Start, via: None }];
    let mut best: HashMap<Zustand, f64> = HashMap::new();
    let mut dom: HashMap<(i32, i32, i64), Vec<(i64, f64)>> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(start, 0.0);
    dom.entry((start.ix, start.iy, 0)).or_default().push((k0, 0.0));
    heap.push(Eintrag { f: h(start.ix, start.iy), g: 0.0, z: start, id: 0 });
    let mut expandiert = 0usize;

    while let Some(e) = heap.pop() {
        let z = e.z;
        if best.get(&z).is_some_and(|&b| e.g > b) {
            continue;
        }
        if p.stufen.dominanz
            && dom[&(z.ix, z.iy, z.t)].iter().any(|&(k, g)| (k, g) != (z.k, e.g) && k >= z.k && g <= e.g)
        {
            continue;
        }
        if (z.ix, z.iy) == a.ziel && z.k >= ctx.min_ziel {
            return Ergebnis { pfad: pfad(ctx, &arena, e.id), gesamtzeit_s: arena[e.id].zeit, kosten_s: e.g, expandiert, abbruch: Abbruch::Keiner };
        }
        if expandiert >= p.knotengrenze {
            return Ergebnis::leer(expandiert, Abbruch::Knotengrenze);
        }
        if marke.is_some_and(|m| m()) {
            return Ergebnis::leer(expandiert, Abbruch::Marke);
        }
        expandiert += 1;

        let mut neu: Vec<Neu> = Vec::new();
        let t0 = arena[e.id].zeit;
        let c0 = e.g;
        // Gleitkanten
        for r in &ctx.richt {
            let (nx, ny, kn) = (z.ix + r.dx, z.iy + r.dy, z.k - r.verlust);
            if !ctx.innen(nx, ny) || kn < 0 || z.k < ctx.min_start(z.ix, z.iy, r) {
                continue;
            }
            if ctx.bedarf.as_ref().is_some_and(|b| kn < b[ctx.idx(nx, ny)]) {
                continue;
            }
            let (dt, dauer) = kantendauer(ctx, r.dauer);
            if ctx.gesperrt(z.ix, z.iy, nx, ny, t0, dauer) {
                continue;
            }
            let pen = ctx.risiko_zuschlag(nx, ny, kn);
            neu.push((Zustand { ix: nx, iy: ny, k: kn, t: z.t + dt }, c0 + dauer + pen, t0 + dauer, Art::Gleiten, None));
        }
        // Steigkanten
        let rate = ctx.steigrate(z.ix, z.iy, t0);
        if ctx.drift && rate >= p.min_steigrate_ms && rate.is_finite() {
            ctx.drift_kanten(z, rate, c0, t0, &mut neu);
        } else if rate >= p.min_steigrate_ms && rate.is_finite() {
            for m in 1..=(ctx.decke - z.k) {
                let (dt, dauer) = kantendauer(ctx, p.zentrierverlust_s + m as f64 * ctx.dh / rate);
                if ctx.gesperrt(z.ix, z.iy, z.ix, z.iy, t0, dauer) {
                    continue;
                }
                // w12: das Steigen muss auch im letzten Zeitschritt der Kante noch nutzbar sein (Aufwind endet nicht mittendrin)
                if p.stufen.zeit && dauer > p.zeitstufe_s + EPS && ctx.steigrate(z.ix, z.iy, t0 + dauer - p.zeitstufe_s) < p.min_steigrate_ms {
                    continue;
                }
                neu.push((Zustand { ix: z.ix, iy: z.iy, k: z.k + m, t: z.t + dt }, c0 + dauer, t0 + dauer, Art::Steigen, None));
            }
        }
        // Wartekante (w12: nur im nutzbaren Steigen; ohne Steigen koennte das Flugzeug die Hoehe nicht halten)
        if p.stufen.zeit && rate >= p.min_steigrate_ms && rate.is_finite() && !ctx.gesperrt(z.ix, z.iy, z.ix, z.iy, t0, p.zeitstufe_s) {
            neu.push((Zustand { t: z.t + 1, ..z }, c0 + p.zeitstufe_s, t0 + p.zeitstufe_s, Art::Warten, None));
        }

        for (mut nz, ng, nzeit, art, via) in neu {
            let ng = if p.stufen.zeit && !p.genau.zeit_exakt { ctx.zeit_von(nz.t, ng) } else { ng };
            let nzeit = if p.stufen.zeit { ng } else { nzeit };
            if p.stufen.zeit && p.genau.zeit_exakt {
                // w13 Hebel a: Kosten exakt in Sekunden, nur der Dominanzschluessel ist eine Zeitstufe
                nz.t = (ng / p.zeitstufe_s + EPS).floor() as i64;
            }
            if ng > ctx.horizont + EPS || best.get(&nz).is_some_and(|&b| ng >= b) {
                continue;
            }
            if p.stufen.dominanz {
                let l = dom.entry((nz.ix, nz.iy, nz.t)).or_default();
                if l.iter().any(|&(k, g)| k >= nz.k && g <= ng) {
                    continue;
                }
                l.push((nz.k, ng));
            }
            best.insert(nz, ng);
            arena.push(Zeile { z: nz, zeit: nzeit, eltern: e.id, art, via });
            heap.push(Eintrag { f: ng + h(nz.ix, nz.iy), g: ng, z: nz, id: arena.len() - 1 });
        }
    }
    Ergebnis::leer(expandiert, Abbruch::Keiner)
}

/// Kantendauer: in Stufe D auf Zeitstufen aufgerundet (Zeitstufen, Sekunden); sonst (0, Sekunden).
fn kantendauer(ctx: &Kontext<'_>, dauer: f64) -> (i64, f64) {
    if ctx.p.stufen.zeit && ctx.p.genau.zeit_exakt {
        (0, dauer)
    } else if ctx.p.stufen.zeit {
        let n = aufrunden(dauer / ctx.p.zeitstufe_s).max(1);
        (n, n as f64 * ctx.p.zeitstufe_s)
    } else {
        (0, dauer)
    }
}

fn pfad(ctx: &Kontext<'_>, arena: &[Zeile], mut id: usize) -> Vec<Pfadpunkt> {
    let mut v = Vec::new();
    while id != usize::MAX {
        let z = &arena[id];
        let ort = ctx.punkt(z.z.ix, z.z.iy);
        let zeit_s = ctx.p.uhr_versatz_s + z.zeit;
        v.push(Pfadpunkt {
            x: ort.x,
            y: ort.y,
            hoehe_m: z.z.k as f64 * ctx.dh,
            zeit_s,
            art: z.art,
        });
        if let Some(d) = z.via {
            v.push(d); // rueckwaerts gesammelt: nach Umkehr steht der Driftpunkt vor dem Knoten
        }
        id = z.eltern;
    }
    v.reverse();
    v
}
