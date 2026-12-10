// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w11 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Selbsttests des Reward-Routenplaners. Die Referenzen unten sind absichtlich ANDERE Algorithmen als der Planer:
// A-C: Dijkstra mit O(n^2)-Suche ueber (Knoten, Stufe); D: Schicht-fuer-Schicht-Vorwaertsrechnung ueber die Zeit;
// Reserve: Fixpunkt-Iteration. Bodengeschwindigkeit ueber die quadratische Gleichung statt ueber Quer-/Laengsanteil.

use engine_route::reward::*;
use std::cell::Cell;

// ---------------------------------------------------------------- Zahlengenerator
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn bis(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn zw(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * (self.next() % 1_000_000) as f64 / 1_000_000.0
    }
}

// ---------------------------------------------------------------- synthetische Felder
const G: f64 = 1000.0;

fn zelle(o: Punkt) -> (i32, i32) {
    ((o.x / G).round() as i32, (o.y / G).round() as i32)
}

struct Rew {
    nx: i32,
    wert: Vec<f64>,
    periode: Option<f64>,
    /// w12: ab dieser Zeit (s) gilt die 5-fache Rate (Sprung ohne Nullphase)
    sprung: Option<f64>,
}
impl RewardField for Rew {
    fn steigrate(&self, o: Punkt, t: f64) -> f64 {
        let (x, y) = zelle(o);
        let i = (y * self.nx + x) as usize;
        let w = self.wert[i];
        if let Some(ab) = self.sprung {
            return if t >= ab { w * 5.0 } else { w };
        }
        match self.periode {
            None => w,
            Some(per) => {
                if ((t / per).floor() as i64 + i as i64) % 2 == 0 { w } else { 0.0 }
            }
        }
    }
}
struct Land(i32, Vec<bool>);
impl LandableField for Land {
    fn landbar(&self, o: Punkt) -> bool {
        let (x, y) = zelle(o);
        self.1[(y * self.0 + x) as usize]
    }
}
struct Terr(i32, Vec<f64>);
impl TerrainField for Terr {
    fn hoehe(&self, o: Punkt) -> f64 {
        let (x, y) = zelle(o);
        self.1[(y * self.0 + x) as usize]
    }
}
struct Haz(Vec<(i32, i32, f64, f64)>);
impl HazardField for Haz {
    fn gesperrt(&self, o: Punkt, t: f64) -> bool {
        let (x, y) = zelle(o);
        self.0.iter().any(|&(hx, hy, a, b)| hx == x && hy == y && t >= a && t < b)
    }
}
struct Conf(i32, Vec<f64>);
impl ConfidenceField for Conf {
    fn vertrauen(&self, o: Punkt, _t: f64) -> f64 {
        let (x, y) = zelle(o);
        self.1[(y * self.0 + x) as usize]
    }
}

struct Fall {
    p: Parameter,
    a: Aufgabe,
    rew: Option<Rew>,
    land: Option<Land>,
    terr: Option<Terr>,
    haz: Option<Haz>,
    conf: Option<Conf>,
}
impl Fall {
    fn felder(&self) -> Felder<'_> {
        Felder {
            reward: self.rew.as_ref().map(|x| x as &dyn RewardField),
            landbar: self.land.as_ref().map(|x| x as &dyn LandableField),
            gelaende: self.terr.as_ref().map(|x| x as &dyn TerrainField),
            gefahr: self.haz.as_ref().map(|x| x as &dyn HazardField),
            vertrauen: self.conf.as_ref().map(|x| x as &dyn ConfidenceField),
        }
    }
}

fn basis() -> Parameter {
    Parameter {
        polare: Gleitpolare { gleitzahl: 38.0, fahrt_ms: 30.0, sinkfaktor: 1.0 },
        wind: Wind { x_ms: 0.0, y_ms: 0.0 },
        hoehenstufe_m: 50.0,
        min_steigrate_ms: 0.5,
        gitter_m: G,
        steigdecke_m: 600.0,
        knotengrenze: 1_000_000,
        zeitstufe_s: 60.0,
        zeithorizont_s: 36_000.0,
        zentrierverlust_s: 20.0,
        min_ankunft_m: 0.0,
        bodenabstand_m: 40.0,
        aussenlande_reserve_m: 50.0,
        uhr_versatz_s: 0.0,
        stufen: Stufen::C,
        genau: Genau::default(),
        risiko: Risiko::default(),
    }
}

/// Zufallsfall; `zeitabh` = zeitabhaengige Felder (nur fuer Stufe D), sonst nur statische.
fn zufall(seed: u64, zeitabh: bool) -> Fall {
    let mut r = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0x1234_5678);
    for _ in 0..3 {
        r.next();
    }
    let nx = 3 + r.bis(3) as i32;
    let ny = 2 + r.bis(3) as i32;
    let n = (nx * ny) as usize;
    let mut p = basis();
    p.polare.gleitzahl = r.zw(28.0, 46.0);
    p.polare.fahrt_ms = r.zw(26.0, 36.0);
    p.polare.sinkfaktor = if r.bis(3) == 0 { 1.15 } else { 1.0 };
    p.wind = Wind { x_ms: r.zw(-9.0, 9.0), y_ms: r.zw(-9.0, 9.0) };
    p.steigdecke_m = [400.0, 600.0, 750.0][r.bis(3) as usize];
    p.zentrierverlust_s = r.zw(0.0, 60.0);
    p.min_ankunft_m = if r.bis(4) == 0 { r.zw(50.0, 300.0) } else { 0.0 };
    p.bodenabstand_m = r.zw(20.0, 80.0);
    p.aussenlande_reserve_m = r.zw(0.0, 120.0);
    p.uhr_versatz_s = if zeitabh { 60.0 * r.bis(120) as f64 } else { 0.0 };
    p.zeithorizont_s = 60.0 * (60 + r.bis(240)) as f64;
    let start = (r.bis(nx as u64) as i32, r.bis(ny as u64) as i32);
    let mut ziel = (r.bis(nx as u64) as i32, r.bis(ny as u64) as i32);
    if ziel == start {
        ziel = ((start.0 + 1) % nx, start.1);
    }
    let a = Aufgabe { gebiet: Gebiet { nx, ny }, start, start_hoehe_m: r.zw(100.0, 600.0), ziel };
    let rew = if r.bis(8) == 0 {
        None
    } else {
        let wert = (0..n).map(|_| if r.bis(3) == 0 { r.zw(0.2, 4.0) } else { 0.0 }).collect();
        Some(Rew { nx, wert, periode: if zeitabh { Some(60.0 * (3 + r.bis(20)) as f64) } else { None }, sprung: None })
    };
    let land = if r.bis(3) == 0 { None } else { Some(Land(nx, (0..n).map(|_| r.bis(4) == 0).collect())) };
    let terr = if r.bis(3) == 0 { None } else { Some(Terr(nx, (0..n).map(|_| r.zw(0.0, 150.0)).collect())) };
    let haz = if r.bis(3) == 0 {
        None
    } else {
        let mut v = Vec::new();
        for _ in 0..(1 + r.bis(3)) {
            let (hx, hy) = (r.bis(nx as u64) as i32, r.bis(ny as u64) as i32);
            if (hx, hy) == start {
                continue;
            }
            if zeitabh {
                let von = 60.0 * r.bis(100) as f64;
                v.push((hx, hy, von, von + 60.0 * (5 + r.bis(40)) as f64));
            } else {
                v.push((hx, hy, 0.0, 1e18));
            }
        }
        Some(Haz(v))
    };
    let conf = if r.bis(3) == 0 { Some(Conf(nx, (0..n).map(|_| [1.0, 0.5, 0.0, 1.3][r.bis(4) as usize]).collect())) } else { None };
    Fall { p, a, rew, land, terr, haz, conf }
}

