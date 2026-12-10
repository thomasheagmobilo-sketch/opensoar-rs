// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w17 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Stufenplaner mit EXAKTEN Werten (`genau.wert_exakt`, Hebel 1) und Schrankenrechnung (Hebel 3).
//
// Etikett = (Kosten c, Zeit g, exakte Hoehe h) je Knoten in f64. Die Hoehenstufe rundet nichts mehr: Hoehenverlust je Kante exakt,
// Start- und Ankunftshoehe exakt. Sie dient nur als Eimerschluessel (Knoten, floor(h / hoehenstufe_m)) und als Steigmenge
// (m * hoehenstufe_m, im Driftmodus zusaetzlich mit `drift_stetig` genau die gebrauchte Menge).
//
// Zwei Betriebsarten (dieselbe Suche, nur die Behandlung zweier Etiketten im selben Eimer unterscheidet sich):
// - `Modus::Oben`: je Eimer bleibt das Etikett mit den kleinsten Kosten (Abschneiden). Jedes Etikett ist ein wirklich fliegbarer Weg;
//   die gefundene Zeit ist damit eine obere Schranke der optimalen Zeit des Modells (Steigmengen wie eingestellt).
// - `Modus::Unten`: je Eimer wird (kleinste Kosten, groesste Hoehe) gefuehrt, auch wenn beides von verschiedenen Wegen stammt. Das
//   verschmolzene Etikett dominiert jeden Weg, der in den Eimer fiel; jeder wirkliche Weg hat also ein dominierendes Gegenstueck
//   in der Suche, und die gefundene Zeit ist eine untere Schranke der optimalen Zeit DESSELBEN Modells (gleiche Steigmengen).
//   Wegen der Verschmelzung kann ein bereits erweitertes Etikett spaeter eine groessere Hoehe bekommen und wird neu erweitert;
//   deshalb endet die Suche erst, wenn kein Eintrag mehr unter der besten Zielzeit liegt.
// Beide gelten fuer zeitunabhaengige Felder; Zeitabhaengigkeit (Felder zur Etikettenzeit gelesen) wie in den anderen Planern.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use super::felder::{Felder, Punkt};
use super::parameter::{Aufgabe, Genau, Parameter, PlanerFehler};
use super::planer::{Abbruch, Art, Ergebnis, KEINE_LOESUNG, Pfadpunkt, heuristik};
use super::planer_exakt::M;

const EPS: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Modus {
    Oben,
    Unten,
}

#[derive(Clone, Copy)]
struct Zeile {
    ix: i32,
    iy: i32,
    /// Kosten (Zeit + Risikozuschlag).
    c: f64,
    /// Reine Zeit.
    g: f64,
    h: f64,
    eltern: usize,
    art: Art,
    via: Option<Pfadpunkt>,
    lebt: bool,
}

#[derive(Clone, Copy)]
struct Eintrag {
    f: f64,
    id: usize,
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
        o.f.total_cmp(&self.f).then(o.id.cmp(&self.id))
    }
}

struct Suche<'m, 'a> {
    m: &'m M<'a>,
    modus: Modus,
    dh: f64,
    rows: Vec<Zeile>,
    eimer: HashMap<(i32, i32, i64), usize>,
    /// Nur Modus Oben: zweiter Platz je Eimer (groesste Hoehe); `eimer` haelt dort die kleinsten Kosten.
    eimer2: HashMap<(i32, i32, i64), usize>,
    je: HashMap<(i32, i32), Vec<usize>>,
    heap: BinaryHeap<Eintrag>,
    min_ziel: f64,
    beste: f64,
    beste_row: usize,
}

impl Suche<'_, '_> {
    fn eimer_nr(&self, h: f64) -> i64 {
        (h / self.dh + EPS).floor() as i64
    }

    fn ziel_ok(&self, z: &Zeile) -> bool {
        (z.ix, z.iy) == self.m.a.ziel && z.h >= self.min_ziel - EPS
    }

