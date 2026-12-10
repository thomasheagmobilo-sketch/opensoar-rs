// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w13 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Tests der exakten Referenz (Pareto-Etiketten, `reward::referenz`) und des genauen Planers (`Genau::exakt`).
// Beide sind unabhaengig voneinander geschrieben (Referenz: Dijkstra ueber Etiketten, Planer: A* mit
// Restbedarfs-Heuristik) und muessen auf Zufallsfeldern dieselbe Zeit liefern. Dazu Handrechnungen,
// "exakt nie schlechter als der Planer mit Hoehenstufen" und eine Pfadpruefung.

use engine_route::reward::*;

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


// ---------------------------------------------------------------- Tests
const GENAU_KOMBIS: [(bool, bool, bool); 4] = [(false, false, false), (true, false, false), (true, true, true), (false, false, true)];

fn mit_genau(p: &Parameter, k: (bool, bool, bool), exakt: bool) -> Parameter {
    Parameter { genau: Genau { exakt, direktkante: k.0, delfin: k.1, reserve_luftlinie: k.2, zeit_exakt: false, drift: false, ..Genau::default() }, ..*p }
}

fn nah(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + a.abs().max(b.abs()))
}

/// Handrechnung 1: freies Gleiten ohne Hindernisse, Zeit = Weg / Bodengeschwindigkeit.
#[test]
fn hand_freies_gleiten() {
    let mut p = basis();
    p.genau.exakt = true;
    p.zentrierverlust_s = 0.0;
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 300.0, ziel: (2, 0) };
    let f = Felder { reward: None, landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let e = plane(&p, &a, &f, None).unwrap();
    assert!(e.geloest());
    assert!(nah(e.gesamtzeit_s, 2.0 * G / 30.0), "{}", e.gesamtzeit_s);
    let r = referenz(&p, &a, &f, None, 1_000_000).unwrap();
    assert!(r.vollstaendig && nah(r.gesamtzeit_s, e.gesamtzeit_s));
}