// ---------------------------------------------------------------- Referenz
struct Ref<'a> {
    p: Parameter,
    a: &'a Aufgabe,
    f: Felder<'a>,
    reserve: bool,
    need: Vec<i64>,
    kmax: i64,
}
const BIG: i64 = i64::MAX;

fn pt(ix: i32, iy: i32) -> Punkt {
    Punkt { x: ix as f64 * G, y: iy as f64 * G }
}

impl<'a> Ref<'a> {
    fn new(p: &Parameter, a: &'a Aufgabe, f: Felder<'a>, reserve: bool) -> Self {
        let kd = (p.steigdecke_m / p.hoehenstufe_m + 1e-9).floor() as i64;
        let k0 = (a.start_hoehe_m / p.hoehenstufe_m + 1e-9).floor() as i64;
        let mut r = Ref { p: *p, a, f, reserve: reserve && f.landbar.is_some(), need: Vec::new(), kmax: kd.max(k0) };
        r.need = r.berechne_bedarf();
        r
    }
    fn glide(&self, dx: i32, dy: i32) -> (f64, i64) {
        let p = &self.p;
        let l = ((dx * dx + dy * dy) as f64).sqrt();
        let (ux, uy) = (dx as f64 / l, dy as f64 / l);
        let wu = p.wind.x_ms * ux + p.wind.y_ms * uy;
        let w2 = p.wind.x_ms * p.wind.x_ms + p.wind.y_ms * p.wind.y_ms;
        let vg = wu + (wu * wu - w2 + p.polare.fahrt_ms * p.polare.fahrt_ms).sqrt();
        let dauer = l * p.gitter_m / vg;
        let sink = p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor;
        let n = (dauer * sink / p.hoehenstufe_m - 1e-9).ceil() as i64;
        (dauer, n.max(1))
    }
    fn boden_ok(&self, ix: i32, iy: i32, dx: i32, dy: i32, k: i64, verlust: i64) -> bool {
        let Some(t) = self.f.gelaende else { return true };
        [0.0, 0.5, 1.0].iter().all(|&f| {
            let (a, b) = (pt(ix, iy), pt(ix + dx, iy + dy));
            let o = Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) };
            let alt = (k as f64 - f * verlust as f64) * self.p.hoehenstufe_m;
            alt >= t.hoehe(o) + self.p.bodenabstand_m - 1e-9 * self.p.hoehenstufe_m
        })
    }
    fn gefahr(&self, ix: i32, iy: i32, dx: i32, dy: i32, t0: f64, dauer: f64) -> bool {
        let Some(h) = self.f.gefahr else { return false };
        [0.0, 0.5, 1.0].iter().any(|&f| {
            let (a, b) = (pt(ix, iy), pt(ix + dx, iy + dy));
            let o = Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) };
            h.gesperrt(o, self.p.uhr_versatz_s + t0 + f * dauer)
        })
    }
    fn innen(&self, ix: i32, iy: i32) -> bool {
        ix >= 0 && iy >= 0 && ix < self.a.gebiet.nx && iy < self.a.gebiet.ny
    }
    fn berechne_bedarf(&self) -> Vec<i64> {
        let (nx, ny) = (self.a.gebiet.nx, self.a.gebiet.ny);
        let mut bed = vec![BIG; (nx * ny) as usize];
        if !self.reserve {
            return bed;
        }
        let dh = self.p.hoehenstufe_m;
        for iy in 0..ny {
            for ix in 0..nx {
                if self.f.landbar.unwrap().landbar(pt(ix, iy)) {
                    let boden = self.f.gelaende.map_or(0.0, |t| t.hoehe(pt(ix, iy)));
                    let hmin = boden + self.p.aussenlande_reserve_m.max(self.p.bodenabstand_m);
                    let mut k = 0;
                    while (k as f64) * dh < hmin - 1e-9 * dh {
                        k += 1;
                    }
                    bed[(iy * nx + ix) as usize] = k;
                }
            }
        }
        loop {
            let mut geaendert = false;
            for iy in 0..ny {
                for ix in 0..nx {
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            if (dx, dy) == (0, 0) || !self.innen(ix + dx, iy + dy) {
                                continue;
                            }
                            let nb = bed[((iy + dy) * nx + ix + dx) as usize];
                            if nb == BIG {
                                continue;
                            }
                            let (_, v) = self.glide(dx, dy);
                            let mut k = 0;
                            while k - v < nb || !self.boden_ok(ix, iy, dx, dy, k, v) {
                                k += 1;
                            }
                            let i = (iy * nx + ix) as usize;
                            if k < bed[i] {
                                bed[i] = k;
                                geaendert = true;
                            }
                        }
                    }
                }
            }
            if !geaendert {
                return bed;
            }
        }
    }
    fn start_ok(&self) -> bool {
        let a = self.a;
        let k0 = (a.start_hoehe_m / self.p.hoehenstufe_m + 1e-9).floor() as i64;
        let boden = self.f.gelaende.is_none_or(|t| {
            k0 as f64 * self.p.hoehenstufe_m >= t.hoehe(pt(a.start.0, a.start.1)) + self.p.bodenabstand_m - 1e-9
        });
        let res = !self.reserve || k0 >= self.need[(a.start.1 * a.gebiet.nx + a.start.0) as usize];
        boden && res && !self.gefahr(a.start.0, a.start.1, 0, 0, 0.0, 0.0)
    }
    fn min_ziel(&self) -> i64 {
        let mut k = 0;
        while (k as f64) * self.p.hoehenstufe_m < self.p.min_ankunft_m - 1e-9 * self.p.hoehenstufe_m {
            k += 1;
        }
        k
    }
    /// Kanten ab (ix, iy, k) zur Zeit t (Sekunden Planzeit). Quant = Zeitstufen (Stufe D).
    fn kanten(&self, ix: i32, iy: i32, k: i64, t: f64, quant: bool) -> Vec<(i32, i32, i64, f64)> {
        let p = &self.p;
        let nx = self.a.gebiet.nx;
        let dauer = |d: f64| {
            if quant {
                let mut n = 1.0;
                while n * p.zeitstufe_s < d - 1e-9 * p.zeitstufe_s {
                    n += 1.0;
                }
                n * p.zeitstufe_s
            } else {
                d
            }
        };
        let mut v = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if (dx, dy) == (0, 0) || !self.innen(ix + dx, iy + dy) {
                    continue;
                }
                let (d0, verl) = self.glide(dx, dy);
                let d = dauer(d0);
                let kn = k - verl;
                if kn < 0 || !self.boden_ok(ix, iy, dx, dy, k, verl) {
                    continue;
                }
                if self.reserve && kn < self.need[((iy + dy) * nx + ix + dx) as usize] {
                    continue;
                }
                if self.gefahr(ix, iy, dx, dy, t, d) {
                    continue;
                }
                v.push((ix + dx, iy + dy, kn, d));
            }
        }
        if let Some(rw) = self.f.reward {
            let ort = pt(ix, iy);
            let mut rate = rw.steigrate(ort, p.uhr_versatz_s + t);
            if let Some(c) = self.f.vertrauen {
                rate *= c.vertrauen(ort, p.uhr_versatz_s + t).clamp(0.0, 1.0);
            }
            if rate >= p.min_steigrate_ms {
                let kd = (p.steigdecke_m / p.hoehenstufe_m + 1e-9).floor() as i64;
                let mut m = 1;
                while k + m <= kd {
                    let d = dauer(p.zentrierverlust_s + m as f64 * p.hoehenstufe_m / rate);
                    let ende_ok = !quant || d <= p.zeitstufe_s + 1e-9 || self.rate_bei(ix, iy, t + d - p.zeitstufe_s) >= p.min_steigrate_ms;
                    if ende_ok && !self.gefahr(ix, iy, 0, 0, t, d) {
                        v.push((ix, iy, k + m, d));
                    }
                    m += 1;
                }
            }
        }
        v
    }
    fn sidx(&self, ix: i32, iy: i32, k: i64) -> usize {
        ((iy * self.a.gebiet.nx + ix) as usize) * (self.kmax as usize + 1) + k as usize
    }
    /// Dijkstra (A-C): kuerzeste Zeit von (ix,iy,k) zu irgendeinem Zielzustand.
    fn dijkstra(&self, quelle: (i32, i32, i64)) -> f64 {
        let nz = (self.a.gebiet.nx * self.a.gebiet.ny) as usize * (self.kmax as usize + 1);
        let mut dist = vec![f64::INFINITY; nz];
        let mut fertig = vec![false; nz];
        dist[self.sidx(quelle.0, quelle.1, quelle.2)] = 0.0;
        let mz = self.min_ziel();
        let mut best = f64::INFINITY;
        loop {
            let mut u = usize::MAX;
            for i in 0..nz {
                if !fertig[i] && dist[i].is_finite() && (u == usize::MAX || dist[i] < dist[u]) {
                    u = i;
                }
            }
            if u == usize::MAX {
                return best;
            }
            fertig[u] = true;
            let k = (u % (self.kmax as usize + 1)) as i64;
            let node = (u / (self.kmax as usize + 1)) as i32;
            let (ix, iy) = (node % self.a.gebiet.nx, node / self.a.gebiet.nx);
            if (ix, iy) == self.a.ziel && k >= mz {
                best = best.min(dist[u]);
            }
            for (jx, jy, kk, d) in self.kanten(ix, iy, k, dist[u], false) {
                let j = self.sidx(jx, jy, kk);
                if dist[u] + d < dist[j] {
                    dist[j] = dist[u] + d;
                }
            }
        }
    }
    fn loese_ac(&self) -> f64 {
        if !self.start_ok() {
            return f64::INFINITY;
        }
        let k0 = (self.a.start_hoehe_m / self.p.hoehenstufe_m + 1e-9).floor() as i64;
        self.dijkstra((self.a.start.0, self.a.start.1, k0))
    }
    /// w12: Steigrate am Knoten zur Zeit t (mit Vertrauen) fuer die Wartebedingung.
    fn rate_bei(&self, ix: i32, iy: i32, t: f64) -> f64 {
        let Some(rw) = self.f.reward else { return 0.0 };
        let ort = pt(ix, iy);
        let mut rate = rw.steigrate(ort, self.p.uhr_versatz_s + t);
        if let Some(c) = self.f.vertrauen {
            rate *= c.vertrauen(ort, self.p.uhr_versatz_s + t).clamp(0.0, 1.0);
        }
        rate
    }
    /// Schichtweise ueber die Zeit (Stufe D), inkl. Warten (nur im Steigen, w12).
    fn loese_d(&self) -> f64 {
        if !self.start_ok() {
            return f64::INFINITY;
        }
        let zs = self.p.zeitstufe_s;
        let tmax = (self.p.zeithorizont_s / zs + 1e-9).floor() as usize;
        let nz = (self.a.gebiet.nx * self.a.gebiet.ny) as usize * (self.kmax as usize + 1);
        let mut schichten = vec![vec![false; nz]; tmax + 1];
        let k0 = (self.a.start_hoehe_m / self.p.hoehenstufe_m + 1e-9).floor() as i64;
        schichten[0][self.sidx(self.a.start.0, self.a.start.1, k0)] = true;
        let mz = self.min_ziel();
        for t in 0..=tmax {
            for u in 0..nz {
                if !schichten[t][u] {
                    continue;
                }
                let k = (u % (self.kmax as usize + 1)) as i64;
                let node = (u / (self.kmax as usize + 1)) as i32;
                let (ix, iy) = (node % self.a.gebiet.nx, node / self.a.gebiet.nx);
                if (ix, iy) == self.a.ziel && k >= mz {
                    return t as f64 * zs;
                }
                let t_s = t as f64 * zs;
                for (jx, jy, kk, d) in self.kanten(ix, iy, k, t_s, true) {
                    let tn = t + (d / zs).round() as usize;
                    if tn <= tmax {
                        let j = self.sidx(jx, jy, kk);
                        schichten[tn][j] = true;
                    }
                }
                if t < tmax && self.rate_bei(ix, iy, t_s) >= self.p.min_steigrate_ms && !self.gefahr(ix, iy, 0, 0, t_s, zs) {
                    schichten[t + 1][u] = true;
                }
            }
        }
        f64::INFINITY
    }
}

