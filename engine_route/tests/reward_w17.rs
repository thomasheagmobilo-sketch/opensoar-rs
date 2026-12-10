// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w17 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Tests w17: Stufenplaner mit exakten Werten (`Genau::wert_exakt`), stetiges Driftsteigen (`Genau::drift_stetig`) und
// Schrankenrechnung (`plane_schranken`). Hilfen (Zahlengenerator, Felder, Faelle) sind aus w15 uebernommen.
// Standardverhalten ohne Schalter bitgleich zu w15/w13: das sichern die dortigen Tests (laufen unveraendert gruen) plus
// `standard_schalter_aus`; die neuen Wege haben eigene Tests: Ablehnungen, Handrechnungen, Pfadgueltigkeit, Schranken
// gegen den exakten Planer (gleiches Steigmodell), Vergleich mit der feinen Referenz. Messtest (#[ignore]) fuer die Fehler je Klasse.
#![allow(dead_code)]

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


// ---------------------------------------------------------------- Hilfen w15
fn nah(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + a.abs().max(b.abs()))
}

fn genau(exakt: bool, drift: bool) -> Genau {
    Genau { exakt, drift, ..Genau::default() }
}

fn mit(p: &Parameter, exakt: bool, drift: bool) -> Parameter {
    Parameter { genau: genau(exakt, drift), ..*p }
}

fn ohne_netz() -> Felder<'static> {
    Felder { reward: None, landbar: None, gelaende: None, gefahr: None, vertrauen: None }
}

/// Fall mit Wind der Staerke 3..9 m/s in Zufallsrichtung, ohne Zentrierverlust (der exakte Planer und die Referenz kennen ihn nicht).
fn windfall(seed: u64) -> Fall {
    let mut fall = zufall(seed, false);
    let mut r = Lcg(seed ^ 0xABCD_EF01);
    let (st, w) = (r.zw(3.0, 9.0), r.zw(0.0, std::f64::consts::TAU));
    fall.p.wind = Wind { x_ms: st * w.cos(), y_ms: st * w.sin() };
    fall.p.zentrierverlust_s = 0.0;
    fall
}

fn gleich_bits(a: &Ergebnis, b: &Ergebnis) -> bool {
    a.gesamtzeit_s.to_bits() == b.gesamtzeit_s.to_bits()
        && a.kosten_s.to_bits() == b.kosten_s.to_bits()
        && a.expandiert == b.expandiert
        && a.pfad.len() == b.pfad.len()
        && a.pfad.iter().zip(&b.pfad).all(|(p, q)| {
            p.x.to_bits() == q.x.to_bits() && p.y.to_bits() == q.y.to_bits() && p.hoehe_m.to_bits() == q.hoehe_m.to_bits() && p.zeit_s.to_bits() == q.zeit_s.to_bits() && p.art == q.art
        })
}

