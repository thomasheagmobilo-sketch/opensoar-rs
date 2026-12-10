// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w13 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// EXAKTE Referenz (Pruefreferenz, nicht fuer den Flugbetrieb): Pareto-Label-Setting OHNE jede Quantisierung.
//
// Aufgabe: minimale Gesamtzeit bei kontinuierlicher Hoehe auf demselben Gitter und Kantenmodell wie der Planer.
// Kanten: 8 Nachbarn (+ Direktkante zum Ziel von jedem Knoten, `genau.direktkante`). Zeit und Verlust je Kante exakt
// (Bestgleiten mit Vorhaltewinkel, `gleitgeschwindigkeit`), optional Delfin (`genau.delfin`).
// Harte Regeln: Gefahr, Bodenabstand (Stuetzstellen), Reserve (Gitterweg ueber die 8 Nachbarn, oder Luftlinie),
// (Luftlinie wie im alten Planer: (Hoehe - Arbeitsboden 0) * Gleitzahl >= Abstand zum naechsten Landeplatz),
// Mindeststeigrate, Steigen nur dort, wo rate >= min_steigrate (Warten ist durch Steigen ersetzt: kontinuierliche Hoehe
// macht Warten ohne Hoehengewinn nutzlos).
//
// Verfahren (Beweisskizze: berichte/w13_genauigkeit.md): Der Hoehenbedarf einer Kante ist eine Mindesthoehe am Kantenanfang.
// Fehlende Hoehe wird "faul" erst bei Bedarf gekauft, und zwar an der besten (groessten) Steigrate aller bisher besuchten
// Knoten (Tauschargument: jede gekaufte Einheit kann an jedem frueheren Steigknoten gekauft worden sein; faul kaufen ist nie
// teurer). Etikett = (Zeit g, Hoehe h, beste Rate r); Dominanz g<=, h>=, r>=; Dijkstra nach g.
// Voraussetzung: zeitunabhaengige Felder (Felder werden bei der Etikettenzeit gelesen), Zentrierverlust 0, Steigdecke
// ungeprueft (der Aufrufer prueft den Pfad bzw. waehlt die Decke gross).

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};

use super::felder::{Felder, Punkt};
use super::parameter::{Aufgabe, Parameter, PlanerFehler};
use super::planer::{KEINE_LOESUNG, gleitgeschwindigkeit};

/// Ergebnis der Referenz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefErgebnis {
    /// Optimale Gesamtzeit, `KEINE_LOESUNG` wenn nach dem Modell keine Loesung existiert (nur gueltig, wenn `vollstaendig`).
    pub gesamtzeit_s: f64,
    /// Anzahl erzeugter Etiketten.
    pub etiketten: usize,
    /// false = Zeitlimit oder Etikettengrenze erreicht: die Zahl ist dann nur eine obere Schranke / unbekannt.
    pub vollstaendig: bool,
}

#[derive(Clone, Copy)]
struct Kante {
    nach: (i32, i32),
    verlust: f64,
    dauer: f64,
    /// Mindesthoehe am Kantenanfang (Gelaende, Reserve am Ende, Hoehe >= 0 am Ende).
    q: f64,
}

struct Modell<'a> {
    p: &'a Parameter,
    a: &'a Aufgabe,
    f: &'a Felder<'a>,
    sinken: f64,
    bed: Option<Vec<f64>>,
}

fn pt(p: &Parameter, ix: i32, iy: i32) -> Punkt {
    Punkt { x: f64::from(ix) * p.gitter_m, y: f64::from(iy) * p.gitter_m }
}