    /// Etikett eintragen. `false`, wenn es verworfen wurde.
    fn eintragen(&mut self, z: Zeile) -> bool {
        let p = self.m.p;
        let key = (z.ix, z.iy, self.eimer_nr(z.h));
        let alt = self.eimer.get(&key).copied();
        let id = match self.modus {
            Modus::Oben => {
                // Je Eimer zwei Plaetze: kleinste Kosten und groesste Hoehe (beide echte Wege). Ein neues Etikett, das von einem
                // lebenden Eimergenossen dominiert wird oder keinen der beiden Plaetze verbessert, faellt weg.
                let (lo, hi) = alt.map_or((usize::MAX, usize::MAX), |i| (i, self.eimer2.get(&key).copied().unwrap_or(usize::MAX)));
                let lebend = |s: &Self, i: usize| i != usize::MAX && s.rows[i].lebt;
                let (lo, hi) = (if lebend(self, lo) { lo } else { usize::MAX }, if lebend(self, hi) { hi } else { usize::MAX });
                if [lo, hi].iter().any(|&i| i != usize::MAX && self.rows[i].c <= z.c && self.rows[i].h >= z.h) {
                    return false;
                }
                // Mit stetigem Steigen liegen die Hoehen nicht mehr auf dem Stufenraster: die Mitte der Pareto-Menge darf nicht
                // weggeschnitten werden (der beste Weg liegt oft dort), es gilt nur Dominanz je Knoten.
                let voll = p.genau.drift_stetig;
                let neu_lo = voll || lo == usize::MAX || z.c < self.rows[lo].c;
                let neu_hi = voll || hi == usize::MAX || z.h > self.rows[hi].h;
                if !neu_lo && !neu_hi {
                    return false;
                }
                if p.stufen.dominanz || voll {
                    let l = self.je.entry((z.ix, z.iy)).or_default();
                    if l.iter().any(|&i| self.rows[i].lebt && self.rows[i].c <= z.c && self.rows[i].h >= z.h) {
                        return false;
                    }
                    for &i in l.iter() {
                        let o = &mut self.rows[i];
                        if o.lebt && z.c <= o.c && z.h >= o.h {
                            o.lebt = false;
                        }
                    }
                }
                self.rows.push(z);
                let id = self.rows.len() - 1;
                let (nlo, nhi) = (if neu_lo { id } else { lo }, if neu_hi { id } else { hi });
                for i in [lo, hi] {
                    if !voll && i != usize::MAX && i != nlo && i != nhi {
                        self.rows[i].lebt = false;
                    }
                }
                self.eimer2.insert(key, nhi);
                self.eimer.insert(key, nlo);
                self.je.entry((z.ix, z.iy)).or_default().push(id);
                return self.nach_eintrag(id);
            }
            Modus::Unten => {
                let mut n = z;
                if let Some(i) = alt.filter(|&i| self.rows[i].lebt) {
                    let o = self.rows[i];
                    if z.c >= o.c && z.h <= o.h {
                        return false;
                    }
                    n = if z.c < o.c { z } else { o };
                    n.c = z.c.min(o.c);
                    n.h = z.h.max(o.h);
                    self.rows[i].lebt = false;
                }
                self.rows.push(n);
                self.rows.len() - 1
            }
        };
        self.eimer.insert(key, id);
        self.nach_eintrag(id)
    }

    /// Ziel pruefen oder in die Warteschlange legen.
    fn nach_eintrag(&mut self, id: usize) -> bool {
        let p = self.m.p;
        let z = self.rows[id];
        if self.ziel_ok(&z) {
            if z.c < self.beste {
                self.beste = z.c;
                self.beste_row = id;
            }
        } else {
            let hz = if p.stufen.heuristik { heuristik(p, (z.ix, z.iy), self.m.a.ziel) } else { 0.0 };
            self.heap.push(Eintrag { f: z.c + hz, id });
        }
        true
    }