/// Handrechnung 2: zu wenig Hoehe, Steigen am Start (2 m/s) bis genau der Verlust gedeckt ist.
#[test]
fn hand_steigen_am_start() {
    let mut p = basis();
    p.genau.exakt = true;
    p.zentrierverlust_s = 0.0;
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![2.0, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let verlust = 2.0 * G / p.polare.gleitzahl; // Gleitzahl-Verlust ueber 2 km
    let soll = 2.0 * G / 30.0 + verlust / 2.0;
    let e = plane(&p, &a, &f, None).unwrap();
    assert!(nah(e.gesamtzeit_s, soll), "{} soll {}", e.gesamtzeit_s, soll);
    let r = referenz(&p, &a, &f, None, 1_000_000).unwrap();
    assert!(nah(r.gesamtzeit_s, soll), "ref {} soll {}", r.gesamtzeit_s, soll);
    assert!(e.pfad.iter().any(|q| q.art == Art::Steigen));
}

/// Referenz und genauer Planer liefern auf Zufallsfeldern dieselbe Zeit (je vier Modellvarianten).
#[test]
fn referenz_gleich_planer_exakt() {
    let (mut geloest, mut ungeloest) = (0, 0);
    for seed in 0..250u64 {
        let fall = zufall(seed, false);
        let f = fall.felder();
        for k in GENAU_KOMBIS {
            // Die Referenz kennt die Steigdecke nicht (siehe referenz.rs); fuer den Gleichheitstest wird sie ausgeschaltet.
            let p = Parameter { steigdecke_m: 1e9, ..mit_genau(&fall.p, k, true) };
            let e = plane(&p, &fall.a, &f, None).unwrap();
            let r = referenz(&p, &fall.a, &f, None, 4_000_000).unwrap();
            assert!(r.vollstaendig, "Referenz unvollstaendig, Seed {seed}");
            assert_eq!(e.geloest(), r.gesamtzeit_s != KEINE_LOESUNG, "Seed {seed} {k:?}: Planer {} Referenz {}", e.gesamtzeit_s, r.gesamtzeit_s);
            if e.geloest() {
                assert!(nah(e.gesamtzeit_s, r.gesamtzeit_s), "Seed {seed} {k:?}: Planer {} Referenz {}", e.gesamtzeit_s, r.gesamtzeit_s);
                geloest += 1;
            } else {
                ungeloest += 1;
            }
        }
    }
    assert!(geloest > 300 && ungeloest > 30, "Zufallsfelder zu einseitig: {geloest} geloest, {ungeloest} ungeloest");
}

/// Der exakte Planer ist nie schlechter als der Planer mit Hoehenstufen (dessen Loesung ist im exakten Modell zulaessig)
/// und findet jede Loesung, die der Stufenplaner findet.
#[test]
fn exakt_nie_schlechter_als_stufen() {
    let mut besser = 0;
    for seed in 0..250u64 {
        let fall = zufall(seed, false);
        let f = fall.felder();
        let alt = plane(&fall.p, &fall.a, &f, None).unwrap();
        let neu = plane(&mit_genau(&fall.p, (false, false, false), true), &fall.a, &f, None).unwrap();
        if alt.geloest() {
            assert!(neu.geloest(), "Seed {seed}: Stufenplaner findet, exakt nicht");
            assert!(neu.gesamtzeit_s <= alt.gesamtzeit_s + 1e-6, "Seed {seed}: exakt {} Stufen {}", neu.gesamtzeit_s, alt.gesamtzeit_s);
            if neu.gesamtzeit_s < alt.gesamtzeit_s - 1e-6 {
                besser += 1;
            }
        }
    }
    assert!(besser > 20, "exakt war nur {besser}-mal besser: Test misst nichts");
}

/// Pfadpruefung: Anfang/Ende, Zeit steigt, Zielzeit stimmt, Knoten ueber Gelaende, nicht in Sperrzonen, Hoehe >= 0.
#[test]
fn exakt_pfad_gueltig() {
    let mut gesehen = 0;
    for seed in 0..250u64 {
        let fall = zufall(seed, false);
        let f = fall.felder();
        let p = mit_genau(&fall.p, (false, false, false), true);
        let e = plane(&p, &fall.a, &f, None).unwrap();
        if !e.geloest() {
            continue;
        }
        gesehen += 1;
        let first = e.pfad.first().unwrap();
        let last = e.pfad.last().unwrap();
        assert_eq!((zelle(Punkt { x: first.x, y: first.y })), fall.a.start, "Seed {seed}");
        assert_eq!((zelle(Punkt { x: last.x, y: last.y })), fall.a.ziel, "Seed {seed}");
        assert!(nah(last.zeit_s, e.gesamtzeit_s), "Seed {seed}");
        let mut t = -1.0;
        for q in &e.pfad {
            assert!(q.zeit_s >= t - 1e-9, "Seed {seed}: Zeit faellt");
            t = q.zeit_s;
            assert!(q.hoehe_m >= -1e-6, "Seed {seed}: Hoehe < 0");
            let o = Punkt { x: q.x, y: q.y };
            if let Some(g) = &fall.terr
                && q.art != Art::Start
            {
                assert!(q.hoehe_m >= g.hoehe(o) + fall.p.bodenabstand_m - 1e-6, "Seed {seed}: Knoten unter Gelaende");
            }
            if let Some(h) = &fall.haz {
                assert!(!h.gesperrt(o, q.zeit_s), "Seed {seed}: Knoten in Sperrzone");
            }
        }
    }
    assert!(gesehen > 100, "zu wenige loesbare Faelle: {gesehen}");
}

/// Modellschalter wirken: Direktkante und Delfin machen die Zeit nie laenger, Gitterweg-Reserve nie kuerzer als Luftlinie.
#[test]
fn modellschalter_monoton() {
    let (mut kuerzer_direkt, mut kuerzer_delfin) = (0, 0);
    for seed in 0..250u64 {
        let fall = zufall(seed, false);
        let f = fall.felder();
        let z = |k: (bool, bool, bool)| referenz(&Parameter { steigdecke_m: 1e9, ..mit_genau(&fall.p, k, true) }, &fall.a, &f, None, 4_000_000).unwrap().gesamtzeit_s;
        let (n, d, dd) = (z((false, false, false)), z((true, false, false)), z((true, true, false)));
        if n != KEINE_LOESUNG {
            assert!(d <= n + 1e-6, "Seed {seed}: Direktkante laenger");
        }
        if d != KEINE_LOESUNG {
            assert!(dd <= d + 1e-6, "Seed {seed}: Delfin laenger");
        }
        if d < n - 1e-6 {
            kuerzer_direkt += 1;
        }
        if dd < d - 1e-6 {
            kuerzer_delfin += 1;
        }
        let luft = z((false, false, true));
        if n != KEINE_LOESUNG {
            assert!(luft <= n + 1e-6, "Seed {seed}: Luftlinien-Reserve strenger als Gitterweg");
        }
    }
    assert!(kuerzer_direkt > 10 && kuerzer_delfin > 5, "Schalter ohne Wirkung: {kuerzer_direkt} {kuerzer_delfin}");
}

/// Zeitstufen und exakte Referenz schliessen sich aus (die Referenz gilt nur fuer zeitunabhaengige Felder).
#[test]
fn exakt_mit_zeitstufe_wird_abgelehnt() {
    let mut p = basis();
    p.stufen = Stufen::D;
    p.genau.exakt = true;
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 300.0, ziel: (2, 0) };
    let f = Felder { reward: None, landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    assert!(matches!(plane(&p, &a, &f, None), Err(PlanerFehler::ExaktMitZeit)));
}

/// Hebel a (Stufe D): mit `zeit_exakt` wird die Kantendauer nicht auf Zeitstufen aufgerundet.
#[test]
fn hand_zeit_exakt_stufe_d() {
    let mut p = basis();
    p.stufen = Stufen::D;
    p.zeitstufe_s = 120.0;
    p.zentrierverlust_s = 0.0;
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 300.0, ziel: (2, 0) };
    let f = Felder { reward: None, landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let alt = plane(&p, &a, &f, None).unwrap();
    assert!(nah(alt.gesamtzeit_s, 240.0), "Stufen: {}", alt.gesamtzeit_s); // zwei Kanten je auf 120 s aufgerundet
    p.genau.zeit_exakt = true;
    let neu = plane(&p, &a, &f, None).unwrap();
    assert!(nah(neu.gesamtzeit_s, 2.0 * G / 30.0), "exakt: {}", neu.gesamtzeit_s);
}

/// Hebel a: mit exakten Sekunden ist Stufe D nie schlechter und findet alles, was ohne gefunden wird (zeitunabhaengige Felder; bei zeitabhaengigen tastet die Stufenrechnung die Felder an anderen Zeiten ab, ein 1:1-Vergleich ist dort nicht moeglich).
#[test]
fn zeit_exakt_nie_schlechter() {
    let mut besser = 0;
    for seed in 0..150u64 {
        let mut fall = zufall(seed, false);
        fall.p.stufen = Stufen::D;
        fall.p.zeitstufe_s = 120.0;
        let f = fall.felder();
        let alt = plane(&fall.p, &fall.a, &f, None).unwrap();
        let neu = plane(&Parameter { genau: Genau { zeit_exakt: true, ..Genau::default() }, ..fall.p }, &fall.a, &f, None).unwrap();
        if alt.geloest() {
            assert!(neu.geloest(), "Seed {seed}: ohne zeit_exakt geloest, mit nicht");
            assert!(neu.gesamtzeit_s <= alt.gesamtzeit_s + 1e-6, "Seed {seed}: {} > {}", neu.gesamtzeit_s, alt.gesamtzeit_s);
            if neu.gesamtzeit_s < alt.gesamtzeit_s - 1e-6 {
                besser += 1;
            }
        }
    }
    assert!(besser > 30, "zeit_exakt war nur {besser}-mal besser");
}

/// Handrechnung 3: Steigrate 0,3 m/s liegt unter der Mindeststeigrate (0,5): dort wird nicht gestiegen, also keine Loesung.
#[test]
fn hand_mindeststeigrate() {
    let mut p = basis();
    p.genau.exakt = true;
    p.zentrierverlust_s = 0.0;
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![0.3, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let e = plane(&p, &a, &f, None).unwrap();
    assert!(!e.geloest(), "unter Mindeststeigrate darf nicht gestiegen werden: {}", e.gesamtzeit_s);
    let r = referenz(&p, &a, &f, None, 1_000_000).unwrap();
    assert!(r.gesamtzeit_s == KEINE_LOESUNG);
}