fn ref_zeit(f: &Fall, stufen: Stufen) -> f64 {
    let mut p = f.p;
    p.stufen = stufen;
    let r = Ref::new(&p, &f.a, f.felder(), stufen.reserve);
    if stufen.zeit { r.loese_d() } else { r.loese_ac() }
}

fn rechne(f: &Fall, stufen: Stufen) -> Ergebnis {
    let mut p = f.p;
    p.stufen = stufen;
    plane(&p, &f.a, &f.felder(), None).unwrap()
}

fn gleich(ref_t: f64, e: &Ergebnis, was: &str) {
    if ref_t.is_infinite() {
        assert!(!e.geloest(), "{was}: Referenz ohne Loesung, Planer {:?}", e.gesamtzeit_s);
        assert_eq!(e.gesamtzeit_s, KEINE_LOESUNG);
        assert!(e.pfad.is_empty());
    } else {
        assert!(e.geloest(), "{was}: Referenz {ref_t}, Planer ohne Loesung");
        assert!((e.gesamtzeit_s - ref_t).abs() < 1e-6, "{was}: Referenz {ref_t}, Planer {}", e.gesamtzeit_s);
    }
}

/// Prueft den Pfad Kante fuer Kante gegen das Modell.
fn pfad_gueltig(f: &Fall, stufen: Stufen, e: &Ergebnis) {
    let mut p = f.p;
    p.stufen = stufen;
    let r = Ref::new(&p, &f.a, f.felder(), stufen.reserve);
    let pf = &e.pfad;
    assert_eq!(pf[0].art, Art::Start);
    assert_eq!((pf[0].x, pf[0].y), (f.a.start.0 as f64 * G, f.a.start.1 as f64 * G));
    let last = pf.last().unwrap();
    assert_eq!((last.x, last.y), (f.a.ziel.0 as f64 * G, f.a.ziel.1 as f64 * G));
    assert!((last.zeit_s - p.uhr_versatz_s - e.gesamtzeit_s).abs() < 1e-9);
    assert!(last.hoehe_m >= p.min_ankunft_m - 1e-9);
    for w in pf.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        assert!(b.zeit_s > a.zeit_s);
        let (ix, iy) = ((a.x / G).round() as i32, (a.y / G).round() as i32);
        let (jx, jy) = ((b.x / G).round() as i32, (b.y / G).round() as i32);
        let k = (a.hoehe_m / p.hoehenstufe_m).round() as i64;
        let kn = (b.hoehe_m / p.hoehenstufe_m).round() as i64;
        match b.art {
            Art::Gleiten => {
                let (dx, dy) = (jx - ix, jy - iy);
                assert!(dx.abs() <= 1 && dy.abs() <= 1 && (dx, dy) != (0, 0));
                let (_, v) = r.glide(dx, dy);
                assert_eq!(k - kn, v);
                assert!(r.boden_ok(ix, iy, dx, dy, k, v));
            }
            Art::Steigen => {
                assert_eq!((ix, iy), (jx, jy));
                assert!(kn > k && (kn as f64) * p.hoehenstufe_m <= p.steigdecke_m + 1e-9);
            }
            Art::Warten => {
                assert!(stufen.zeit);
                assert_eq!(((ix, iy), k), ((jx, jy), kn));
                assert!(r.rate_bei(ix, iy, a.zeit_s - p.uhr_versatz_s) >= p.min_steigrate_ms, "Warten ohne Steigen");
            }
            Art::Start => panic!("Start mitten im Pfad"),
        }
    }
}

