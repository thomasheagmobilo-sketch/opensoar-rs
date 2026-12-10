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

struct Kante {
    nach: (i32, i32),
    verlust: f64,
    dauer: f64,
    q: f64,
}

struct M<'a> {
    p: &'a Parameter,
    a: &'a Aufgabe,
    f: &'a Felder<'a>,
    sinken: f64,
    bed: Option<Vec<f64>>,
}

impl M<'_> {
    fn pt(&self, ix: i32, iy: i32) -> Punkt {
        Punkt { x: f64::from(ix) * self.p.gitter_m, y: f64::from(iy) * self.p.gitter_m }
    }
    fn id(&self, ix: i32, iy: i32) -> usize {
        (iy * self.a.gebiet.nx + ix) as usize
    }
    fn innen(&self, ix: i32, iy: i32) -> bool {
        ix >= 0 && iy >= 0 && ix < self.a.gebiet.nx && iy < self.a.gebiet.ny
    }
    fn rate_pt(&self, o: Punkt, g: f64) -> f64 {
        let Some(rw) = self.f.reward else { return 0.0 };
        let t = self.p.uhr_versatz_s + g;
        let mut r = rw.steigrate(o, t);
        if let Some(c) = self.f.vertrauen {
            r *= c.vertrauen(o, t).clamp(0.0, 1.0);
        }
        if r.is_finite() { r } else { 0.0 }
    }
    /// Nutzbare Steigrate am Knoten (0, wenn unter der Mindeststeigrate).
    fn steigrate(&self, ix: i32, iy: i32, g: f64) -> f64 {
        let r = self.rate_pt(self.pt(ix, iy), g);
        if r >= self.p.min_steigrate_ms { r } else { 0.0 }
    }
    fn boden(&self, o: Punkt) -> f64 {
        self.f.gelaende.map_or(0.0, |g| g.hoehe(o))
    }
    fn stuetz(&self, laenge: f64, nachbar: bool) -> usize {
        if nachbar { 2 } else { ((laenge / (0.2 * self.p.gitter_m)).ceil() as usize).max(2) }
    }
    fn kante(&self, a: (i32, i32), b: (i32, i32), g: f64) -> Option<Kante> {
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
    fn gesperrt(&self, a: (i32, i32), b: (i32, i32), t0: f64, dauer: f64) -> bool {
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
    fn reserve(&self) -> Option<Vec<f64>> {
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
    g: f64,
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
    let m = M { p, a, f, sinken: p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor, bed: None };
    let m = M { bed: m.reserve(), ..m };
    let s = a.start;
    let h0 = a.start_hoehe_m;
    let boden_ok = f.gelaende.is_none_or(|g| h0 >= g.hoehe(m.pt(s.0, s.1)) + p.bodenabstand_m - 1e-9);
    let bedarf_start = m.bed.as_ref().map_or(0.0, |b| b[m.id(s.0, s.1)]);
    if !boden_ok || h0 < bedarf_start - 1e-9 || m.gesperrt(s, s, 0.0, 0.0) {
        return Ergebnis::leer(0, Abbruch::Keiner);
    }
    let min_ziel = p.min_ankunft_m.max(0.0);
    let hz = |ix: i32, iy: i32| if p.stufen.heuristik { heuristik(p, (ix, iy), a.ziel) } else { 0.0 };
    let mut arena: Vec<Zeile> = Vec::new();
    let mut je: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut heap = BinaryHeap::new();

    // Etikett eintragen; false, wenn dominiert.
    fn eintragen(arena: &mut Vec<Zeile>, je: &mut HashMap<(i32, i32), Vec<usize>>, z: Zeile) -> Option<usize> {
        let l = je.entry((z.ix, z.iy)).or_default();
        if l.iter().any(|&i| arena[i].lebt && arena[i].g <= z.g && arena[i].h >= z.h && arena[i].r >= z.r) {
            return None;
        }
        for &i in l.iter() {
            let o = &mut arena[i];
            if o.lebt && z.g <= o.g && z.h >= o.h && z.r >= o.r {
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
        Zeile { ix: s.0, iy: s.1, g: 0.0, h: h0, r: r0, eltern: usize::MAX, kauf: 0.0, verlust: 0.0, dauer: 0.0, bester: 0, lebt: true },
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
        let (ex, ey, eg, eh, er) = {
            let z = &arena[e.id];
            (z.ix, z.iy, z.g, z.h, z.r)
        };
        if (ex, ey) == a.ziel {
            // Ziel erreicht: Restbedarf an Ankunftshoehe kaufen; als fertiges Etikett mit den Endkosten einreihen
            let fehl = (min_ziel - eh).max(0.0);
            if fehl <= 0.0 {
                heap.push(Eintrag { f: eg, id: e.id, fertig: true });
            } else if er > 0.0 {
                heap.push(Eintrag { f: eg + fehl / er, id: e.id, fertig: true });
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
            let (mut g2, mut h2, mut kauf) = (eg, eh, 0.0);
            if h2 < q - 1e-12 {
                if er <= 0.0 {
                    continue;
                }
                kauf = q - h2;
                g2 += kauf / er;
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
            let z = Zeile {
                ix: k.nach.0,
                iy: k.nach.1,
                g: g2 + k.dauer,
                h: h2 - k.verlust,
                r: r2,
                eltern: e.id,
                kauf,
                verlust: k.verlust,
                dauer: k.dauer,
                bester,
                lebt: true,
            };
            let (zx, zy, zg) = (z.ix, z.iy, z.g);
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
    Ergebnis { pfad, gesamtzeit_s: g, expandiert, abbruch: Abbruch::Keiner }
}

impl Zeile {
    /// Steigrate am Knoten dieses Etiketts (zum Zeitpunkt der Ankunft gemessen; zeitunabhaengige Felder).
    fn r_an_knoten(&self, m: &M<'_>) -> f64 {
        m.steigrate(self.ix, self.iy, self.g)
    }
}