    /// Alle Kanten ab dem Etikett: Gleiten, Steigen am Ort (ohne Drift) oder Steigen + Gleiten (Drift).
    fn kanten(&mut self, z: Zeile, id: usize) {
        let (m, p, a) = (self.m, self.m.p, self.m.a);
        let w = (p.wind.x_ms, p.wind.y_ms);
        let drift = p.genau.drift && (w.0 != 0.0 || w.1 != 0.0);
        let pa = m.pt(z.ix, z.iy);
        let rate = m.steigrate(z.ix, z.iy, z.g);
        let jmax = if rate > 0.0 && p.steigdecke_m > z.h { ((p.steigdecke_m - z.h) / self.dh + EPS).floor() as i64 } else { 0 };
        let mut neu: Vec<Zeile> = Vec::new();
        let mut ziele: Vec<(i32, i32)> = Vec::with_capacity(10);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let b = (z.ix + dx, z.iy + dy);
                if (dx, dy) != (0, 0) && m.innen(b.0, b.1) {
                    ziele.push(b);
                }
            }
        }
        if p.genau.direktkante && (z.ix, z.iy) != a.ziel && ((a.ziel.0 - z.ix).abs() > 1 || (a.ziel.1 - z.iy).abs() > 1) {
            ziele.push(a.ziel);
        }
        // Gleitkanten (Steigmenge 0)
        for &b in &ziele {
            if let Some(n) = self.glitt(z, id, pa, b, 0.0, 0.0, None) {
                neu.push(n);
            }
        }
        if drift && rate > 0.0 {
            // Steigen + Gleiten; Rueckkehr zum eigenen Knoten nur am Ziel (Hoehe fuer `min_ankunft_m` gewinnen)
            let mut alle = ziele.clone();
            if (z.ix, z.iy) == a.ziel {
                alle.push((z.ix, z.iy));
            }
            // stetige Menge bis zum Ziel (Direktflug aus dem Driftpunkt): traegt die Hoehe auch ueber mehrere Kanten
            let bis_ziel = if p.genau.drift_stetig && (z.ix, z.iy) != a.ziel { m.stetige_menge(pa, a.ziel, z.g, z.h, rate, p.zentrierverlust_s, p.steigdecke_m - z.h) } else { None };
            for &b in &alle {
                let mut mengen: Vec<f64> = (1..=jmax).map(|j| j as f64 * self.dh).collect();
                if p.genau.drift_stetig && b != (z.ix, z.iy) {
                    mengen.extend(m.stetige_menge(pa, b, z.g, z.h, rate, p.zentrierverlust_s, p.steigdecke_m - z.h));
                    mengen.extend(bis_ziel);
                }
                for hub in mengen {
                    let ts = p.zentrierverlust_s + hub / rate;
                    let pd = Punkt { x: pa.x + w.0 * ts, y: pa.y + w.1 * ts };
                    if !m.im_gebiet(pd) || m.gesperrt_pt(pa, pd, z.g, ts) || !m.hoehe_ok(pa, pd, z.h, z.h + hub) {
                        continue;
                    }
                    if let Some(n) = self.glitt(z, id, pd, b, hub, ts, Some(pa)) {
                        neu.push(n);
                    }
                }
            }
        } else if rate > 0.0 {
            for j in 1..=jmax {
                let ts = p.zentrierverlust_s + j as f64 * self.dh / rate;
                if m.gesperrt_pt(pa, pa, z.g, ts) {
                    continue;
                }
                neu.push(Zeile { c: z.c + ts, g: z.g + ts, h: z.h + j as f64 * self.dh, eltern: id, art: Art::Steigen, via: None, ..z });
            }
        }
        for n in neu {
            if n.c > p.zeithorizont_s + EPS {
                continue;
            }
            self.eintragen(n);
        }
    }

    /// Gleitkante von `von` (Driftpunkt oder Knoten) nach `b`, nachdem `hub` m in `ts` s gestiegen wurden (`steig_ab` = Knoten, wenn gestiegen wurde).
    #[allow(clippy::too_many_arguments)]
    fn glitt(&self, z: Zeile, id: usize, von: Punkt, b: (i32, i32), hub: f64, ts: f64, steig_ab: Option<Punkt>) -> Option<Zeile> {
        let (m, p, a) = (self.m, self.m.p, self.m.a);
        let pb = m.pt(b.0, b.1);
        let (verlust, dauer, q) = m.kante_pt(von, pb, z.g + ts)?;
        let mut q = q.max(verlust);
        if let Some(bd) = &m.bed {
            q = q.max(bd[m.id(b.0, b.1)] + verlust);
        }
        let h1 = z.h + hub;
        if h1 < q - 1e-12 || m.gesperrt_pt(von, pb, z.g + ts, dauer) {
            return None;
        }
        let hn = h1 - verlust;
        let pen = if m.grad.aktiv() && b != a.ziel { m.grad.zuschlag(b.0, b.1, hn) } else { 0.0 };
        let via = steig_ab.map(|_| Pfadpunkt { x: von.x, y: von.y, hoehe_m: h1, zeit_s: p.uhr_versatz_s + z.g + ts, art: Art::Steigen });
        Some(Zeile { ix: b.0, iy: b.1, c: z.c + ts + dauer + pen, g: z.g + ts + dauer, h: hn, eltern: id, art: Art::Gleiten, via, lebt: true })
    }
}