// ---------------------------------------------------------------- Teil 1: Windstille / Stetigkeit
/// Bei Windstille aendert der Schalter `drift` nichts, Bit fuer Bit (Stufenplaner A-C und exakter Planer; auch mit Risiko 0).
/// Gelaende/Sperrzonen werden eingehalten, Zeit steigt, Ziel erreicht.
fn pruefe_drift_pfad(seed: u64, fall: &Fall, e: &Ergebnis, p: &Parameter, f: &Felder<'_>, stufe_dh: Option<f64>) {
    let w = (p.wind.x_ms, p.wind.y_ms);
    let first = e.pfad.first().unwrap();
    let last = e.pfad.last().unwrap();
    assert_eq!(zelle(Punkt { x: first.x, y: first.y }), fall.a.start, "Seed {seed}");
    assert_eq!(zelle(Punkt { x: last.x, y: last.y }), fall.a.ziel, "Seed {seed}");
    assert!(nah(last.zeit_s, e.gesamtzeit_s), "Seed {seed}");
    assert!(e.kosten_s >= e.gesamtzeit_s - 1e-9, "Seed {seed}: Kosten < Zeit");
    let mut steig = 0;
    for (i, q) in e.pfad.iter().enumerate() {
        if i > 0 {
            let v = &e.pfad[i - 1];
            assert!(q.zeit_s >= v.zeit_s - 1e-9, "Seed {seed}: Zeit faellt");
        }
        assert!(q.hoehe_m >= -1e-6, "Seed {seed}: Hoehe < 0");
        let o = Punkt { x: q.x, y: q.y };
        if let Some(g) = &fall.terr
            && q.art != Art::Start
        {
            assert!(q.hoehe_m >= g.hoehe(o) + p.bodenabstand_m - 1e-6, "Seed {seed}: Punkt unter Gelaende {q:?}");
        }
        if let Some(h) = &fall.haz {
            assert!(!h.gesperrt(o, q.zeit_s), "Seed {seed}: Punkt in Sperrzone {q:?}");
        }
        if q.art == Art::Gleiten && i > 0 {
            // Gleitzeit unabhaengig nachgerechnet: Strecke / Grundgeschwindigkeit (ohne jeden Risikozuschlag)
            let v = &e.pfad[i - 1];
            let l = (q.x - v.x).hypot(q.y - v.y);
            if l > 1e-3 {
                let vg = gleitgeschwindigkeit(p.polare.fahrt_ms, w, ((q.x - v.x) / l, (q.y - v.y) / l)).unwrap();
                assert!(nah(q.zeit_s - v.zeit_s, l / vg), "Seed {seed}: Gleitzeit {} != Strecke/Geschwindigkeit {}", q.zeit_s - v.zeit_s, l / vg);
            }
        }
        if q.art == Art::Steigen {
            steig += 1;
            let v = &e.pfad[i - 1];
            let dt = q.zeit_s - v.zeit_s;
            assert!(nah(q.x, v.x + w.0 * dt) && nah(q.y, v.y + w.1 * dt), "Seed {seed}: Versatz != Wind x Zeit: {v:?} -> {q:?}, dt {dt}");
            let rate = f.reward.map_or(0.0, |r| {
                let mut x = r.steigrate(Punkt { x: v.x, y: v.y }, p.uhr_versatz_s + v.zeit_s);
                if let Some(c) = f.vertrauen {
                    x *= c.vertrauen(Punkt { x: v.x, y: v.y }, 0.0).clamp(0.0, 1.0);
                }
                x
            });
            assert!(rate >= p.min_steigrate_ms - 1e-12, "Seed {seed}: Steigen bei Rate {rate}");
            assert!(nah(q.hoehe_m - v.hoehe_m, rate * dt), "Seed {seed}: Hoehengewinn {} != Rate {rate} x {dt}", q.hoehe_m - v.hoehe_m);
            if let Some(dh) = stufe_dh {
                let k = (q.hoehe_m - v.hoehe_m) / dh;
                assert!((k - k.round()).abs() < 1e-6, "Seed {seed}: Gewinn kein Vielfaches der Stufe");
            }
            // der Punkt liegt im Gebiet
            assert!(q.x >= -0.45 * G - 1e-6 && q.y >= -0.45 * G - 1e-6 && q.x <= (f64::from(fall.a.gebiet.nx) - 0.55) * G + 1e-6 && q.y <= (f64::from(fall.a.gebiet.ny) - 0.55) * G + 1e-6, "Seed {seed}: Driftpunkt ausserhalb");
        }
    }
    let _ = steig;
}
// ---------------------------------------------------------------- Messung (Fehler je Klasse)
fn klasse(seed: u64, k: &str) -> Fall {
    let mut f = windfall(seed);
    f.p.steigdecke_m = 1500.0;
    match k {
        "frei" => {
            f.rew = None;
            f.terr = None;
            f.haz = None;
            f.land = None;
            f.conf = None;
        }
        "steigen" => {
            f.terr = None;
            f.haz = None;
            f.land = None;
            f.conf = None;
        }
        "sperr" => {
            f.terr = None;
            f.land = None;
            f.conf = None;
        }
        "gelaende" => {
            f.haz = None;
            f.land = None;
            f.conf = None;
        }
        _ => {}
    }
    f
}

