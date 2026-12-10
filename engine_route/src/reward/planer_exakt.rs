// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w13 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Genauer Planer (`genau.exakt`): A* ueber Etiketten (Zeit g, exakte Hoehe h, beste Steigrate r) mit "faulem" Steigen:
// Hoehe wird erst bei Bedarf gekauft, zur besten Steigrate aller bisher besuchten Knoten (Begruendung und Beweisskizze:
// berichte/w13_genauigkeit.md; unabhaengige Gegenrechnung: `referenz.rs`). Es gibt keine Hoehen- oder Zeitstufen; die Rechengroesse
// ist die Dominanz (g <=, h >=, r >=) je Knoten. Nur fuer zeitunabhaengige Felder. Pfad: das faule Kaufen wird nachtraeglich
// als Steigpunkt am besten Steigknoten eingefuegt (frueher gekauft = nie weniger Hoehe als faul gerechnet).

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use super::felder::{Felder, Punkt};
use super::parameter::{Aufgabe, Parameter};
use super::planer::{Abbruch, Art, Ergebnis, Pfadpunkt, gleitgeschwindigkeit, heuristik};
use super::risiko::Grad;

pub(crate) struct Kante {
    nach: (i32, i32),
    verlust: f64,
    dauer: f64,
    q: f64,
}

pub(crate) struct M<'a> {
    pub(crate) p: &'a Parameter,
    pub(crate) a: &'a Aufgabe,
    pub(crate) f: &'a Felder<'a>,
    pub(crate) sinken: f64,
    pub(crate) bed: Option<Vec<f64>>,
    pub(crate) grad: Grad<'a>,
}