impl Modell<'_> {
    fn id(&self, ix: i32, iy: i32) -> usize {
        (iy * self.a.gebiet.nx + ix) as usize
    }
    fn innen(&self, ix: i32, iy: i32) -> bool {
        ix >= 0 && iy >= 0 && ix < self.a.gebiet.nx && iy < self.a.gebiet.ny
    }
    fn rate(&self, ix: i32, iy: i32, g: f64) -> f64 {
        self.rate_pt(pt(self.p, ix, iy), g)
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
    fn boden(&self, o: Punkt) -> f64 {
        self.f.gelaende.map_or(0.0, |g| g.hoehe(o))
    }
    /// Stuetzbrueche der Kante: Nachbarkanten 0, 1/2, 1; lange Kanten (Direktkante) alle 0,2 Gitterlaengen.
    fn stuetz(&self, laenge: f64, nachbar: bool) -> Vec<f64> {
        let n = if nachbar { 2 } else { ((laenge / (0.2 * self.p.gitter_m)).ceil() as usize).max(2) };
        (0..=n).map(|i| i as f64 / n as f64).collect()
    }
    /// Kante a -> b: (Verlust, Dauer, Mindesthoehe am Anfang aus Gelaende). None = nicht flugbar.
    fn kante(&self, a: (i32, i32), b: (i32, i32), g: f64) -> Option<(f64, f64, f64)> {
        let (pa, pb) = (pt(self.p, a.0, a.1), pt(self.p, b.0, b.1));
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let l = dx.hypot(dy);
        let u = (dx / l, dy / l);
        let vg = gleitgeschwindigkeit(self.p.polare.fahrt_ms, (self.p.wind.x_ms, self.p.wind.y_ms), u)?;
        let dauer = l / vg;
        let mut verlust = dauer * self.sinken;
        if self.p.genau.delfin {
            let mitte = Punkt { x: pa.x + 0.5 * dx, y: pa.y + 0.5 * dy };
            verlust *= 1.0 - (self.rate_pt(mitte, g) / 5.0).clamp(0.0, 0.8);
        }
        let nachbar = (b.0 - a.0).abs() <= 1 && (b.1 - a.1).abs() <= 1;
        let mut q = 0.0f64;
        if self.f.gelaende.is_some() {
            for f in self.stuetz(l, nachbar) {
                let o = Punkt { x: pa.x + f * dx, y: pa.y + f * dy };
                q = q.max(self.boden(o) + self.p.bodenabstand_m + f * verlust);
            }
        }
        Some((verlust, dauer, q))
    }
    fn gesperrt(&self, a: (i32, i32), b: (i32, i32), t0: f64, dauer: f64) -> bool {
        let Some(h) = self.f.gefahr else { return false };
        let (pa, pb) = (pt(self.p, a.0, a.1), pt(self.p, b.0, b.1));
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let l = dx.hypot(dy);
        let nachbar = (b.0 - a.0).abs() <= 1 && (b.1 - a.1).abs() <= 1;
        let st = if l == 0.0 { vec![0.0] } else { self.stuetz(l, nachbar) };
        st.iter().any(|&f| h.gesperrt(Punkt { x: pa.x + f * dx, y: pa.y + f * dy }, self.p.uhr_versatz_s + t0 + f * dauer))
    }
    fn ausgehend(&self, a: (i32, i32), g: f64) -> Vec<Kante> {
        let mut v: Vec<Kante> = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let b = (a.0 + dx, a.1 + dy);
                if (dx, dy) == (0, 0) || !self.innen(b.0, b.1) {
                    continue;
                }
                if let Some((verlust, dauer, q)) = self.kante(a, b, g) {
                    v.push(Kante { nach: b, verlust, dauer, q });
                }
            }
        }
        if self.p.genau.direktkante {
            let z = self.a.ziel;
            let nachbar = (z.0 - a.0).abs() <= 1 && (z.1 - a.1).abs() <= 1;
            if a != z
                && !nachbar
                && let Some((verlust, dauer, q)) = self.kante(a, z, g)
            {
                v.push(Kante { nach: z, verlust, dauer, q });
            }
        }
        v
    }

    /// Mindesthoehe je Knoten fuer die Reserve (f64::INFINITY = kein Landeplatz erreichbar).
    fn reserve(&self) -> Option<Vec<f64>> {
        let l = self.f.landbar?;
        if !self.p.stufen.reserve {
            return None;
        }
        let (nx, ny) = (self.a.gebiet.nx, self.a.gebiet.ny);
        let n = (nx * ny) as usize;
        let mut bed = vec![f64::INFINITY; n];
        let land: Vec<(i32, i32)> =
            (0..ny).flat_map(|y| (0..nx).map(move |x| (x, y))).filter(|&(x, y)| l.landbar(pt(self.p, x, y))).collect();
        if self.p.genau.reserve_luftlinie {
            for y in 0..ny {
                for x in 0..nx {
                    let o = pt(self.p, x, y);
                    let d = land.iter().map(|&(lx, ly)| (pt(self.p, lx, ly).x - o.x).hypot(pt(self.p, lx, ly).y - o.y)).fold(f64::INFINITY, f64::min);
                    bed[self.id(x, y)] = if d.is_finite() { d / self.p.polare.gleitzahl } else { f64::INFINITY };
                }
            }
            return Some(bed);
        }
        let mut heap: BinaryHeap<Reverse<(u64, i32, i32)>> = BinaryHeap::new();
        let key = |x: f64| x.to_bits(); // nichtnegative f64 sind nach Bits geordnet
        for &(x, y) in &land {
            let o = pt(self.p, x, y);
            let b = self.boden(o) + self.p.aussenlande_reserve_m.max(self.p.bodenabstand_m);
            bed[self.id(x, y)] = b.max(0.0);
            heap.push(Reverse((key(b.max(0.0)), x, y)));
        }
        while let Some(Reverse((kb, bx, by))) = heap.pop() {
            let b = f64::from_bits(kb);
            if b > bed[self.id(bx, by)] {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let a = (bx - dx, by - dy);
                    if (dx, dy) == (0, 0) || !self.innen(a.0, a.1) {
                        continue;
                    }
                    let Some((verlust, _, q)) = self.kante(a, (bx, by), 0.0) else { continue };
                    let k = (b + verlust).max(q);
                    let i = self.id(a.0, a.1);
                    if k < bed[i] {
                        bed[i] = k;
                        heap.push(Reverse((key(k), a.0, a.1)));
                    }
                }
            }
        }
        Some(bed)
    }
}