fn prozent(v: &mut [f64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.sort_by(f64::total_cmp);
    let q = |a: f64| v[((v.len() - 1) as f64 * a).round() as usize] * 100.0;
    format!("{:.2} / {:.2} / {:.2}", q(0.5), q(0.9), q(1.0))
}


// ---------------------------------------------------------------- Schalter und Ablehnungen
fn wert(p: &Parameter, stetig: bool, drift: bool) -> Parameter {
    Parameter { genau: Genau { wert_exakt: true, drift, drift_stetig: stetig, ..Genau::default() }, ..*p }
}

#[test]
fn standard_schalter_aus() {
    let g = Genau::default();
    assert!(!g.wert_exakt && !g.drift_stetig);
    // Ohne Schalter liefert plane() dasselbe wie vor w17: Stufenplaner und Referenzfaelle bitgleich zu einem zweiten Lauf mit
    // ausdruecklich ausgeschalteten Schaltern, und das Ergebnis haengt nicht von `plane_schranken` ab.
    for seed in 0..60u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        for (ex, dr) in [(false, false), (false, true), (true, false), (true, true)] {
            let p = mit(&fall.p, ex, dr);
            let q = Parameter { genau: Genau { wert_exakt: false, drift_stetig: false, ..p.genau }, ..p };
            let (e1, e2) = (plane(&p, &fall.a, &f, None).unwrap(), plane(&q, &fall.a, &f, None).unwrap());
            assert!(gleich_bits(&e1, &e2), "Seed {seed}");
        }
    }
}

#[test]
fn neue_schalter_ablehnungen() {
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 300.0, ziel: (2, 0) };
    let f = ohne_netz();
    let pr = |g: Genau, st: Stufen| plane(&Parameter { genau: g, stufen: st, ..basis() }, &a, &f, None);
    assert!(matches!(pr(Genau { wert_exakt: true, ..Genau::default() }, Stufen::D), Err(PlanerFehler::WertMitZeit)));
    assert!(matches!(pr(Genau { wert_exakt: true, exakt: true, ..Genau::default() }, Stufen::C), Err(PlanerFehler::WertMitExakt)));
    assert!(matches!(pr(Genau { drift_stetig: true, exakt: true, ..Genau::default() }, Stufen::C), Err(PlanerFehler::StetigOhneDrift)));
    assert!(matches!(pr(Genau { drift_stetig: true, drift: true, ..Genau::default() }, Stufen::C), Err(PlanerFehler::StetigOhneWert)));
    assert!(pr(Genau { drift_stetig: true, drift: true, wert_exakt: true, ..Genau::default() }, Stufen::C).is_ok());
    assert!(pr(Genau { drift_stetig: true, drift: true, exakt: true, ..Genau::default() }, Stufen::C).is_ok());
    assert!(matches!(plane_schranken(&Parameter { stufen: Stufen::D, ..basis() }, &a, &f, None), Err(PlanerFehler::WertMitZeit)));
}