impl<'a> M<'a> {
    pub(crate) fn pt(&self, ix: i32, iy: i32) -> Punkt {
        Punkt { x: f64::from(ix) * self.p.gitter_m, y: f64::from(iy) * self.p.gitter_m }
    }
    pub(crate) fn id(&self, ix: i32, iy: i32) -> usize {
        (iy * self.a.gebiet.nx + ix) as usize
    }
    pub(crate) fn innen(&self, ix: i32, iy: i32) -> bool {
        ix >= 0 && iy >= 0 && ix < self.a.gebiet.nx && iy < self.a.gebiet.ny
    }
    pub(crate) fn rate_pt(&self, o: Punkt, g: f64) -> f64 {
        let Some(rw) = self.f.reward else { return 0.0 };
        let t = self.p.uhr_versatz_s + g;
        let mut r = rw.steigrate(o, t);
        if let Some(c) = self.f.vertrauen {
            r *= c.vertrauen(o, t).clamp(0.0, 1.0);
        }
        if r.is_finite() { r } else { 0.0 }
    }
    /// Nutzbare Steigrate am Knoten (0, wenn unter der Mindeststeigrate).
    pub(crate) fn steigrate(&self, ix: i32, iy: i32, g: f64) -> f64 {
        let r = self.rate_pt(self.pt(ix, iy), g);
        if r >= self.p.min_steigrate_ms { r } else { 0.0 }
    }
    pub(crate) fn boden(&self, o: Punkt) -> f64 {
        self.f.gelaende.map_or(0.0, |g| g.hoehe(o))
    }
    pub(crate) fn stuetz(&self, laenge: f64, nachbar: bool) -> usize {
        if nachbar { 2 } else { ((laenge / (0.2 * self.p.gitter_m)).ceil() as usize).max(2) }
    }
    pub(crate) fn kante(&self, a: (i32, i32), b: (i32, i32), g: f64) -> Option<Kante> {
        let (pa, pb) = (self.pt(a.0, a.1), self.pt(b.0, b.1));
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let l = dx.hypot(dy);
        let vg = gleitgeschwindigkeit(self.p.polare.fahrt_ms, (self.p.wind.x_ms, self.p.wind.y_ms), (dx / l, dy / l))?;
        let dauer = l / vg;
        let mut verlust = dauer * self.sinken;
        if self.p.genau.delfin {
            let mitte = Punkt { x: pa.x + 0.5 * dx, y: pa.y + 0.5 * dy };
            verlust *= 1.0 - (self.rate_pt(mitte, g) / 5.0).clamp(0.0, 0.8);
        }
        let nachbar = (b.0 - a.0).abs() <= 1 && (b.1 - a.1).abs() <= 1;
        let mut q = verlust; // Endhoehe >= 0
        if self.f.gelaende.is_some() {
            let n = self.stuetz(l, nachbar);
            for i in 0..=n {
                let fr = i as f64 / n as f64;
                let o = Punkt { x: pa.x + fr * dx, y: pa.y + fr * dy };
                q = q.max(self.boden(o) + self.p.bodenabstand_m + fr * verlust);
            }
        }
        Some(Kante { nach: b, verlust, dauer, q })
    }
    pub(crate) fn gesperrt(&self, a: (i32, i32), b: (i32, i32), t0: f64, dauer: f64) -> bool {
        let Some(h) = self.f.gefahr else { return false };
        let (pa, pb) = (self.pt(a.0, a.1), self.pt(b.0, b.1));
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let l = dx.hypot(dy);
        let nachbar = (b.0 - a.0).abs() <= 1 && (b.1 - a.1).abs() <= 1;
        let n = if l == 0.0 { 0 } else { self.stuetz(l, nachbar) };
        (0..=n).any(|i| {
            let fr = if n == 0 { 0.0 } else { i as f64 / n as f64 };
            h.gesperrt(Punkt { x: pa.x + fr * dx, y: pa.y + fr * dy }, self.p.uhr_versatz_s + t0 + fr * dauer)
        })
    }
    /// w15 (Drift): Stuetzstellenzahl einer beliebigen Strecke (Nachbarkante-Laenge: 2, sonst alle 0,2 Gitterlaengen).
    pub(crate) fn stuetz_n(&self, l: f64) -> usize {
        if l <= std::f64::consts::SQRT_2 * self.p.gitter_m * (1.0 + 1e-9) { 2 } else { ((l / (0.2 * self.p.gitter_m)).ceil() as usize).max(2) }
    }
    /// w15: Gleitkante pa -> pb (beliebige Punkte): (Verlust, Dauer, Mindesthoehe am Anfang). `None` = nicht flugbar. l == 0: Verlust 0.
    pub(crate) fn kante_pt(&self, pa: Punkt, pb: Punkt, g: f64) -> Option<(f64, f64, f64)> {
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let l = dx.hypot(dy);
        if l < 1e-9 {
            return Some((0.0, 0.0, 0.0));
        }
        let vg = gleitgeschwindigkeit(self.p.polare.fahrt_ms, (self.p.wind.x_ms, self.p.wind.y_ms), (dx / l, dy / l))?;
        let dauer = l / vg;
        let mut verlust = dauer * self.sinken;
        if self.p.genau.delfin {
            let mitte = Punkt { x: pa.x + 0.5 * dx, y: pa.y + 0.5 * dy };
            verlust *= 1.0 - (self.rate_pt(mitte, g) / 5.0).clamp(0.0, 0.8);
        }
        let mut q = verlust;
        if self.f.gelaende.is_some() {
            let n = self.stuetz_n(l);
            for i in 0..=n {
                let fr = i as f64 / n as f64;
                let o = Punkt { x: pa.x + fr * dx, y: pa.y + fr * dy };
                q = q.max(self.boden(o) + self.p.bodenabstand_m + fr * verlust);
            }
        }
        Some((verlust, dauer, q))
    }
    pub(crate) fn gesperrt_pt(&self, pa: Punkt, pb: Punkt, t0: f64, dauer: f64) -> bool {
        let Some(h) = self.f.gefahr else { return false };
        let n = self.stuetz_n((pb.x - pa.x).hypot(pb.y - pa.y));
        (0..=n).any(|i| {
            let fr = i as f64 / n as f64;
            h.gesperrt(Punkt { x: pa.x + fr * (pb.x - pa.x), y: pa.y + fr * (pb.y - pa.y) }, self.p.uhr_versatz_s + t0 + fr * dauer)
        })
    }
    /// Bodenabstand entlang pa -> pb bei linearer Hoehe h_a -> h_b.
    pub(crate) fn hoehe_ok(&self, pa: Punkt, pb: Punkt, h_a: f64, h_b: f64) -> bool {
        if self.f.gelaende.is_none() {
            return true;
        }
        let n = self.stuetz_n((pb.x - pa.x).hypot(pb.y - pa.y));
        (0..=n).all(|i| {
            let fr = i as f64 / n as f64;
            h_a + fr * (h_b - h_a) >= self.boden(Punkt { x: pa.x + fr * (pb.x - pa.x), y: pa.y + fr * (pb.y - pa.y) }) + self.p.bodenabstand_m - 1e-9
        })
    }
    /// w17: Modell fuer andere Planer (Stufenplaner mit exakten Werten) aufbauen, inklusive exakter Reserve.
    pub(crate) fn neu(p: &'a Parameter, a: &'a Aufgabe, f: &'a Felder<'a>) -> M<'a> {
        let m = M { p, a, f, sinken: p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor, bed: None, grad: Grad::neu(p, a, f) };
        let bed = m.reserve();
        M { bed, ..m }
    }
    /// w17: liegt der Driftpunkt in den Knotenzellen (Gebietsregel von w15)?
    pub(crate) fn im_gebiet(&self, pd: Punkt) -> bool {
        let g = self.p.gitter_m;
        let (xm, ym) = ((f64::from(self.a.gebiet.nx) - 0.55) * g, (f64::from(self.a.gebiet.ny) - 0.55) * g);
        !(pd.x < -0.45 * g || pd.y < -0.45 * g || pd.x > xm || pd.y > ym)
    }
    /// w17 Hebel 2: kleinste Steigmenge (m) am Knoten pa (Hoehe `h`, Rate `rate`, Zeit `g`), nach der die Gleitkante vom Driftpunkt zum
    /// Knoten `b` (Punkt pb) die Hoehe haelt. Der Driftpunkt haengt von der Steigdauer ab (zent + Menge / rate), daher Fixpunkt-Iteration
    /// menge = Bedarf(Driftpunkt(menge)) - h, von 0 aufwaerts. `None`: kein Steigen noetig (reine Gleitkante reicht), keine Konvergenz,
    /// Driftpunkt ausserhalb des Gebiets oder Menge ueber `menge_max`. Die Zulaessigkeit prueft der Aufrufer danach vollstaendig.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stetige_menge(&self, pa: Punkt, b: (i32, i32), g: f64, h: f64, rate: f64, zent: f64, menge_max: f64) -> Option<f64> {
        let (w, pb) = ((self.p.wind.x_ms, self.p.wind.y_ms), self.pt(b.0, b.1));
        let mut menge = 0.0f64;
        for _ in 0..80 {
            let ts = zent + menge / rate;
            let pd = Punkt { x: pa.x + w.0 * ts, y: pa.y + w.1 * ts };
            if !self.im_gebiet(pd) {
                return None;
            }
            let (verlust, _, q) = self.kante_pt(pd, pb, g + ts)?;
            let mut q = q.max(verlust);
            if let Some(bd) = &self.bed {
                q = q.max(bd[self.id(b.0, b.1)] + verlust);
            }
            let bedarf = (q - h).max(0.0);
            if bedarf <= 1e-12 || bedarf > menge_max + 1e-9 {
                return None;
            }
            if (bedarf - menge).abs() <= 1e-9 {
                return Some(bedarf + 1e-9);
            }
            menge = bedarf;
        }
        None
    }
    pub(crate) fn reserve(&self) -> Option<Vec<f64>> {
        let l = self.f.landbar?;
        if !self.p.stufen.reserve {
            return None;
        }
        let (nx, ny) = (self.a.gebiet.nx, self.a.gebiet.ny);
        let mut bed = vec![f64::INFINITY; (nx * ny) as usize];
        let mut land = Vec::new();
        for y in 0..ny {
            for x in 0..nx {
                if l.landbar(self.pt(x, y)) {
                    land.push((x, y));
                }
            }
        }
        if self.p.genau.reserve_luftlinie {
            for y in 0..ny {
                for x in 0..nx {
                    let d = land.iter().map(|&(lx, ly)| (f64::from(lx - x)).hypot(f64::from(ly - y)) * self.p.gitter_m).fold(f64::INFINITY, f64::min);
                    if d.is_finite() {
                        bed[self.id(x, y)] = d / self.p.polare.gleitzahl;
                    }
                }
            }
            return Some(bed);
        }
        // Gitterweg: Bellman-Ford-artig bis nichts mehr sinkt (Felder klein, Werte monoton)
        for &(x, y) in &land {
            let b = self.boden(self.pt(x, y)) + self.p.aussenlande_reserve_m.max(self.p.bodenabstand_m);
            bed[self.id(x, y)] = b.max(0.0);
        }
        let mut aender = true;
        while aender {
            aender = false;
            for y in 0..ny {
                for x in 0..nx {
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            let b = (x + dx, y + dy);
                            if (dx, dy) == (0, 0) || !self.innen(b.0, b.1) {
                                continue;
                            }
                            let bb = bed[self.id(b.0, b.1)];
                            if !bb.is_finite() {
                                continue;
                            }
                            let Some(k) = self.kante((x, y), b, 0.0) else { continue };
                            let v = (bb + k.verlust).max(k.q);
                            if v < bed[self.id(x, y)] - 1e-12 {
                                bed[self.id(x, y)] = v;
                                aender = true;
                            }
                        }
                    }
                }
            }
        }
        Some(bed)
    }
}