/// Plant mit exakten Werten. Siehe Kopfkommentar. Im Modus `Unten` ist der Pfad leer (die Schranke gehoert zu keinem wirklichen Weg).
pub(crate) fn plane_wert(p: &Parameter, a: &Aufgabe, f: &Felder<'_>, marke: Option<&dyn Fn() -> bool>, modus: Modus) -> Ergebnis {
    let m = M::neu(p, a, f);
    let s = a.start;
    let h0 = a.start_hoehe_m;
    let boden_ok = f.gelaende.is_none_or(|g| h0 >= g.hoehe(m.pt(s.0, s.1)) + p.bodenabstand_m - 1e-9);
    let bedarf_start = m.bed.as_ref().map_or(0.0, |b| b[m.id(s.0, s.1)]);
    if !boden_ok || h0 < bedarf_start - 1e-9 || m.gesperrt(s, s, 0.0, 0.0) {
        return Ergebnis::leer(0, Abbruch::Keiner);
    }
    let mut su = Suche {
        m: &m,
        modus,
        dh: p.hoehenstufe_m,
        rows: Vec::new(),
        eimer: HashMap::new(),
        eimer2: HashMap::new(),
        je: HashMap::new(),
        heap: BinaryHeap::new(),
        min_ziel: p.min_ankunft_m.max(0.0),
        beste: KEINE_LOESUNG,
        beste_row: usize::MAX,
    };
    su.eintragen(Zeile { ix: s.0, iy: s.1, c: 0.0, g: 0.0, h: h0, eltern: usize::MAX, art: Art::Start, via: None, lebt: true });
    let mut expandiert = 0usize;
    while let Some(e) = su.heap.pop() {
        if e.f >= su.beste {
            break;
        }
        let z = su.rows[e.id];
        if !z.lebt {
            continue;
        }
        if expandiert >= p.knotengrenze {
            return Ergebnis::leer(expandiert, Abbruch::Knotengrenze);
        }
        if marke.is_some_and(|mk| mk()) {
            return Ergebnis::leer(expandiert, Abbruch::Marke);
        }
        expandiert += 1;
        su.kanten(z, e.id);
    }
    if su.beste == KEINE_LOESUNG {
        return Ergebnis::leer(expandiert, Abbruch::Keiner);
    }
    let ziel = su.rows[su.beste_row];
    let pfad = if modus == Modus::Oben { pfad(&su, su.beste_row) } else { Vec::new() };
    Ergebnis { pfad, gesamtzeit_s: ziel.g, kosten_s: ziel.c, expandiert, abbruch: Abbruch::Keiner }
}