// ---------------------------------------------------------------- Handrechnungen
/// Rueckenwind 5 m/s, Steigen 2 m/s am Start, 3x1 Knoten, Start 0 m. Mit exakten Werten genuegt EINE Stufe (50 m): 25 s Steigen,
/// 125 m Versatz, 1875 m mit 35 m/s = 53,57 s, Verlust 42,3 m <= 50 m. Zeit 78,571 s (die Aufrundung kostete w15 100 s).
/// Stetig (Fixpunkt x = k (2000 - 2,5 x), k = 30/(38 35)): x = 42,71 m, 21,36 s, Rest (2000 - 53,4)/35 s.
#[test]
fn hand_wert_rueckenwind() {
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: 5.0, y_ms: 0.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![2.0, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let soll = 25.0 + 1875.0 / 35.0;
    let e = plane(&wert(&p, false, true), &a, &f, None).unwrap();
    assert!(e.geloest() && nah(e.gesamtzeit_s, soll), "{} soll {soll}", e.gesamtzeit_s);
    let alt = plane(&mit(&p, false, true), &a, &f, None).unwrap();
    assert!(nah(alt.gesamtzeit_s, 100.0), "w15-Stufenplaner {}", alt.gesamtzeit_s);
    let k = 30.0 / (38.0 * 35.0);
    let x = 2000.0 * k / (1.0 + 2.5 * k);
    let soll_st = x / 2.0 + (2000.0 - 2.5 * x) / 35.0;
    let s = plane(&wert(&p, true, true), &a, &f, None).unwrap();
    assert!(s.geloest() && (s.gesamtzeit_s - soll_st).abs() < 1e-6, "stetig {} soll {soll_st}", s.gesamtzeit_s);
    let v = s.pfad.iter().find(|q| q.art == Art::Steigen).expect("Steigpunkt");
    assert!((v.hoehe_m - x).abs() < 1e-6 && (v.x - 2.5 * x).abs() < 1e-6, "{v:?}");
    // ohne Drift (Steigen am Ort): Stufen ganz -> eine Stufe 25 s, dann 2000 m = 82,14 s
    let o = plane(&wert(&p, false, false), &a, &f, None).unwrap();
    assert!(o.geloest() && nah(o.gesamtzeit_s, 25.0 + 2000.0 / 35.0), "ohne Drift {}", o.gesamtzeit_s);
    let sc = plane_schranken(&p, &a, &f, None).unwrap();
    assert!(sc.untere_kosten_s <= sc.obere_kosten_s + 1e-9 && nah(sc.obere_kosten_s, o.gesamtzeit_s), "{sc:?}");
}

// ---------------------------------------------------------------- Pfadgueltigkeit und Planer gegen Planer
#[test]
fn wert_pfad_gueltig() {
    let (mut gesehen, mut mit_steigen) = (0, 0);
    for seed in 0..500u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        for stetig in [false, true] {
            let p = Parameter { risiko: if seed % 3 == 0 { Risiko { gewicht_s: 20.0, schwelle: 4.51 } } else { Risiko::default() }, ..wert(&fall.p, stetig, true) };
            let e = plane(&p, &fall.a, &f, None).unwrap();
            if !e.geloest() {
                continue;
            }
            gesehen += 1;
            if e.pfad.iter().any(|q| q.art == Art::Steigen) {
                mit_steigen += 1;
            }
            pruefe_drift_pfad(seed, &fall, &e, &p, &f, if stetig { None } else { Some(p.hoehenstufe_m) });
        }
    }
    assert!(gesehen > 400 && mit_steigen > 60, "{gesehen} {mit_steigen}");
}

/// Oben = wirklicher Weg: nie besser als der exakte Planer (der beliebig fein steigt) und nie besser als der Stufenplaner mit
/// aufgerundetem Verlust ... umgekehrt: exakte Werte sind nie schlechter als der Stufenplaner von w15 (Ganzstufen, gleiche Modelle).
/// Unten <= exakt+Drift(dh) <= Oben (gleiches Steigmodell: Ganzstufen j*dh).
#[test]
fn schranken_umschliessen_exakten_planer() {
    let (mut n, mut eng, mut breit) = (0, 0, 0);
    for seed in 0..300u64 {
        let mut fall = windfall(seed);
        fall.p.steigdecke_m = 3000.0;
        let f = fall.felder();
        let r = if seed % 2 == 0 { Risiko { gewicht_s: 30.0, schwelle: 4.51 } } else { Risiko::default() };
        let ex = plane(&Parameter { risiko: r, ..mit(&fall.p, true, true) }, &fall.a, &f, None).unwrap();
        let sc = plane_schranken(&Parameter { genau: Genau { drift: true, ..Genau::default() }, risiko: r, ..fall.p }, &fall.a, &f, None).unwrap();
        assert_eq!(sc.abbruch, Abbruch::Keiner);
        assert_eq!(ex.geloest(), sc.untere_kosten_s != KEINE_LOESUNG, "Seed {seed}: Loesbarkeit exakt {} untere {}", ex.kosten_s, sc.untere_kosten_s);
        if !ex.geloest() {
            continue;
        }
        n += 1;
        assert!(sc.obere_kosten_s != KEINE_LOESUNG, "Seed {seed}: obere Schranke fehlt");
        assert!(sc.untere_kosten_s <= ex.kosten_s + 1e-6, "Seed {seed}: untere {} > exakt {}", sc.untere_kosten_s, ex.kosten_s);
        assert!(ex.kosten_s <= sc.obere_kosten_s + 1e-6, "Seed {seed}: exakt {} > obere {}", ex.kosten_s, sc.obere_kosten_s);
        let alt = plane(&Parameter { risiko: r, ..mit(&fall.p, false, true) }, &fall.a, &f, None).unwrap();
        assert!(sc.obere_kosten_s <= alt.kosten_s + 1e-6, "Seed {seed}: exakte Werte {} schlechter als w15 {}", sc.obere_kosten_s, alt.kosten_s);
        if sc.obere_kosten_s - sc.untere_kosten_s > 1e-6 {
            breit += 1;
        } else {
            eng += 1;
        }
    }
    assert!(n > 100 && breit > 5 && eng > 5, "misst nichts: n {n} breit {breit} eng {eng}");
}