#[derive(Clone, Copy)]
struct Etikett {
    g: f64,
    h: f64,
    r: f64,
    ix: i32,
    iy: i32,
    lebt: bool,
}

/// Exakte Referenz. `zeitlimit`/`max_etiketten` begrenzen die Rechnung (dann `vollstaendig == false`).
pub fn referenz(
    p: &Parameter,
    a: &Aufgabe,
    f: &Felder<'_>,
    zeitlimit: Option<Duration>,
    max_etiketten: usize,
) -> Result<RefErgebnis, PlanerFehler> {
    p.pruefe(a)?;
    let m = Modell { p, a, f, sinken: p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor, bed: None };
    let m = Modell { bed: m.reserve(), ..m };
    let t_start = Instant::now();
    let knoten = (a.gebiet.nx * a.gebiet.ny) as usize;
    let mut alle: Vec<Etikett> = Vec::new();
    let mut je_knoten: Vec<Vec<usize>> = vec![Vec::new(); knoten];
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    let mut beste = KEINE_LOESUNG;
    let mut vollstaendig = true;

    // Start gueltig?
    let s = a.start;
    let h0 = a.start_hoehe_m;
    let o = pt(p, s.0, s.1);
    let bedarf_start = m.bed.as_ref().map_or(0.0, |b| b[m.id(s.0, s.1)]);
    let boden_ok = f.gelaende.is_none_or(|g| h0 >= g.hoehe(o) + p.bodenabstand_m - 1e-9);
    if !boden_ok || h0 < bedarf_start - 1e-9 || m.gesperrt(s, s, 0.0, 0.0) {
        return Ok(RefErgebnis { gesamtzeit_s: KEINE_LOESUNG, etiketten: 0, vollstaendig: true });
    }
    let r0 = m.rate(s.0, s.1, 0.0);
    let r0 = if r0 >= p.min_steigrate_ms { r0 } else { 0.0 };

    // Eintragen mit Dominanzpruefung; liefert false, wenn verworfen.
    let eintragen = |alle: &mut Vec<Etikett>, je: &mut Vec<Vec<usize>>, heap: &mut BinaryHeap<Reverse<(u64, usize)>>, e: Etikett| -> bool {
        let k = (e.iy * a.gebiet.nx + e.ix) as usize;
        for &i in &je[k] {
            let o = alle[i];
            if o.lebt && o.g <= e.g && o.h >= e.h && o.r >= e.r {
                return false;
            }
        }
        for &i in &je[k] {
            let o = &mut alle[i];
            if o.lebt && e.g <= o.g && e.h >= o.h && e.r >= o.r {
                o.lebt = false;
            }
        }
        alle.push(e);
        let id = alle.len() - 1;
        je[k].push(id);
        heap.push(Reverse((e.g.to_bits(), id)));
        true
    };
    eintragen(&mut alle, &mut je_knoten, &mut heap, Etikett { g: 0.0, h: h0, r: r0, ix: s.0, iy: s.1, lebt: true });
    let min_ziel = p.min_ankunft_m.max(0.0);
    let mut schritt = 0usize;

    while let Some(Reverse((gb, id))) = heap.pop() {
        let g = f64::from_bits(gb);
        if g >= beste {
            break;
        }
        let e = alle[id];
        if !e.lebt {
            continue;
        }
        schritt += 1;
        if alle.len() >= max_etiketten || (schritt.is_multiple_of(256) && zeitlimit.is_some_and(|z| t_start.elapsed() > z)) {
            vollstaendig = false;
            break;
        }
        // Ziel: Restbedarf an Ankunftshoehe zum besten Steigwert kaufen
        if (e.ix, e.iy) == a.ziel {
            let fehl = (min_ziel - e.h).max(0.0);
            if fehl <= 0.0 {
                beste = beste.min(e.g);
            } else if e.r > 0.0 {
                beste = beste.min(e.g + fehl / e.r);
            }
            continue;
        }
        for k in m.ausgehend((e.ix, e.iy), e.g) {
            let mut q = k.q.max(k.verlust);
            if let Some(b) = &m.bed {
                q = q.max(b[m.id(k.nach.0, k.nach.1)] + k.verlust);
            }
            let (mut g2, mut h2) = (e.g, e.h);
            if h2 < q - 1e-12 {
                if e.r <= 0.0 {
                    continue;
                }
                g2 += (q - h2) / e.r;
                h2 = q;
            }
            if m.gesperrt((e.ix, e.iy), k.nach, g2, k.dauer) {
                continue;
            }
            let r2 = e.r.max({
                let r = m.rate(k.nach.0, k.nach.1, g2 + k.dauer);
                if r >= p.min_steigrate_ms { r } else { 0.0 }
            });
            eintragen(
                &mut alle,
                &mut je_knoten,
                &mut heap,
                Etikett { g: g2 + k.dauer, h: h2 - k.verlust, r: r2, ix: k.nach.0, iy: k.nach.1, lebt: true },
            );
        }
    }
    if vollstaendig && beste != KEINE_LOESUNG && heap.peek().is_some_and(|Reverse((gb, _))| f64::from_bits(*gb) < beste) {
        vollstaendig = false; // Abbruch ueber die Schleife ohne Beweis (sollte nicht vorkommen)
    }
    Ok(RefErgebnis { gesamtzeit_s: beste, etiketten: alle.len(), vollstaendig })
}