struct Zeile {
    ix: i32,
    iy: i32,
    /// Reine Zeit.
    g: f64,
    /// Kosten = Zeit + Risikozuschlag (gleich `g`, solange das Risiko aus ist).
    c: f64,
    /// Drift: Driftpunkt (Steigende) vor der Gleitkante dieses Etiketts.
    via: Option<Pfadpunkt>,
    h: f64,
    r: f64,
    eltern: usize,
    kauf: f64,
    verlust: f64,
    dauer: f64,
    /// Arena-Nummer des Etiketts, an dem die beste Rate `r` gemessen wurde.
    bester: usize,
    lebt: bool,
}

#[derive(Clone, Copy)]
struct Eintrag {
    f: f64,
    id: usize,
    fertig: bool,
}
impl PartialEq for Eintrag {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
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
        o.f.total_cmp(&self.f).then(self.fertig.cmp(&o.fertig)).then(o.id.cmp(&self.id))
    }
}

pub(crate) fn plane_exakt(p: &Parameter, a: &Aufgabe, f: &Felder<'_>, marke: Option<&dyn Fn() -> bool>) -> Ergebnis {
    let m = M { p, a, f, sinken: p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor, bed: None, grad: Grad::neu(p, a, f) };
    let m = M { bed: m.reserve(), ..m };
    let s = a.start;
    let h0 = a.start_hoehe_m;
    let boden_ok = f.gelaende.is_none_or(|g| h0 >= g.hoehe(m.pt(s.0, s.1)) + p.bodenabstand_m - 1e-9);
    let bedarf_start = m.bed.as_ref().map_or(0.0, |b| b[m.id(s.0, s.1)]);
    if !boden_ok || h0 < bedarf_start - 1e-9 || m.gesperrt(s, s, 0.0, 0.0) {
        return Ergebnis::leer(0, Abbruch::Keiner);
    }
    let min_ziel = p.min_ankunft_m.max(0.0);
    if p.genau.drift && (p.wind.x_ms != 0.0 || p.wind.y_ms != 0.0) {
        return plane_drift(&m, marke);
    }
    let hz = |ix: i32, iy: i32| if p.stufen.heuristik { heuristik(p, (ix, iy), a.ziel) } else { 0.0 };
    let mut arena: Vec<Zeile> = Vec::new();
    let mut je: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut heap = BinaryHeap::new();

    // Etikett eintragen; false, wenn dominiert.
    fn eintragen(arena: &mut Vec<Zeile>, je: &mut HashMap<(i32, i32), Vec<usize>>, z: Zeile) -> Option<usize> {
        let l = je.entry((z.ix, z.iy)).or_default();
        if l.iter().any(|&i| arena[i].lebt && arena[i].c <= z.c && arena[i].h >= z.h && arena[i].r >= z.r) {
            return None;
        }
        for &i in l.iter() {
            let o = &mut arena[i];
            if o.lebt && z.c <= o.c && z.h >= o.h && z.r >= o.r {
                o.lebt = false;
            }
        }
        arena.push(z);
        let id = arena.len() - 1;
        l.push(id);
        Some(id)
    }

    let r0 = m.steigrate(s.0, s.1, 0.0);
    let id0 = eintragen(
        &mut arena,
        &mut je,
        Zeile { ix: s.0, iy: s.1, g: 0.0, c: 0.0, via: None, h: h0, r: r0, eltern: usize::MAX, kauf: 0.0, verlust: 0.0, dauer: 0.0, bester: 0, lebt: true },
    )
    .expect("erstes Etikett");
    heap.push(Eintrag { f: hz(s.0, s.1), id: id0, fertig: false });
    let mut expandiert = 0usize;

    while let Some(e) = heap.pop() {
        if !arena[e.id].lebt {
            continue;
        }
        if e.fertig {
            return fertig(&m, &arena, e.id, min_ziel, expandiert);
        }
        if expandiert >= p.knotengrenze {
            return Ergebnis::leer(expandiert, Abbruch::Knotengrenze);
        }
        if marke.is_some_and(|mk| mk()) {
            return Ergebnis::leer(expandiert, Abbruch::Marke);
        }
        expandiert += 1;
        let (ex, ey, eg, ec, eh, er) = {
            let z = &arena[e.id];
            (z.ix, z.iy, z.g, z.c, z.h, z.r)
        };
        if (ex, ey) == a.ziel {
            // Ziel erreicht: Restbedarf an Ankunftshoehe kaufen; als fertiges Etikett mit den Endkosten einreihen
            let fehl = (min_ziel - eh).max(0.0);
            if fehl <= 0.0 {
                heap.push(Eintrag { f: ec, id: e.id, fertig: true });
            } else if er > 0.0 {
                heap.push(Eintrag { f: ec + fehl / er, id: e.id, fertig: true });
            }
            continue;
        }
        let mut ks: Vec<Kante> = Vec::with_capacity(9);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let b = (ex + dx, ey + dy);
                if (dx, dy) != (0, 0)
                    && m.innen(b.0, b.1)
                    && let Some(k) = m.kante((ex, ey), b, eg)
                {
                    ks.push(k);
                }
            }
        }
        if p.genau.direktkante {
            let z = a.ziel;
            if (ex, ey) != z
                && ((z.0 - ex).abs() > 1 || (z.1 - ey).abs() > 1)
                && let Some(k) = m.kante((ex, ey), z, eg)
            {
                ks.push(k);
            }
        }
        for k in ks {
            let mut q = k.q;
            if let Some(b) = &m.bed {
                q = q.max(b[m.id(k.nach.0, k.nach.1)] + k.verlust);
            }
            let (mut g2, mut c2, mut h2, mut kauf) = (eg, ec, eh, 0.0);
            if h2 < q - 1e-12 {
                if er <= 0.0 {
                    continue;
                }
                kauf = q - h2;
                g2 += kauf / er;
                c2 += kauf / er;
                h2 = q;
            }
            if kauf > 0.0 && h2 > p.steigdecke_m + k.verlust + 1e-9 {
                continue; // Decke (grob): bei Kauf nie ueber die Steigdecke
            }
            if m.gesperrt((ex, ey), k.nach, g2, k.dauer) {
                continue;
            }
            let rn = m.steigrate(k.nach.0, k.nach.1, g2 + k.dauer);
            let (r2, bester) = if rn > er { (rn, usize::MAX) } else { (er, arena[e.id].bester) };
            let pen = if m.grad.aktiv() && k.nach != a.ziel { m.grad.zuschlag(k.nach.0, k.nach.1, h2 - k.verlust) } else { 0.0 };
            let z = Zeile {
                ix: k.nach.0,
                iy: k.nach.1,
                g: g2 + k.dauer,
                c: c2 + k.dauer + pen,
                via: None,
                h: h2 - k.verlust,
                r: r2,
                eltern: e.id,
                kauf,
                verlust: k.verlust,
                dauer: k.dauer,
                bester,
                lebt: true,
            };
            let (zx, zy, zg) = (z.ix, z.iy, z.c);
            if let Some(id) = eintragen(&mut arena, &mut je, z) {
                if bester == usize::MAX {
                    arena[id].bester = id;
                }
                heap.push(Eintrag { f: zg + hz(zx, zy), id, fertig: false });
            }
        }
    }
    Ergebnis::leer(expandiert, Abbruch::Keiner)
}