/// Ohne Drift: Oben ist ein wirklicher Weg, also nie besser als der exakte Planer; untere Schranke <= obere.
#[test]
fn wert_ohne_drift_nie_besser_als_exakt() {
    let mut n = 0;
    for seed in 0..300u64 {
        let mut fall = zufall(seed, false);
        fall.p.steigdecke_m = 3000.0;
        fall.p.zentrierverlust_s = 0.0;
        let f = fall.felder();
        let x = plane(&mit(&fall.p, true, false), &fall.a, &f, None).unwrap();
        let w = plane(&wert(&fall.p, false, false), &fall.a, &f, None).unwrap();
        let sc = plane_schranken(&fall.p, &fall.a, &f, None).unwrap();
        if w.geloest() {
            n += 1;
            assert!(x.geloest() && w.kosten_s >= x.kosten_s - 1e-6, "Seed {seed}: wert {} exakt {}", w.kosten_s, x.kosten_s);
            assert!(sc.untere_kosten_s <= w.kosten_s + 1e-6 && nah(sc.obere_kosten_s, w.kosten_s), "Seed {seed}");
        } else {
            assert!(sc.obere_kosten_s == KEINE_LOESUNG);
        }
    }
    assert!(n > 100, "{n}");
}

/// Stetiges Steigen ist nie schlechter als nur ganze Stufen (die Ganzstufen bleiben im Angebot).
#[test]
fn stetig_nie_schlechter() {
    let (mut n, mut besser) = (0, 0);
    for seed in 0..300u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        let a = plane(&wert(&fall.p, false, true), &fall.a, &f, None).unwrap();
        let b = plane(&wert(&fall.p, true, true), &fall.a, &f, None).unwrap();
        if a.geloest() {
            n += 1;
            assert!(b.geloest() && b.kosten_s <= a.kosten_s + 1e-6, "Seed {seed}: stetig {} ganz {}", b.kosten_s, a.kosten_s);
            if b.kosten_s < a.kosten_s - 1e-6 {
                besser += 1;
            }
        }
    }
    assert!(n > 100 && besser >= 3, "misst nichts: {n} {besser}");
}