// ---------------------------------------------------------------- (1) Optimalitaet
#[test]
fn optimal_gegen_referenz_a_b_c_400_felder() {
    let (mut geloest, mut mit_steigen, mut ohne, mut sum_a, mut sum_b) = (0, 0, 0, 0usize, 0usize);
    for seed in 0..400u64 {
        let f = zufall(seed, false);
        // A und B ohne Reserve, C mit Reserve und Dominanz
        let ra = ref_zeit(&f, Stufen::A);
        let ea = rechne(&f, Stufen::A);
        gleich(ra, &ea, &format!("A seed {seed}"));
        let eb = rechne(&f, Stufen::B);
        gleich(ra, &eb, &format!("B seed {seed}"));
        sum_a += ea.expandiert;
        sum_b += eb.expandiert;
        let rc = ref_zeit(&f, Stufen::C);
        let ec = rechne(&f, Stufen::C);
        gleich(rc, &ec, &format!("C seed {seed}"));
        if ec.geloest() {
            geloest += 1;
            pfad_gueltig(&f, Stufen::C, &ec);
            if ec.pfad.iter().any(|x| x.art == Art::Steigen) {
                mit_steigen += 1;
            }
        } else {
            ohne += 1;
        }
        if ea.geloest() {
            pfad_gueltig(&f, Stufen::A, &ea);
        }
    }
    // Der Test ist nicht leer: viele Faelle loesbar, viele nicht, Steigphasen kommen vor.
    assert!(geloest >= 60 && ohne >= 40, "geloest {geloest}, ohne {ohne}");
    assert!(mit_steigen >= 10, "Steigphasen {mit_steigen}");
    println!("A-C: geloest {geloest}, ohne {ohne}, mit Steigen {mit_steigen}, Knoten A {sum_a}, B {sum_b}");
    assert!(sum_b <= sum_a, "B expandiert {sum_b} > A {sum_a}");
    assert!(sum_b < sum_a, "Heuristik spart nichts");
}

#[test]
fn optimal_stufe_d_gegen_schichtreferenz() {
    let (mut geloest, mut wartet) = (0, 0);
    for seed in 0..160u64 {
        let f = zufall(1000 + seed, true);
        let rd = ref_zeit(&f, Stufen::D);
        let ed = rechne(&f, Stufen::D);
        gleich(rd, &ed, &format!("D seed {seed}"));
        if ed.geloest() {
            geloest += 1;
            pfad_gueltig(&f, Stufen::D, &ed);
            if ed.pfad.iter().any(|x| x.art == Art::Steigen) {
                wartet += 1;
            }
        }
    }
    assert!(geloest >= 30, "geloest {geloest}");
    // Warten ist seit w12 nur im Steigen moeglich und selten optimal; abgedeckt durch die eigenen Warten-Tests.
    assert!(wartet >= 3, "Pfade mit Steigen {wartet}");
}