/// Pfad aus der Arena: das faule Kaufen wird als Steigpunkt am besten Steigknoten eingefuegt.
fn fertig(m: &M<'_>, arena: &[Zeile], ziel_id: usize, min_ziel: f64, expandiert: usize) -> Ergebnis {
    let mut kette = Vec::new();
    let mut i = ziel_id;
    while i != usize::MAX {
        kette.push(i);
        i = arena[i].eltern;
    }
    kette.reverse();
    let pos: HashMap<usize, usize> = kette.iter().enumerate().map(|(k, &id)| (id, k)).collect();
    let mut gekauft = vec![0.0f64; kette.len()];
    for &id in kette.iter().skip(1) {
        let z = &arena[id];
        if z.kauf > 0.0 {
            gekauft[pos[&arena[z.eltern].bester]] += z.kauf;
        }
    }
    let zz = &arena[ziel_id];
    let fehl = (min_ziel - zz.h).max(0.0);
    if fehl > 0.0 {
        gekauft[pos[&zz.bester]] += fehl;
    }
    let mut pfad = Vec::new();
    let (mut g, mut h) = (0.0f64, arena[kette[0]].h);
    for (k, &id) in kette.iter().enumerate() {
        let z = &arena[id];
        let o = m.pt(z.ix, z.iy);
        if k > 0 {
            g += z.dauer;
            h -= z.verlust;
        }
        pfad.push(Pfadpunkt { x: o.x, y: o.y, hoehe_m: h, zeit_s: m.p.uhr_versatz_s + g, art: if k == 0 { Art::Start } else { Art::Gleiten } });
        if gekauft[k] > 0.0 {
            g += gekauft[k] / z.r_an_knoten(m);
            h += gekauft[k];
            pfad.push(Pfadpunkt { x: o.x, y: o.y, hoehe_m: h, zeit_s: m.p.uhr_versatz_s + g, art: Art::Steigen });
        }
    }
    let kosten = zz.c + if fehl > 0.0 { fehl / zz.r } else { 0.0 };
    Ergebnis { pfad, gesamtzeit_s: g, kosten_s: kosten, expandiert, abbruch: Abbruch::Keiner }
}