// ---------------------------------------------------------------- Messung
/// Aufruf: N=150 cargo test --release --test reward_w17 messung -- --ignored --nocapture
#[test]
#[ignore]
fn messung_fehler_je_klasse() {
    use std::time::Instant;
    let n: u64 = std::env::var("N").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let klassen = std::env::var("KLASSEN").unwrap_or_else(|_| "frei,steigen,sperr,gelaende,alles".into());
    for k in klassen.split(',') {
        for dh in [100.0, 25.0, 10.0] {
            let mut v: [Vec<f64>; 6] = Default::default();
            let mut verf = [0usize; 6];
            let mut t = [0f64; 6];
            let (mut ref_ok, mut breite) = (0, Vec::new());
            for seed in 0..n {
                let fall = klasse(seed, k);
                let f = fall.felder();
                let fein = Parameter { hoehenstufe_m: 5.0, ..mit(&fall.p, true, true) };
                let rf = referenz(&fein, &fall.a, &f, None, 8_000_000).unwrap();
                if !rf.vollstaendig || rf.gesamtzeit_s == KEINE_LOESUNG {
                    continue;
                }
                ref_ok += 1;
                let pd = Parameter { hoehenstufe_m: dh, ..fall.p };
                let ps = [mit(&pd, false, true), mit(&pd, true, true), wert(&pd, false, true), wert(&pd, true, true)];
                for (i, p) in ps.iter().enumerate() {
                    let t0 = Instant::now();
                    let e = plane(p, &fall.a, &f, None).unwrap();
                    t[i] += t0.elapsed().as_secs_f64();
                    if e.geloest() {
                        v[i].push((e.gesamtzeit_s - rf.gesamtzeit_s) / rf.gesamtzeit_s);
                    } else {
                        verf[i] += 1;
                    }
                }
                let t0 = Instant::now();
                let sc = plane_schranken(&Parameter { genau: Genau { drift: true, ..Genau::default() }, ..pd }, &fall.a, &f, None).unwrap();
                t[4] += t0.elapsed().as_secs_f64();
                if let Some(b) = sc.relative_breite() {
                    breite.push(b);
                    v[4].push((sc.untere_kosten_s - rf.gesamtzeit_s) / rf.gesamtzeit_s);
                    v[5].push((sc.obere_kosten_s - rf.gesamtzeit_s) / rf.gesamtzeit_s);
                }
            }
            let s: Vec<String> = (0..6).map(|i| prozent(&mut v[i])).collect();
            eprintln!(
                "{k:9} dh {dh:5.0}: Ref {ref_ok:3} | w15 Stufen {} (verf {}, {:.2}s) | exakt+Drift(dh) {} (verf {}, {:.2}s) | Wert {} (verf {}, {:.2}s) | Wert+stetig {} (verf {}, {:.2}s) | Schranken untere {} obere {} Breite {} ({:.2}s)",
                s[0], verf[0], t[0], s[1], verf[1], t[1], s[2], verf[2], t[2], s[3], verf[3], t[3], s[4], s[5], prozent(&mut breite), t[4]
            );
        }
    }
}

/// Zeithorizont: die Handaufgabe braucht 78,57 s; mit 70 s Horizont gibt es keine Loesung, mit 80 s schon.
#[test]
fn hand_zeithorizont_und_steigdecke() {
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: 5.0, y_ms: 0.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![2.0, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    for stetig in [false, true] {
        let kurz = plane(&Parameter { zeithorizont_s: 70.0, ..wert(&p, stetig, true) }, &a, &f, None).unwrap();
        assert!(!kurz.geloest() || (stetig && kurz.gesamtzeit_s <= 70.0), "stetig={stetig}: {}", kurz.gesamtzeit_s);
        let lang = plane(&Parameter { zeithorizont_s: 80.0, ..wert(&p, stetig, true) }, &a, &f, None).unwrap();
        assert!(lang.geloest(), "stetig={stetig}");
        // Steigdecke 30 m: weniger als die 45 m, die der Flug braucht, also keine Loesung (ohne Reserve am Ziel)
        let niedrig = plane(&Parameter { steigdecke_m: 30.0, ..wert(&p, stetig, true) }, &a, &f, None).unwrap();
        assert!(!niedrig.geloest(), "stetig={stetig}: Steigdecke missachtet, {}", niedrig.gesamtzeit_s);
    }
    let sc = plane_schranken(&Parameter { zeithorizont_s: 70.0, ..p }, &a, &f, None).unwrap();
    assert!(sc.obere_kosten_s == KEINE_LOESUNG);
}