// ---------------------------------------------------------------- (2) Heuristik zulaessig
#[test]
fn heuristik_nie_groesser_als_wahre_restzeit() {
    let (mut geprueft, mut positiv, mut eng) = (0, 0, 0);
    for seed in 0..40u64 {
        let f = zufall(5000 + seed, false);
        let mut p = f.p;
        p.stufen = Stufen::A;
        let r = Ref::new(&p, &f.a, f.felder(), false);
        for iy in 0..f.a.gebiet.ny {
            for ix in 0..f.a.gebiet.nx {
                for k in [0, 3, 6, 9, 12, r.kmax].into_iter().filter(|&k| k <= r.kmax) {
                    let rest = r.dijkstra((ix, iy, k));
                    let h = heuristik(&f.p, (ix, iy), f.a.ziel);
                    if rest.is_finite() {
                        geprueft += 1;
                        assert!(h <= rest + 1e-9, "h {h} > Rest {rest} (seed {seed}, {ix},{iy},{k})");
                        if h > 0.0 {
                            positiv += 1;
                        }
                        if rest - h < 1e-6 {
                            eng += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(geprueft > 800 && positiv > 400, "{geprueft} {positiv}");
    assert!(eng > 20, "Heuristik nie auch nur annaehernd scharf: {eng}");
}

#[test]
fn heuristik_grenzfaelle() {
    let p = basis();
    assert_eq!(heuristik(&p, (2, 2), (2, 2)), 0.0);
    // zu starker Wind (nicht flugbar): Heuristik 0, gleitgeschwindigkeit None
    let mut q = p;
    q.wind = Wind { x_ms: 0.0, y_ms: 80.0 };
    assert_eq!(heuristik(&q, (0, 0), (5, 0)), 0.0);
    assert_eq!(gleitgeschwindigkeit(30.0, (0.0, 80.0), (1.0, 0.0)), None);
    // starker Gegenwind, aber Querwind kleiner als Fahrt: Summe <= 0 -> None
    assert_eq!(gleitgeschwindigkeit(30.0, (-40.0, 20.0), (1.0, 0.0)), None);
    // ohne Wind: v
    assert_eq!(gleitgeschwindigkeit(30.0, (0.0, 0.0), (0.0, 1.0)), Some(30.0));
}

// ---------------------------------------------------------------- (3) Dominanz
#[test]
fn dominanz_aendert_ergebnis_nicht() {
    let (mut sum_mit, mut sum_ohne) = (0usize, 0usize);
    for seed in 0..300u64 {
        let f = zufall(seed + 20000, false);
        let mit = rechne(&f, Stufen::C);
        let ohne = rechne(&f, Stufen { dominanz: false, ..Stufen::C });
        assert_eq!(mit.geloest(), ohne.geloest(), "seed {seed}");
        assert!((mit.gesamtzeit_s - ohne.gesamtzeit_s).abs() < 1e-6 || !mit.geloest(), "seed {seed}");
        assert!(mit.expandiert <= ohne.expandiert, "seed {seed}: {} > {}", mit.expandiert, ohne.expandiert);
        sum_mit += mit.expandiert;
        sum_ohne += ohne.expandiert;
    }
    println!("Dominanz A-C: Knoten mit {sum_mit}, ohne {sum_ohne}");
    assert!(sum_mit < sum_ohne, "Dominanz spart nichts: {sum_mit} vs {sum_ohne}");
}

#[test]
fn dominanz_stufe_d_aendert_ergebnis_nicht() {
    let (mut sum_mit, mut sum_ohne) = (0usize, 0usize);
    for seed in 0..120u64 {
        let f = zufall(seed + 30000, true);
        let mit = rechne(&f, Stufen::D);
        let ohne = rechne(&f, Stufen { dominanz: false, ..Stufen::D });
        assert_eq!(mit.geloest(), ohne.geloest(), "seed {seed}");
        assert!((mit.gesamtzeit_s - ohne.gesamtzeit_s).abs() < 1e-6 || !mit.geloest(), "seed {seed}");
        assert!(mit.expandiert <= ohne.expandiert, "seed {seed}");
        sum_mit += mit.expandiert;
        sum_ohne += ohne.expandiert;
    }
    assert!(sum_mit < sum_ohne);
}

// ---------------------------------------------------------------- (4) Luftlinie mit Wind
fn leer_fall(nx: i32, ny: i32, start: (i32, i32), ziel: (i32, i32), h: f64) -> Fall {
    let mut p = basis();
    p.steigdecke_m = 100.0;
    Fall {
        p,
        a: Aufgabe { gebiet: Gebiet { nx, ny }, start, start_hoehe_m: h, ziel },
        rew: None,
        land: None,
        terr: None,
        haz: None,
        conf: None,
    }
}

fn formel(p: &Parameter, dx: i32, dy: i32) -> f64 {
    let l = ((dx * dx + dy * dy) as f64).sqrt();
    let (ux, uy) = (dx as f64 / l, dy as f64 / l);
    let wu = p.wind.x_ms * ux + p.wind.y_ms * uy;
    let w2 = p.wind.x_ms.powi(2) + p.wind.y_ms.powi(2);
    let vg = wu + (wu * wu - w2 + p.polare.fahrt_ms.powi(2)).sqrt();
    l * p.gitter_m / vg
}

#[test]
fn ohne_feld_ist_luftlinie_mit_wind() {
    let winde = [(0.0, 0.0), (8.0, 0.0), (-8.0, 3.0), (2.0, -9.0), (10.0, 10.0)];
    let richtungen = [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, -1), (1, -1), (-1, 1)];
    for &(wx, wy) in &winde {
        for &(dx, dy) in &richtungen {
            let n = 5;
            let start = (if dx < 0 { n } else { 0 }, if dy < 0 { n } else { 0 });
            let ziel = (start.0 + dx * n, start.1 + dy * n);
            let mut f = leer_fall(n + 1, n + 1, start, ziel, 30000.0);
            f.p.wind = Wind { x_ms: wx, y_ms: wy };
            let erwartet = n as f64 * formel(&f.p, dx, dy);
            for st in [Stufen::A, Stufen::B, Stufen::C] {
                let e = rechne(&f, st);
                assert!((e.gesamtzeit_s - erwartet).abs() < 1e-6 * erwartet, "{st:?} {wx},{wy} {dx},{dy}: {} vs {erwartet}", e.gesamtzeit_s);
                assert_eq!(e.pfad.len(), n as usize + 1);
                assert!(e.pfad.iter().skip(1).all(|x| x.art == Art::Gleiten));
                assert_eq!(e.abbruch, Abbruch::Keiner);
            }
            // Stufe D: jede Kante auf Zeitstufen aufgerundet
            let mut p = f.p;
            p.stufen = Stufen::D;
            let e = plane(&p, &f.a, &f.felder(), None).unwrap();
            let schritte = (formel(&p, dx, dy) / p.zeitstufe_s - 1e-9).ceil().max(1.0);
            assert_eq!(e.gesamtzeit_s, n as f64 * schritte * p.zeitstufe_s);
        }
    }
}

#[test]
fn ohne_feld_ist_die_gerade_auch_im_freien_gitter_optimal() {
    // Ziel nicht auf einer Gitterrichtung: Zeit >= Luftlinie (Heuristik), und Rueckkehr Start==Ziel ist 0
    let f = leer_fall(8, 8, (0, 0), (7, 3), 30000.0);
    let e = rechne(&f, Stufen::C);
    let h = heuristik(&f.p, (0, 0), (7, 3));
    assert!(e.gesamtzeit_s >= h && e.gesamtzeit_s < h * 1.1);
    let g = leer_fall(3, 3, (1, 1), (1, 1), 500.0);
    let e = rechne(&g, Stufen::C);
    assert_eq!(e.gesamtzeit_s, 0.0);
    assert_eq!(e.pfad.len(), 1);
    assert_eq!(e.expandiert, 0);
}

// ---------------------------------------------------------------- Steigen: geschlossene Formel
fn steig_fall(rate: f64, conf: Option<f64>) -> Fall {
    let n = 9usize;
    let mut f = leer_fall(n as i32, 1, (0, 0), (n as i32 - 1, 0), 100.0);
    f.p.steigdecke_m = 2000.0;
    f.rew = Some(Rew { nx: n as i32, wert: (0..n).map(|i| if i == 0 { rate } else { 0.0 }).collect(), periode: None, sprung: None });
    f.conf = conf.map(|c| Conf(n as i32, vec![c; n]));
    f
}

#[test]
fn steigen_zeit_stimmt_mit_formel() {
    for (rate, c) in [(2.0, None), (3.0, Some(0.5)), (1.2, Some(1.0)), (2.0, Some(7.0))] {
        let f = steig_fall(rate, c);
        let p = &f.p;
        let (dauer, verl) = (formel(p, 1, 0), {
            let sink = p.polare.fahrt_ms / p.polare.gleitzahl;
            ((formel(p, 1, 0) * sink / p.hoehenstufe_m) - 1e-9).ceil() as i64
        });
        let k0 = (100.0 / p.hoehenstufe_m) as i64;
        let noetig = 8 * verl - k0; // Stufen, die mindestens gestiegen werden muessen
        assert!(noetig > 0);
        let eff = rate * c.unwrap_or(1.0).clamp(0.0, 1.0);
        let erwartet = 8.0 * dauer + p.zentrierverlust_s + noetig as f64 * p.hoehenstufe_m / eff;
        for st in [Stufen::A, Stufen::B, Stufen::C] {
            let e = rechne(&f, st);
            assert!((e.gesamtzeit_s - erwartet).abs() < 1e-6, "{st:?} rate {rate}: {} vs {erwartet}", e.gesamtzeit_s);
            assert_eq!(e.pfad.iter().filter(|x| x.art == Art::Steigen).count(), 1);
        }
    }
    // Vertrauen 0 oder Rate unter Mindeststeigrate: kein Steigen, keine Loesung
    assert!(!rechne(&steig_fall(2.0, Some(0.0)), Stufen::C).geloest());
    assert!(!rechne(&steig_fall(0.4, None), Stufen::C).geloest());
    // Steigdecke zu niedrig: keine Loesung
    let mut f = steig_fall(2.0, None);
    f.p.steigdecke_m = 150.0;
    assert!(!rechne(&f, Stufen::C).geloest());
}

// ---------------------------------------------------------------- (5) Ablehnungen
#[test]
fn aussenlande_reserve_lehnt_ab() {
    // 9x1, Landeplatz nur am Start (ix 0); ohne Reserve erreicht der Flug das Ziel, mit Reserve nicht.
    let mut f = leer_fall(9, 1, (0, 0), (8, 0), 300.0);
    f.p.hoehenstufe_m = 10.0;
    f.p.aussenlande_reserve_m = 0.0;
    f.p.bodenabstand_m = 0.0;
    f.land = Some(Land(9, (0..9).map(|i| i == 0).collect()));
    let ohne = rechne(&f, Stufen { reserve: false, ..Stufen::C });
    assert!(ohne.geloest());
    let mit = rechne(&f, Stufen::C);
    assert!(!mit.geloest(), "Reserve haette ablehnen muessen");
    assert_eq!(mit.abbruch, Abbruch::Keiner);
    assert_eq!(mit.gesamtzeit_s, KEINE_LOESUNG);
    // Landeplatz auch am Ziel: wieder loesbar
    f.land = Some(Land(9, (0..9).map(|i| i == 0 || i == 8).collect()));
    let mit2 = rechne(&f, Stufen::C);
    assert!(mit2.geloest());
    assert!((mit2.gesamtzeit_s - ohne.gesamtzeit_s).abs() < 1e-9);
    // Start selbst ohne Reserve-Hoehe: keine Loesung, auch fuer Start == Ziel
    f.a.start_hoehe_m = 0.0;
    f.land = Some(Land(9, (0..9).map(|i| i == 8).collect()));
    assert!(!rechne(&f, Stufen::C).geloest());
}

#[test]
fn reserve_erzwingt_umweg_ueber_steigen() {
    // Reserve verlangt Hoehe fuer den Rueckweg; Steigen am Start macht die Strecke loesbar, kostet aber Zeit.
    let mut f = leer_fall(9, 1, (0, 0), (8, 0), 300.0);
    f.p.hoehenstufe_m = 10.0;
    f.p.aussenlande_reserve_m = 0.0;
    f.p.bodenabstand_m = 0.0;
    f.p.steigdecke_m = 3000.0;
    f.land = Some(Land(9, (0..9).map(|i| i == 0).collect()));
    f.rew = Some(Rew { nx: 9, wert: (0..9).map(|i| if i == 0 { 2.0 } else { 0.0 }).collect(), periode: None, sprung: None });
    let ohne = rechne(&f, Stufen { reserve: false, ..Stufen::C });
    let mit = rechne(&f, Stufen::C);
    assert!(ohne.geloest() && mit.geloest());
    assert!(mit.gesamtzeit_s > ohne.gesamtzeit_s + 50.0);
    assert!(mit.pfad.iter().any(|x| x.art == Art::Steigen));
    pfad_gueltig(&f, Stufen::C, &mit);
}

#[test]
fn gefahr_und_bodenabstand_lehnen_ab() {
    // Gefahr nur am Kantenmittelpunkt (500, 0): Kante 0 -> 1 gesperrt
    struct MitteGesperrt;
    impl HazardField for MitteGesperrt {
        fn gesperrt(&self, o: Punkt, _t: f64) -> bool {
            (o.x - 500.0).abs() < 1.0 && o.y == 0.0
        }
    }
    let f = leer_fall(2, 1, (0, 0), (1, 0), 5000.0);
    assert!(rechne(&f, Stufen::C).geloest());
    let m = MitteGesperrt;
    let fe = Felder { gefahr: Some(&m), ..Felder::default() };
    let e = plane(&f.p, &f.a, &fe, None).unwrap();
    assert!(!e.geloest());
    // Gefahr am Zielknoten
    let f2 = Fall { haz: Some(Haz(vec![(1, 0, 0.0, 1e18)])), ..leer_fall(2, 1, (0, 0), (1, 0), 5000.0) };
    assert!(!rechne(&f2, Stufen::C).geloest());
    // Gefahr am Startknoten
    let f3 = Fall { haz: Some(Haz(vec![(0, 0, 0.0, 1e18)])), ..leer_fall(2, 1, (0, 0), (1, 0), 5000.0) };
    assert!(!rechne(&f3, Stufen::C).geloest());
    // Gefahr im Weg, Umweg im 3er-Gitter ist langsamer
    let direkt = rechne(&leer_fall(3, 3, (0, 1), (2, 1), 5000.0), Stufen::C);
    let f4 = Fall { haz: Some(Haz(vec![(1, 1, 0.0, 1e18)])), ..leer_fall(3, 3, (0, 1), (2, 1), 5000.0) };
    let um = rechne(&f4, Stufen::C);
    assert!(um.geloest() && um.gesamtzeit_s > direkt.gesamtzeit_s);
    assert!(um.pfad.iter().all(|x| (x.x, x.y) != (1000.0, 1000.0)));

    // Bodenabstand: Huegel nur am Kantenmittelpunkt
    struct Huegel(f64);
    impl TerrainField for Huegel {
        fn hoehe(&self, o: Punkt) -> f64 {
            if (o.x - 500.0).abs() < 1.0 && o.y == 0.0 { self.0 } else { 0.0 }
        }
    }
    let mut g = leer_fall(2, 1, (0, 0), (1, 0), 900.0);
    g.p.bodenabstand_m = 100.0;
    let h = Huegel(1000.0);
    let fe = Felder { gelaende: Some(&h), ..Felder::default() };
    assert!(!plane(&g.p, &g.a, &fe, None).unwrap().geloest());
    g.a.start_hoehe_m = 1250.0; // Mittelpunkt liegt knapp ueber 1100 + Verlust
    assert!(plane(&g.p, &g.a, &fe, None).unwrap().geloest());
    let h2 = Huegel(1000.0);
    g.a.start_hoehe_m = 1099.0; // am Start 1099 >= 0+100, Mitte 1099 - ~13 < 1100
    let fe2 = Felder { gelaende: Some(&h2), ..Felder::default() };
    assert!(!plane(&g.p, &g.a, &fe2, None).unwrap().geloest());
    // Start unter Bodenabstand
    let mut s = leer_fall(2, 1, (0, 0), (1, 0), 50.0);
    s.p.bodenabstand_m = 100.0;
    s.terr = Some(Terr(2, vec![0.0, 0.0]));
    assert!(!rechne(&s, Stufen::C).geloest());
    // Mindestankunftshoehe: ohne Steigen nicht erreichbar
    let mut m = leer_fall(2, 1, (0, 0), (1, 0), 500.0);
    m.p.min_ankunft_m = 600.0;
    assert!(!rechne(&m, Stufen::C).geloest());
    m.p.min_ankunft_m = 300.0;
    assert!(rechne(&m, Stufen::C).geloest());
}

// ---------------------------------------------------------------- Zeitdimension
#[test]
fn stufe_d_wartet_auf_freigabe_und_steigen() {
    // Einziger Weg ist bis t = 1200 s gesperrt: A-C finden nichts (kein Warten), D wartet.
    let mut f = leer_fall(3, 1, (0, 0), (2, 0), 3000.0);
    f.haz = Some(Haz(vec![(1, 0, 0.0, 1200.0)]));
    assert!(!rechne(&f, Stufen::C).geloest());
    // w12: Warten haelt die Hoehe nur in Steigen am Warteort; ohne Steigen waere es Schweben (siehe Test unten)
    f.rew = Some(Rew { nx: 3, wert: vec![2.0, 0.0, 0.0], periode: None, sprung: None });
    let d = rechne(&f, Stufen::D);
    assert!(d.geloest());
    assert!(d.pfad.iter().any(|x| x.art == Art::Warten));
    let frei = formel(&f.p, 2, 0) / 2.0 * 2.0; // zwei Kanten in Metern/Zeit
    assert!(d.gesamtzeit_s >= 1200.0 && d.gesamtzeit_s < 1200.0 + frei + 300.0);
    pfad_gueltig(&f, Stufen::D, &d);
    // Zeitabhaengiges Steigen (w12 umgebaut, Warten nur im Steigen): am Start 0.6 m/s bis 600 s, danach 3 m/s.
    // (Im schwachen Steigen steigt der Planer schon vor 600 s statt zu warten; Warten lohnt nur bei Sperren, siehe oben.)
    let mut g = steig_fall(2.0, None);
    g.rew = Some(Rew { nx: 9, wert: (0..9).map(|i| if i == 0 { 0.6 } else { 0.0 }).collect(), periode: None, sprung: Some(600.0) });
    let e0 = rechne(&g, Stufen::D);
    assert!(e0.geloest());
    assert!(e0.pfad.iter().any(|x| x.art == Art::Steigen));
    pfad_gueltig(&g, Stufen::D, &e0);
    // Uhr-Versatz 600: Start schon im starken Steigen -> kein Warten, schneller; Uhrzeit der Pfadpunkte enthaelt den Versatz
    g.p.uhr_versatz_s = 600.0;
    let e = rechne(&g, Stufen::D);
    assert!(e.geloest());
    assert!(e.gesamtzeit_s < e0.gesamtzeit_s);
    assert!(e.pfad.iter().all(|x| x.art != Art::Warten));
    assert_eq!(e.pfad[0].zeit_s, 600.0);
}

// w12: Fehler im neuen Planer (Vergleich mit dem alten Planer, berichte/w12_vergleich.md): die Wartekante hielt die Hoehe
// auch dort, wo es gar kein Steigen gibt (ein Segelflugzeug kann nicht schweben). Alt: Warten nur bei Steigen > 0.
#[test]
fn warten_nur_im_steigen_w12() {
    // Einziger Weg bis t = 1200 s gesperrt, am Warteort KEIN Steigen: Warten darf die Hoehe nicht halten -> keine Loesung.
    let mut f = leer_fall(3, 1, (0, 0), (2, 0), 3000.0);
    f.haz = Some(Haz(vec![(1, 0, 0.0, 1200.0)]));
    let d = rechne(&f, Stufen::D);
    assert!(!d.geloest(), "Warten ohne Steigen darf nicht gehen");
    assert!(d.pfad.iter().all(|x| x.art != Art::Warten));
    // Mit Steigen (>= Mindeststeigen) am Warteort geht es.
    f.rew = Some(Rew { nx: 3, wert: vec![2.0, 0.0, 0.0], periode: None, sprung: None });
    assert!(rechne(&f, Stufen::D).geloest());
    // Zu schwaches Steigen (unter Mindeststeigen) zaehlt nicht.
    f.rew = Some(Rew { nx: 3, wert: vec![0.3, 0.0, 0.0], periode: None, sprung: None });
    assert!(!rechne(&f, Stufen::D).geloest());
}

#[test]
fn zeithorizont_begrenzt() {
    let mut f = leer_fall(9, 1, (0, 0), (8, 0), 30000.0);
    f.p.zeithorizont_s = 100.0;
    assert!(!rechne(&f, Stufen::C).geloest());
    f.p.zeithorizont_s = 10_000.0;
    assert!(rechne(&f, Stufen::C).geloest());
}

// ---------------------------------------------------------------- (6) Knotengrenze, Marke, Fehler
#[test]
fn knotengrenze_und_marke() {
    let mut f = leer_fall(9, 9, (0, 0), (8, 8), 30000.0);
    f.p.stufen = Stufen::A;
    f.p.knotengrenze = 3;
    let e = plane(&f.p, &f.a, &f.felder(), None).unwrap();
    assert!(!e.geloest());
    assert_eq!(e.abbruch, Abbruch::Knotengrenze);
    assert_eq!(e.expandiert, 3);
    assert_eq!(e.gesamtzeit_s, KEINE_LOESUNG);
    assert!(e.pfad.is_empty());
    f.p.knotengrenze = 1_000_000;
    let ok = plane(&f.p, &f.a, &f.felder(), None).unwrap();
    assert!(ok.geloest() && ok.abbruch == Abbruch::Keiner && ok.expandiert > 3);
    // Grenze genau = noetige Zahl Expansionen reicht, eine weniger nicht
    f.p.knotengrenze = ok.expandiert;
    assert!(plane(&f.p, &f.a, &f.felder(), None).unwrap().geloest());
    f.p.knotengrenze = ok.expandiert - 1;
    assert_eq!(plane(&f.p, &f.a, &f.felder(), None).unwrap().abbruch, Abbruch::Knotengrenze);
    // Marke
    f.p.knotengrenze = 1_000_000;
    let aufrufe = Cell::new(0);
    let marke = || {
        aufrufe.set(aufrufe.get() + 1);
        aufrufe.get() > 5
    };
    let e = plane(&f.p, &f.a, &f.felder(), Some(&marke)).unwrap();
    assert_eq!(e.abbruch, Abbruch::Marke);
    assert_eq!(e.expandiert, 5);
    assert!(!e.geloest());
    let nie = || false;
    assert!(plane(&f.p, &f.a, &f.felder(), Some(&nie)).unwrap().geloest());
}

#[test]
fn ungueltige_eingaben() {
    let f = leer_fall(3, 3, (0, 0), (2, 2), 1000.0);
    let fehler = |mut p: Parameter, a: Aufgabe| {
        p.stufen = Stufen::C;
        plane(&p, &a, &Felder::default(), None).unwrap_err()
    };
    let mut p = f.p;
    p.hoehenstufe_m = 0.0;
    assert_eq!(fehler(p, f.a), PlanerFehler::Hoehenstufe);
    let mut p = f.p;
    p.gitter_m = -1.0;
    assert_eq!(fehler(p, f.a), PlanerFehler::Gitter);
    let mut p = f.p;
    p.zeitstufe_s = 0.0;
    assert_eq!(fehler(p, f.a), PlanerFehler::Zeitstufe);
    let mut p = f.p;
    p.min_steigrate_ms = 0.0;
    assert_eq!(fehler(p, f.a), PlanerFehler::Steigrate);
    for mutiere in [|p: &mut Parameter| p.polare.gleitzahl = 0.0, |p: &mut Parameter| p.polare.sinkfaktor = 0.0, |p: &mut Parameter| p.wind = Wind { x_ms: 40.0, y_ms: 0.0 }] {
        let mut p = f.p;
        mutiere(&mut p);
        assert_eq!(fehler(p, f.a), PlanerFehler::Polare);
    }
    let mut a = f.a;
    a.gebiet = Gebiet { nx: 0, ny: 3 };
    assert_eq!(fehler(f.p, a), PlanerFehler::Gebiet);
    let mut a = f.a;
    a.start = (3, 0);
    assert_eq!(fehler(f.p, a), PlanerFehler::StartAusserhalb);
    let mut a = f.a;
    a.start = (0, -1);
    assert_eq!(fehler(f.p, a), PlanerFehler::StartAusserhalb);
    let mut a = f.a;
    a.ziel = (0, 3);
    assert_eq!(fehler(f.p, a), PlanerFehler::ZielAusserhalb);
    let mut a = f.a;
    a.start_hoehe_m = -5.0;
    assert_eq!(fehler(f.p, a), PlanerFehler::StartHoehe);
    let mut a = f.a;
    a.start_hoehe_m = f64::NAN;
    assert_eq!(fehler(f.p, a), PlanerFehler::StartHoehe);
    // Standardparameter sind gueltig und loesen eine kleine Aufgabe
    let d = Parameter { steigdecke_m: 3000.0, ..Parameter::default() };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 3 }, start: (0, 0), start_hoehe_m: 2500.0, ziel: (2, 2) };
    assert!(plane(&d, &a, &Felder::default(), None).unwrap().geloest());
}

// ---------------------------------------------------------------- (7) Zwischenspeicher
#[test]
fn zwischenspeicher_gleich_neurechnen() {
    let mut z = Zwischenspeicher::new();
    assert!(z.is_empty());
    let mut treffer_erwartet = 0;
    for seed in 0..60u64 {
        let f = zufall(seed + 40000, false);
        let fe = f.felder();
        let frisch = plane(&f.p, &f.a, &fe, None).unwrap();
        z.leeren();
        let erst = z.plane(&f.p, &f.a, &fe, None).unwrap();
        assert_eq!(erst, frisch, "seed {seed}");
        let zweit = z.plane(&f.p, &f.a, &fe, None).unwrap();
        assert_eq!(zweit, frisch, "seed {seed}");
        treffer_erwartet += 1;
        assert_eq!(z.len(), 1);
    }
    assert_eq!(z.treffer, treffer_erwartet);
    assert_eq!(z.fehlgriffe, 60);

    // Randbedingungen aendern -> geleert und neu gerechnet
    let f = zufall(40001, false);
    let fe = f.felder();
    let mut z = Zwischenspeicher::new();
    let a1 = z.plane(&f.p, &f.a, &fe, None).unwrap();
    let mut p2 = f.p;
    p2.polare.gleitzahl += 5.0;
    let a2 = z.plane(&p2, &f.a, &fe, None).unwrap();
    assert_eq!(z.len(), 1);
    assert_eq!(z.fehlgriffe, 2);
    assert_eq!(a2, plane(&p2, &f.a, &fe, None).unwrap());
    let _ = a1;
    // andere Stunde = anderer Schluessel
    let mut p3 = p2;
    p3.uhr_versatz_s = 7200.0;
    let _ = z.plane(&p3, &f.a, &fe, None).unwrap();
    assert_eq!(z.len(), 1); // Randbedingung (Versatz) geaendert: geleert, neu
    // Abbruch wird nicht gespeichert
    let mut g = leer_fall(9, 9, (0, 0), (8, 8), 30000.0);
    g.p.knotengrenze = 2;
    let mut z = Zwischenspeicher::new();
    let e = z.plane(&g.p, &g.a, &g.felder(), None).unwrap();
    assert_eq!(e.abbruch, Abbruch::Knotengrenze);
    assert!(z.is_empty());
    // Fehler werden durchgereicht
    g.a.start = (99, 0);
    assert_eq!(z.plane(&g.p, &g.a, &g.felder(), None).unwrap_err(), PlanerFehler::StartAusserhalb);
    // zweite Aufgabe im selben Speicher: gleiche Randbedingungen, anderer Schluessel
    let h = leer_fall(4, 4, (0, 0), (3, 3), 9000.0);
    let h2 = leer_fall(4, 4, (0, 0), (3, 2), 9000.0);
    let mut z = Zwischenspeicher::new();
    let x = z.plane(&h.p, &h.a, &h.felder(), None).unwrap();
    let y = z.plane(&h2.p, &h2.a, &h2.felder(), None).unwrap();
    assert_eq!(z.len(), 2);
    assert_ne!(x.gesamtzeit_s, y.gesamtzeit_s);
    assert_eq!(z.plane(&h.p, &h.a, &h.felder(), None).unwrap(), x);
    assert_eq!(z.treffer, 1);
}