impl Zeile {
    /// Steigrate am Knoten dieses Etiketts (zum Zeitpunkt der Ankunft gemessen; zeitunabhaengige Felder).
    fn r_an_knoten(&self, m: &M<'_>) -> f64 {
        m.steigrate(self.ix, self.iy, self.g)
    }
}

/// w15: exakter Planer MIT Winddrift (eifriges Steigen). Etikett = (Kosten c, Hoehe h) je Knoten, Dominanz c <=, h >=.
/// Von einem Etikett aus: fuer jeden Zielknoten b (8 Nachbarn, optional Direktkante) und jede Steigmenge j * hoehenstufe_m
/// (j = 0: reine Gleitkante) wird am Knoten gestiegen (Zeit = Menge / Steigrate, Versatz = Wind x Zeit) und vom Driftpunkt nach b geglitten.
/// Steigen nur dort, wo die Rate >= Mindeststeigrate; Gesamthoehe nie ueber die Steigdecke (ausser die Starthoehe liegt schon darueber).
/// Am Ziel wird nicht gestiegen (der Versatz fuehrte vom Ziel weg): Ankunftshoehe muss `min_ankunft_m` erreichen.
fn plane_drift(m: &M<'_>, marke: Option<&dyn Fn() -> bool>) -> Ergebnis {
    let (p, a) = (m.p, m.a);
    let w = (p.wind.x_ms, p.wind.y_ms);
    let min_ziel = p.min_ankunft_m.max(0.0);
    let (xm, ym) = ((f64::from(a.gebiet.nx) - 0.55) * p.gitter_m, (f64::from(a.gebiet.ny) - 0.55) * p.gitter_m);
    let hz = |ix: i32, iy: i32| if p.stufen.heuristik { heuristik(p, (ix, iy), a.ziel) } else { 0.0 };
    let s = a.start;
    let mut arena: Vec<Zeile> = Vec::new();
    let mut je: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut heap = BinaryHeap::new();
    fn eintragen(arena: &mut Vec<Zeile>, je: &mut HashMap<(i32, i32), Vec<usize>>, z: Zeile) -> Option<usize> {
        let l = je.entry((z.ix, z.iy)).or_default();
        if l.iter().any(|&i| arena[i].lebt && arena[i].c <= z.c && arena[i].h >= z.h) {
            return None;
        }
        for &i in l.iter() {
            let o = &mut arena[i];
            if o.lebt && z.c <= o.c && z.h >= o.h {
                o.lebt = false;
            }
        }
        arena.push(z);
        let id = arena.len() - 1;
        l.push(id);
        Some(id)
    }
    let z0 = Zeile {
        ix: s.0,
        iy: s.1,
        g: 0.0,
        c: 0.0,
        via: None,
        h: a.start_hoehe_m,
        r: 0.0,
        eltern: usize::MAX,
        kauf: 0.0,
        verlust: 0.0,
        dauer: 0.0,
        bester: 0,
        lebt: true,
    };
    let id0 = eintragen(&mut arena, &mut je, z0).expect("erstes Etikett");
    heap.push(Eintrag { f: hz(s.0, s.1), id: id0, fertig: false });
    let mut expandiert = 0usize;
    while let Some(e) = heap.pop() {
        if !arena[e.id].lebt {
            continue;
        }
        let (ex, ey, eg, ec, eh) = {
            let z = &arena[e.id];
            (z.ix, z.iy, z.g, z.c, z.h)
        };
        if (ex, ey) == a.ziel && eh >= min_ziel - 1e-9 {
            return pfad_drift(m, &arena, e.id, expandiert);
        }
        if expandiert >= p.knotengrenze {
            return Ergebnis::leer(expandiert, Abbruch::Knotengrenze);
        }
        if marke.is_some_and(|mk| mk()) {
            return Ergebnis::leer(expandiert, Abbruch::Marke);
        }
        expandiert += 1;
        let pa = m.pt(ex, ey);
        let rate = m.steigrate(ex, ey, eg);
        let jmax = if rate > 0.0 && p.steigdecke_m > eh { ((p.steigdecke_m - eh) / p.hoehenstufe_m + 1e-9).floor() as i64 } else { 0 };
        let mut ziele: Vec<(i32, i32)> = Vec::with_capacity(9);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let b = (ex + dx, ey + dy);
                // Rueckkehr zum eigenen Knoten nur am Ziel (Hoehe fuer `min_ankunft_m` gewinnen)
                if ((dx, dy) != (0, 0) || (ex, ey) == a.ziel) && m.innen(b.0, b.1) {
                    ziele.push(b);
                }
            }
        }
        if p.genau.direktkante && (ex, ey) != a.ziel && ((a.ziel.0 - ex).abs() > 1 || (a.ziel.1 - ey).abs() > 1) {
            ziele.push(a.ziel);
        }
        for b in ziele {
            let pb = m.pt(b.0, b.1);
            let mut mengen: Vec<f64> = (0..=jmax).map(|j| j as f64 * p.hoehenstufe_m).collect();
            if p.genau.drift_stetig && rate > 0.0 && b != (ex, ey) {
                // w17 Hebel 2: zusaetzlich genau die Menge, die die Gleitkante nach b braucht
                if let Some(x) = m.stetige_menge(pa, b, eg, eh, rate, 0.0, p.steigdecke_m - eh) {
                    mengen.push(x);
                }
            }
            for hub in mengen {
                let j = hub != 0.0;
                if !j && b == (ex, ey) {
                    continue;
                }
                let ts = if !j { 0.0 } else { hub / rate };
                let pd = Punkt { x: pa.x + w.0 * ts, y: pa.y + w.1 * ts };
                if j && (pd.x < -0.45 * p.gitter_m || pd.y < -0.45 * p.gitter_m || pd.x > xm || pd.y > ym) {
                    continue;
                }
                if j && (m.gesperrt_pt(pa, pd, eg, ts) || !m.hoehe_ok(pa, pd, eh, eh + hub)) {
                    continue;
                }
                let Some((verlust, dauer, q)) = m.kante_pt(pd, pb, eg + ts) else { continue };
                let mut q = q.max(verlust);
                if let Some(bd) = &m.bed {
                    q = q.max(bd[m.id(b.0, b.1)] + verlust);
                }
                let h1 = eh + hub;
                if h1 < q - 1e-12 || m.gesperrt_pt(pd, pb, eg + ts, dauer) {
                    continue;
                }
                let hn = h1 - verlust;
                let pen = if m.grad.aktiv() && b != a.ziel { m.grad.zuschlag(b.0, b.1, hn) } else { 0.0 };
                let via = j.then_some(Pfadpunkt { x: pd.x, y: pd.y, hoehe_m: h1, zeit_s: p.uhr_versatz_s + eg + ts, art: Art::Steigen });
                let z = Zeile {
                    ix: b.0,
                    iy: b.1,
                    g: eg + ts + dauer,
                    c: ec + ts + dauer + pen,
                    via,
                    h: hn,
                    r: 0.0,
                    eltern: e.id,
                    kauf: hub,
                    verlust,
                    dauer,
                    bester: 0,
                    lebt: true,
                };
                let zc = z.c;
                if let Some(id) = eintragen(&mut arena, &mut je, z) {
                    heap.push(Eintrag { f: zc + hz(b.0, b.1), id, fertig: false });
                }
            }
        }
    }
    Ergebnis::leer(expandiert, Abbruch::Keiner)
}

fn pfad_drift(m: &M<'_>, arena: &[Zeile], ziel_id: usize, expandiert: usize) -> Ergebnis {
    let mut kette = Vec::new();
    let mut i = ziel_id;
    while i != usize::MAX {
        kette.push(i);
        i = arena[i].eltern;
    }
    kette.reverse();
    let mut pfad = Vec::new();
    for (k, &id) in kette.iter().enumerate() {
        let z = &arena[id];
        if let Some(v) = z.via {
            pfad.push(v);
        }
        let o = m.pt(z.ix, z.iy);
        pfad.push(Pfadpunkt { x: o.x, y: o.y, hoehe_m: z.h, zeit_s: m.p.uhr_versatz_s + z.g, art: if k == 0 { Art::Start } else { Art::Gleiten } });
    }
    let zz = &arena[ziel_id];
    Ergebnis { pfad, gesamtzeit_s: zz.g, kosten_s: zz.c, expandiert, abbruch: Abbruch::Keiner }
}