fn pfad(su: &Suche<'_, '_>, ziel_id: usize) -> Vec<Pfadpunkt> {
    let mut kette = Vec::new();
    let mut i = ziel_id;
    while i != usize::MAX {
        kette.push(i);
        i = su.rows[i].eltern;
    }
    kette.reverse();
    let mut v = Vec::new();
    for &id in &kette {
        let z = &su.rows[id];
        if let Some(d) = z.via {
            v.push(d);
        }
        let o = su.m.pt(z.ix, z.iy);
        v.push(Pfadpunkt { x: o.x, y: o.y, hoehe_m: z.h, zeit_s: su.m.p.uhr_versatz_s + z.g, art: z.art });
    }
    v
}

/// w17 Hebel 3: Zeitintervall je Anfrage. `untere_kosten_s <= optimal <= obere_kosten_s` fuer das Modell des Stufenplaners mit exakten Werten
/// (Steigmengen j * hoehenstufe_m, im Driftmodus mit `drift_stetig` zusaetzlich die gebrauchte Menge). Herleitung im Kopfkommentar der
/// Datei; belegt durch den Test `schranken_umschliessen_exakten_planer` (Vergleich mit dem exakten Planer, der dieselben Steigmengen
/// durchprobiert). Die Schranken gelten NICHT gegen ein Modell mit beliebig feinen Steigmengen: das ist nur gemessen.
#[derive(Clone, Debug, PartialEq)]
pub struct Schranken {
    /// Untere Schranke der Kosten (ohne Risiko gleich der Zeit); `KEINE_LOESUNG`, wenn das Modell keine Loesung hat.
    pub untere_kosten_s: f64,
    /// Obere Schranke der Kosten = Kosten des gefundenen Weges; `KEINE_LOESUNG`, wenn die Suche mit Abschneiden keinen Weg fand.
    pub obere_kosten_s: f64,
    /// Der Weg zur oberen Schranke (leer ohne Loesung).
    pub oben: Ergebnis,
    /// Erweiterte Etiketten der unteren Suche.
    pub expandiert_unten: usize,
    /// `Keiner`, sonst der erste Abbruchgrund einer der beiden Suchen (dann sind die Zahlen nicht belastbar).
    pub abbruch: Abbruch,
}

impl Schranken {
    /// Breite des Intervalls relativ zur oberen Schranke (0 = beide gleich); `None` ohne zwei endliche Schranken.
    pub fn relative_breite(&self) -> Option<f64> {
        (self.untere_kosten_s != KEINE_LOESUNG && self.obere_kosten_s != KEINE_LOESUNG && self.obere_kosten_s > 0.0)
            .then(|| (self.obere_kosten_s - self.untere_kosten_s) / self.obere_kosten_s)
    }
}

/// Rechnet dieselbe Suche zweimal (Abschneiden = obere, Verschmelzen = untere Schranke), ca. doppelte Rechenzeit. Schaltet `wert_exakt` selbst ein.
pub fn plane_schranken(p: &Parameter, a: &Aufgabe, f: &Felder<'_>, marke: Option<&dyn Fn() -> bool>) -> Result<Schranken, PlanerFehler> {
    let q = Parameter { genau: Genau { wert_exakt: true, ..p.genau }, ..*p };
    q.pruefe(a)?;
    let unten = plane_wert(&q, a, f, marke, Modus::Unten);
    let oben = plane_wert(&q, a, f, marke, Modus::Oben);
    let abbruch = if unten.abbruch != Abbruch::Keiner { unten.abbruch } else { oben.abbruch };
    Ok(Schranken { untere_kosten_s: unten.kosten_s, obere_kosten_s: oben.kosten_s, expandiert_unten: unten.expandiert, oben, abbruch })
}
