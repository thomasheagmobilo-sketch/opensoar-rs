// SPDX-License-Identifier: GPL-2.0-or-later
// Neuentwurf Welle w15 ohne C++-Vorlage; Teil von OpenSoar/XCSoar (Copyright The XCSoar Project)
//
// Tests w15: Winddrift im Steigen (`Genau::drift`) und Risikozuschlag (`Parameter::risiko`).
// Aufbau: Windstille = bitgleich zu w13; Handrechnungen; Pfadgueltigkeit (Versatz = Wind x Steigzeit); Planer gegen Referenz
// (zwei unabhaengig geschriebene Suchen) und gegen eine Brute-Force-Aufzaehlung ohne Dominanz; Eigenschaftstests des Zuschlags;
// ein Messtest (#[ignore]) fuer die Fehler je Klasse.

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
#[test]
fn windstille_bitgleich() {
    let mut geloest = 0;
    for seed in 0..250u64 {
        let mut fall = zufall(seed, false);
        fall.p.wind = Wind { x_ms: 0.0, y_ms: 0.0 };
        let f = fall.felder();
        for exakt in [false, true] {
            let a = plane(&mit(&fall.p, exakt, false), &fall.a, &f, None).unwrap();
            let b = plane(&mit(&fall.p, exakt, true), &fall.a, &f, None).unwrap();
            assert!(gleich_bits(&a, &b), "Seed {seed} exakt={exakt}: Drift an veraendert das Ergebnis bei Windstille");
            // Gewicht 0: Schwelle ist egal
            let c = plane(&Parameter { risiko: Risiko { gewicht_s: 0.0, schwelle: 1.5 }, ..mit(&fall.p, exakt, true) }, &fall.a, &f, None).unwrap();
            assert!(gleich_bits(&a, &c), "Seed {seed} exakt={exakt}: Risiko 0 veraendert das Ergebnis");
            if a.geloest() {
                geloest += 1;
                assert_eq!(a.kosten_s.to_bits(), a.gesamtzeit_s.to_bits(), "Seed {seed}: Kosten != Zeit ohne Risiko");
            }
        }
    }
    assert!(geloest > 150, "zu wenige loesbare Faelle: {geloest}");
}

/// Auch mit Wind gilt: Risiko aus (Standard) aendert nichts gegenueber w13, Drift aus ebenso (Bitvergleich gegen explizite Nullwerte).
#[test]
fn risiko_aus_bitgleich_mit_wind() {
    for seed in 0..120u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        for exakt in [false, true] {
            let a = plane(&mit(&fall.p, exakt, false), &fall.a, &f, None).unwrap();
            let b = plane(&Parameter { risiko: Risiko { gewicht_s: 0.0, schwelle: 9.0 }, ..mit(&fall.p, exakt, false) }, &fall.a, &f, None).unwrap();
            assert!(gleich_bits(&a, &b), "Seed {seed} exakt={exakt}");
        }
    }
}

/// Stetigkeit: Wind 1e-9 statt 0. Exakter Planer: nie schneller, hoechstens wenige Steigstufen langsamer. Stufenplaner: der Driftmodus kennt die
/// direkte Zielkante ohne Aufrundung und ist deshalb nie schlechter als der gerundete Windstille-Pfad.
#[test]
fn stetig_bei_kleinem_wind() {
    let mut gesehen = 0;
    for seed in 0..250u64 {
        let mut fall = zufall(seed, false);
        fall.p.zentrierverlust_s = 0.0;
        fall.p.wind = Wind { x_ms: 0.0, y_ms: 0.0 };
        let mut f = fall.felder();
        f.gefahr = None; // zeitabhaengige Sperren machen Abflugzeiten wichtig: dann sind die Pfade nicht vergleichbar
        let f = f;
        let mut q = fall.p;
        q.wind = Wind { x_ms: 1e-9, y_ms: -1e-9 };
        for exakt in [true, false] {
            let a = plane(&mit(&fall.p, exakt, true), &fall.a, &f, None).unwrap();
            let b = plane(&mit(&q, exakt, true), &fall.a, &f, None).unwrap();
            if exakt {
                assert_eq!(a.geloest(), b.geloest(), "Seed {seed}");
                if a.geloest() {
                    gesehen += 1;
                    // Der Driftmodus steigt nur in ganzen Hoehenstufen (kein "faules" Steigen auf exakt benoetigte Hoehe):
                    // nie schneller als der Windstille-Pfad, hoechstens um eine Stufe Steigzeit je Steigvorgang langsamer.
                    let stufe_s = fall.p.hoehenstufe_m / fall.p.min_steigrate_ms;
                    assert!(b.gesamtzeit_s >= a.gesamtzeit_s - 1e-4 * a.gesamtzeit_s.max(1.0), "Seed {seed}: {} gegen {}", a.gesamtzeit_s, b.gesamtzeit_s);
                    assert!(b.gesamtzeit_s <= a.gesamtzeit_s + 4.0 * stufe_s + 1e-3, "Seed {seed}: {} gegen {}", a.gesamtzeit_s, b.gesamtzeit_s);
                }
            } else if a.geloest() {
                assert!(b.geloest() && b.gesamtzeit_s <= a.gesamtzeit_s * (1.0 + 1e-6), "Seed {seed} Stufen: {} gegen {}", a.gesamtzeit_s, b.gesamtzeit_s);
            }
        }
    }
    assert!(gesehen > 100);
}

/// Drift mit Zeitstufen (Stufe D) ist ausgeschlossen, ebenso Risiko mit Zeitstufen und unsinnige Risikowerte.
#[test]
fn drift_und_risiko_werden_abgelehnt() {
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 300.0, ziel: (2, 0) };
    let f = ohne_netz();
    let mut p = basis();
    p.stufen = Stufen::D;
    p.genau.drift = true;
    assert!(matches!(plane(&p, &a, &f, None), Err(PlanerFehler::DriftMitZeit)));
    let mut p = basis();
    p.stufen = Stufen::D;
    p.risiko = Risiko { gewicht_s: 10.0, schwelle: 4.51 };
    assert!(matches!(plane(&p, &a, &f, None), Err(PlanerFehler::RisikoMitZeit)));
    for r in [Risiko { gewicht_s: -1.0, schwelle: 4.51 }, Risiko { gewicht_s: f64::NAN, schwelle: 4.51 }, Risiko { gewicht_s: 1.0, schwelle: 0.0 }] {
        let mut p = basis();
        p.risiko = r;
        assert!(matches!(plane(&p, &a, &f, None), Err(PlanerFehler::RisikoParameter)), "{r:?}");
    }
}

// ---------------------------------------------------------------- Handrechnungen Drift
/// Rueckenwind 5 m/s, Steigen 2 m/s nur am Start: eine Hoehenstufe (50 m) dauert 25 s, versetzt um 125 m; Rest 1875 m mit 35 m/s.
/// Zeit = 25 + 1875/35. (Ohne Drift waere es 25 + 2000/35.)
#[test]
fn hand_drift_rueckenwind() {
    let soll = 25.0 + 1875.0 / 35.0;
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: 5.0, y_ms: 0.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![2.0, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let e = plane(&mit(&p, true, true), &a, &f, None).unwrap();
    assert!(e.geloest());
    assert!(nah(e.gesamtzeit_s, soll), "{} soll {}", e.gesamtzeit_s, soll);
    let v = e.pfad.iter().find(|q| q.art == Art::Steigen).expect("Steigpunkt");
    assert!(nah(v.x, 125.0) && nah(v.y, 0.0) && nah(v.hoehe_m, 50.0) && nah(v.zeit_s, 25.0), "{v:?}");
    // Stufenplaner: jede Gitterkante verliert mindestens eine Stufe (aufgerundet), also zwei Stufen am Start: 50 s Steigen,
    // 250 m Versatz, 750 m (21,43 s, 1 Stufe) zum Mittelknoten, 1000 m (28,57 s, 1 Stufe) zum Ziel = 100 s.
    let s = plane(&mit(&p, false, true), &a, &f, None).unwrap();
    assert!(s.geloest() && nah(s.gesamtzeit_s, 100.0), "Stufenplaner {}", s.gesamtzeit_s);
    let sv = s.pfad.iter().find(|q| q.art == Art::Steigen).unwrap();
    assert!(nah(sv.x, 250.0) && nah(sv.hoehe_m, 100.0) && nah(sv.zeit_s, 50.0), "{sv:?}");
    let r = referenz(&mit(&p, true, true), &a, &f, None, 1_000_000).unwrap();
    assert!(r.vollstaendig && nah(r.gesamtzeit_s, soll), "Referenz {}", r.gesamtzeit_s);
    // Gegenprobe: ohne Drift ist es laenger (Steigen am Ort, danach 2000 m)
    // Gegenprobe: ohne Drift klettert der exakte Planer nur 45,11 m (22,56 s) und fliegt dann 2000 m: 79,70 s > 78,57 s mit Drift.
    let ohne = plane(&mit(&p, true, false), &a, &f, None).unwrap();
    let soll_ohne = 2000.0 / 35.0 * 30.0 / 38.0 / 2.0 + 2000.0 / 35.0;
    assert!(nah(ohne.gesamtzeit_s, soll_ohne), "ohne Drift: {} soll {soll_ohne}", ohne.gesamtzeit_s);
    assert!(soll < soll_ohne);
}

/// Gegenwind 5 m/s: Start (1,0) von 4x1, Ziel (3,0), Steigen 2 m/s am Start. Eine Stufe (50 m) reicht nicht (Verlust 67 m),
/// zwei Stufen: 50 s Steigen, 250 m Versatz zurueck, dann 2250 m mit 25 m/s = 90 s. Zeit 140 s.
#[test]
fn hand_drift_gegenwind() {
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: -5.0, y_ms: 0.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 4, ny: 1 }, start: (1, 0), start_hoehe_m: 0.0, ziel: (3, 0) };
    let rew = Rew { nx: 4, wert: vec![0.0, 2.0, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    for exakt in [false, true] {
        let e = plane(&mit(&p, exakt, true), &a, &f, None).unwrap();
        assert!(e.geloest() && nah(e.gesamtzeit_s, 140.0), "exakt={exakt}: {}", e.gesamtzeit_s);
        let v = e.pfad.iter().find(|q| q.art == Art::Steigen).unwrap();
        assert!(nah(v.x, 750.0) && nah(v.hoehe_m, 100.0) && nah(v.zeit_s, 50.0), "{v:?}");
    }
    let r = referenz(&mit(&p, true, true), &a, &f, None, 1_000_000).unwrap();
    assert!(nah(r.gesamtzeit_s, 140.0), "Referenz {}", r.gesamtzeit_s);
}

/// Der Driftpunkt muss im Gebiet liegen (bis 0,45 Gitterlaengen ausserhalb der Randknoten): Start am Rand, Steigen mit 0,5 m/s,
/// Gegenwind 5 m/s treibt bei einer Stufe (100 s) 500 m = 0,5 Gitterlaengen hinaus -> mit Drift keine Loesung, ohne Drift schon.
#[test]
fn drift_aus_dem_gebiet_ist_verboten() {
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: -5.0, y_ms: 0.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 1 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![0.5, 0.0, 0.0], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    for exakt in [false, true] {
        assert!(plane(&mit(&p, exakt, false), &a, &f, None).unwrap().geloest(), "ohne Drift loesbar (exakt={exakt})");
        assert!(!plane(&mit(&p, exakt, true), &a, &f, None).unwrap().geloest(), "mit Drift nicht loesbar (exakt={exakt})");
    }
    let r = referenz(&mit(&p, true, true), &a, &f, None, 1_000_000).unwrap();
    assert!(r.gesamtzeit_s == KEINE_LOESUNG);
}

/// Sperrzone am Driftweg: Steigen am Start (0,0), Wind +y treibt durch Zelle (0,1), die zur Steigzeit gesperrt ist -> Steigen dort nicht erlaubt.
/// Ohne die Sperrpruefung am Driftweg wuerde die Zeit trotzdem gefunden.
#[test]
fn hand_sperrung_am_driftweg() {
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: 0.0, y_ms: 10.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 3 }, start: (0, 0), start_hoehe_m: 0.0, ziel: (2, 0) };
    let rew = Rew { nx: 3, wert: vec![2.0, 0., 0., 0., 0., 0., 0., 0., 0.], periode: None, sprung: None };
    // Steigen 100 m (2 Stufen) dauert 50 s -> Versatz 500 m, also bis in Zelle (0,0)/(0,1) (500 m = Zellgrenze); 150 m: 75 s, 750 m -> Zelle (0,1).
    let haz = Haz(vec![(0, 1, 0.0, 1e18)]);
    let frei = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let gesp = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: Some(&haz), vertrauen: None };
    for exakt in [false, true] {
        let q = mit(&p, exakt, true);
        let o = plane(&q, &a, &frei, None).unwrap();
        let m = plane(&q, &a, &gesp, None).unwrap();
        assert!(o.geloest(), "ohne Sperre loesbar (exakt={exakt})");
        if m.geloest() {
            for v in m.pfad.iter().filter(|v| v.art == Art::Steigen) {
                assert!(!haz.gesperrt(Punkt { x: v.x, y: v.y }, v.zeit_s), "Steigpunkt in Sperrzone {v:?}");
                // Weg von (0,0) bis v: Zellen (0,0)->(0,1) durchlaufen? Versatz < 500 m ist erlaubt (bleibt in Zelle 0)
                assert!(v.y < 500.0 - 1e-6, "Driftweg fuehrt durch die Sperrzone: {v:?}");
            }
        }
        assert!(!m.geloest() || m.gesamtzeit_s >= o.gesamtzeit_s - 1e-9, "Sperre darf nie schneller machen");
    }
}

/// Gelaende am Driftweg: Der Wind treibt das Flugzeug beim Steigen am Start (0,0) ueber die Zelle (0,1) hinweg, in der ein Berg steht.
/// Ohne Wind-/Gelaendepruefung am Driftweg wuerde das Steigen dorthin erlaubt; mit ihr liegt kein Pfadpunkt unter dem Gelaende.
#[test]
fn hand_gelaende_am_driftweg() {
    let mut p = basis();
    p.zentrierverlust_s = 0.0;
    p.wind = Wind { x_ms: 0.0, y_ms: 10.0 };
    let a = Aufgabe { gebiet: Gebiet { nx: 3, ny: 3 }, start: (0, 0), start_hoehe_m: 100.0, ziel: (2, 2) };
    let rew = Rew { nx: 3, wert: vec![2.0, 0., 0., 0., 0., 0., 0., 0., 0.], periode: None, sprung: None };
    // Zielzelle liegt 290 m hoch: es braucht 350 m Steigen (Versatz 1750 m, also bis hinter die Zelle (0,1)), der Driftweg quert den Berg,
    // der Endpunkt (Zelle (0,2)) und die Gleitstrecke danach liegen frei: nur die Pruefung des Driftwegs selbst kann das Steigen verbieten.
    let mut hoehen = vec![0.0; 9];
    hoehen[8] = 290.0;
    let flach = Terr(3, hoehen.clone());
    hoehen[3] = 600.0; // Zelle (0,1): Berg
    let berg = Terr(3, hoehen);
    let f_flach = Felder { reward: Some(&rew), landbar: None, gelaende: Some(&flach), gefahr: None, vertrauen: None };
    let f_berg = Felder { reward: Some(&rew), landbar: None, gelaende: Some(&berg), gefahr: None, vertrauen: None };
    for exakt in [false, true] {
        let q = mit(&p, exakt, true);
        let o = plane(&q, &a, &f_flach, None).unwrap();
        assert!(o.geloest(), "ohne Berg loesbar (exakt={exakt})");
        assert!(o.pfad.iter().any(|v| v.art == Art::Steigen && v.y >= 1500.0), "Vorbedingung: ohne Berg driftet der Pfad hinter die Zelle (0,1) (exakt={exakt}): {:?}", o.pfad);
        let m = plane(&q, &a, &f_berg, None).unwrap();
        for v in &m.pfad {
            assert!(v.art == Art::Start || v.hoehe_m >= berg.hoehe(Punkt { x: v.x, y: v.y }) + p.bodenabstand_m - 1e-6, "Pfadpunkt unter dem Gelaende (exakt={exakt}): {v:?}");
        }
        // auch zwischen den Pfadpunkten: Steigstrecke (gerade Linie, Hoehe linear) bleibt ueber dem Berg
        for w in m.pfad.windows(2) {
            if w[1].art == Art::Steigen {
                for k in 0..=40 {
                    let f = f64::from(k) / 40.0;
                    let (x, y) = (w[0].x + f * (w[1].x - w[0].x), w[0].y + f * (w[1].y - w[0].y));
                    let h = w[0].hoehe_m + f * (w[1].hoehe_m - w[0].hoehe_m);
                    assert!(h >= berg.hoehe(Punkt { x, y }) + p.bodenabstand_m - 1e-6, "Driftweg unter dem Gelaende bei ({x}, {y}), Hoehe {h} (exakt={exakt})");
                }
            }
        }
        assert!(!m.geloest() || m.gesamtzeit_s >= o.gesamtzeit_s - 1e-9);
    }
}

// ---------------------------------------------------------------- Pfadgueltigkeit mit Drift
/// Jeder Steigpunkt liegt genau Wind x Steigzeit hinter dem Knoten davor, die Hoehe waechst mit der Steigrate des Knotens,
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

#[test]
fn drift_pfad_gueltig() {
    let (mut gesehen, mut mit_steigen) = (0, 0);
    for seed in 0..600u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        for exakt in [false, true] {
            let p = Parameter { risiko: if seed % 3 == 0 { Risiko { gewicht_s: 20.0, schwelle: 4.51 } } else { Risiko::default() }, ..mit(&fall.p, exakt, true) };
            let e = plane(&p, &fall.a, &f, None).unwrap();
            if !e.geloest() {
                continue;
            }
            gesehen += 1;
            if e.pfad.iter().any(|q| q.art == Art::Steigen) {
                mit_steigen += 1;
            }
            pruefe_drift_pfad(seed, &fall, &e, &p, &f, Some(p.hoehenstufe_m));
        }
    }
    assert!(gesehen > 400, "zu wenige loesbare Faelle: {gesehen}");
    assert!(mit_steigen > 60, "zu wenige Pfade mit Steigen: {mit_steigen}");
}

// ---------------------------------------------------------------- Planer gegen Referenz
const KOMBIS: [(bool, bool); 4] = [(false, false), (true, false), (true, true), (false, true)];

fn mit_k(p: &Parameter, k: (bool, bool), r: Risiko) -> Parameter {
    Parameter { genau: Genau { exakt: true, drift: true, direktkante: k.0, delfin: k.1, ..Genau::default() }, risiko: r, ..*p }
}

/// Exakter Planer mit Drift == Referenz mit Drift (Zeit und Kosten), mit und ohne Risiko, in vier Modellvarianten.
#[test]
fn drift_planer_gleich_referenz() {
    let (mut geloest, mut ungeloest, mut risk_anders) = (0, 0, 0);
    for seed in 0..250u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        for (ri, r) in [Risiko::default(), Risiko { gewicht_s: 40.0, schwelle: 4.51 }, Risiko { gewicht_s: 900.0, schwelle: 2.5 }].into_iter().enumerate() {
            for k in KOMBIS {
                let p = mit_k(&fall.p, k, r);
                let e = plane(&p, &fall.a, &f, None).unwrap();
                let rf = referenz(&p, &fall.a, &f, None, 6_000_000).unwrap();
                assert!(rf.vollstaendig, "Referenz unvollstaendig, Seed {seed}");
                assert_eq!(e.geloest(), rf.kosten_s != KEINE_LOESUNG, "Seed {seed} {k:?} R{ri}: Planer {} Referenz {}", e.kosten_s, rf.kosten_s);
                if e.geloest() {
                    geloest += 1;
                    assert!(nah(e.kosten_s, rf.kosten_s), "Seed {seed} {k:?} R{ri}: Kosten Planer {} Referenz {}", e.kosten_s, rf.kosten_s);
                    // Die Zeit zur Kostenloesung kann bei Gleichstand der Kosten verschieden sein; ohne Risiko sind Zeit und Kosten gleich.
                    if ri == 0 {
                        assert!(nah(e.gesamtzeit_s, rf.gesamtzeit_s), "Seed {seed} {k:?}: Zeit Planer {} Referenz {}", e.gesamtzeit_s, rf.gesamtzeit_s);
                        assert!(nah(e.kosten_s, e.gesamtzeit_s));
                    } else if e.kosten_s > e.gesamtzeit_s + 1e-6 {
                        risk_anders += 1;
                    }
                } else {
                    ungeloest += 1;
                }
            }
        }
    }
    assert!(geloest > 800 && ungeloest > 50, "Zufallsfelder zu einseitig: {geloest} geloest, {ungeloest} ungeloest");
    assert!(risk_anders > 100, "Zuschlag trat nur {risk_anders}-mal auf: Test misst nichts");
}

/// Der Stufenplaner mit Drift ist nie besser als der exakte (er rundet den Verlust auf und steigt in Stufen); er findet nichts, was exakt nicht findet.
/// Ohne Steigdecke verglichen (die Quantisierung der Starthoehe veraendert sonst die Deckelgrenze um < 1 Stufe).
#[test]
fn drift_stufenplaner_nie_besser_als_exakt() {
    let (mut verglichen, mut schlechter) = (0, 0);
    for seed in 0..250u64 {
        let mut fall = windfall(seed);
        fall.p.steigdecke_m = 3000.0;
        let f = fall.felder();
        let s = plane(&mit(&fall.p, false, true), &fall.a, &f, None).unwrap();
        let x = plane(&mit(&fall.p, true, true), &fall.a, &f, None).unwrap();
        if s.geloest() {
            assert!(x.geloest(), "Seed {seed}: Stufenplaner findet, exakt nicht");
            assert!(s.gesamtzeit_s >= x.gesamtzeit_s - 1e-6, "Seed {seed}: Stufen {} besser als exakt {}", s.gesamtzeit_s, x.gesamtzeit_s);
            verglichen += 1;
            if s.gesamtzeit_s > x.gesamtzeit_s + 1e-6 {
                schlechter += 1;
            }
        }
    }
    assert!(verglichen > 100 && schlechter > 10, "misst nichts: {verglichen} {schlechter}");
}

// ---------------------------------------------------------------- Brute Force (ohne Dominanz, ohne Heuristik)
struct Klein {
    p: Parameter,
    a: Aufgabe,
    rew: Rew,
    terr: Option<Terr>,
    haz: Option<Haz>,
    conf: Option<Conf>,
}
impl Klein {
    fn felder(&self) -> Felder<'_> {
        Felder {
            reward: Some(&self.rew),
            landbar: None,
            gelaende: self.terr.as_ref().map(|x| x as &dyn TerrainField),
            gefahr: self.haz.as_ref().map(|x| x as &dyn HazardField),
            vertrauen: self.conf.as_ref().map(|x| x as &dyn ConfidenceField),
        }
    }
}

fn klein(seed: u64) -> Klein {
    let mut r = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0x5151);
    for _ in 0..3 {
        r.next();
    }
    let (nx, ny) = (3, 2);
    let n = 6usize;
    let mut p = basis();
    p.hoehenstufe_m = 150.0;
    p.steigdecke_m = 450.0;
    p.gitter_m = G;
    p.zentrierverlust_s = 0.0;
    p.polare.gleitzahl = r.zw(25.0, 40.0);
    p.polare.fahrt_ms = r.zw(26.0, 36.0);
    let (st, w) = (r.zw(2.0, 9.0), r.zw(0.0, std::f64::consts::TAU));
    p.wind = Wind { x_ms: st * w.cos(), y_ms: st * w.sin() };
    p.min_ankunft_m = if r.bis(4) == 0 { r.zw(50.0, 200.0) } else { 0.0 };
    p.bodenabstand_m = r.zw(20.0, 60.0);
    let start = (r.bis(3) as i32, r.bis(2) as i32);
    let mut ziel = (r.bis(3) as i32, r.bis(2) as i32);
    if ziel == start {
        ziel = ((start.0 + 1) % 3, start.1);
    }
    let a = Aufgabe { gebiet: Gebiet { nx, ny }, start, start_hoehe_m: r.zw(0.0, 400.0), ziel };
    let wert = (0..n).map(|_| if r.bis(2) == 0 { r.zw(0.3, 4.0) } else { 0.0 }).collect();
    let rew = Rew { nx, wert, periode: None, sprung: None };
    let terr = if r.bis(2) == 0 { None } else { Some(Terr(nx, (0..n).map(|_| r.zw(0.0, 120.0)).collect())) };
    let haz = if r.bis(2) == 0 {
        None
    } else {
        let (hx, hy) = (r.bis(3) as i32, r.bis(2) as i32);
        if (hx, hy) == start { None } else { Some(Haz(vec![(hx, hy, 0.0, 1e18)])) }
    };
    let conf = if r.bis(3) == 0 { Some(Conf(nx, (0..n).map(|_| [1.0, 0.5, 0.0][r.bis(3) as usize]).collect())) } else { None };
    Klein { p, a, rew, terr, haz, conf }
}

/// Aufzaehlung aller Zuege (Steigmenge j x Stufe, dann Gleiten zu einem Nachbarn), unabhaengig vom Planer geschrieben:
/// eigene Gleit-/Gelaende-/Sperrrechnung, eigener Knotengrad. Keine Dominanz, kein Abschneiden ausser durch die beste Kostenschranke
/// und die Zuglaenge.
struct Brute<'a> {
    k: &'a Klein,
    r: Risiko,
    best_c: f64,
    best_t: f64,
    tiefe: usize,
}
impl Brute<'_> {
    fn rate(&self, x: i32, y: i32) -> f64 {
        let o = Punkt { x: f64::from(x) * G, y: f64::from(y) * G };
        let mut v = self.k.rew.steigrate(o, 0.0);
        if let Some(c) = &self.k.conf {
            v *= c.vertrauen(o, 0.0).clamp(0.0, 1.0);
        }
        if v >= self.k.p.min_steigrate_ms { v } else { 0.0 }
    }
    fn boden(&self, o: Punkt) -> f64 {
        self.k.terr.as_ref().map_or(0.0, |t| t.hoehe(o))
    }
    fn zuschlag(&self, x: i32, y: i32, h: f64) -> f64 {
        if self.r.gewicht_s <= 0.0 {
            return 0.0;
        }
        let o = Punkt { x: f64::from(x) * G, y: f64::from(y) * G };
        let reich = (h - self.boden(o) - self.k.p.aussenlande_reserve_m).max(0.0) * self.k.p.polare.gleitzahl / self.k.p.polare.sinkfaktor;
        let mut n = 0;
        for jy in 0..2 {
            for jx in 0..3 {
                if (jx, jy) != (x, y) && f64::from(jx - x).hypot(f64::from(jy - y)) * G <= reich && self.rate(jx, jy) > 0.0 {
                    n += 1;
                }
            }
        }
        self.r.gewicht_s * (1.0 - f64::from(n) / self.r.schwelle).max(0.0)
    }
    fn gesperrt(&self, a: Punkt, b: Punkt) -> bool {
        let Some(h) = &self.k.haz else { return false };
        (0..=40).any(|i| {
            let f = f64::from(i) / 40.0;
            h.gesperrt(Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) }, 0.0)
        })
    }
    fn hoehe_ok(&self, a: Punkt, b: Punkt, ha: f64, hb: f64) -> bool {
        if self.k.terr.is_none() {
            return ha >= -1e-9 && hb >= -1e-9;
        }
        (0..=40).all(|i| {
            let f = f64::from(i) / 40.0;
            ha + f * (hb - ha) >= self.boden(Punkt { x: a.x + f * (b.x - a.x), y: a.y + f * (b.y - a.y) }) + self.k.p.bodenabstand_m - 1e-9
        })
    }
    fn lauf(&mut self, x: i32, y: i32, g: f64, c: f64, h: f64, zug: usize) {
        let p = &self.k.p;
        if c >= self.best_c {
            return;
        }
        if (x, y) == self.k.a.ziel && h >= p.min_ankunft_m.max(0.0) - 1e-9 {
            self.best_c = c;
            self.best_t = g;
        }
        if zug >= self.tiefe {
            return;
        }
        let pa = Punkt { x: f64::from(x) * G, y: f64::from(y) * G };
        let rate = self.rate(x, y);
        let sinken = p.polare.fahrt_ms / p.polare.gleitzahl * p.polare.sinkfaktor;
        let (w, wmax) = ((p.wind.x_ms, p.wind.y_ms), (2.45 * G, 1.45 * G));
        let mut j = 0;
        loop {
            let hub = f64::from(j) * p.hoehenstufe_m;
            if j > 0 && (rate <= 0.0 || h + hub > p.steigdecke_m + 1e-9) {
                break;
            }
            j += 1;
            let ts = if hub > 0.0 { hub / rate } else { 0.0 };
            let pd = Punkt { x: pa.x + w.0 * ts, y: pa.y + w.1 * ts };
            if hub > 0.0 && (pd.x < -0.45 * G || pd.y < -0.45 * G || pd.x > wmax.0 || pd.y > wmax.1 || self.gesperrt(pa, pd) || !self.hoehe_ok(pa, pd, h, h + hub)) {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (bx, by) = (x + dx, y + dy);
                    if bx < 0 || by < 0 || bx >= 3 || by >= 2 || ((dx, dy) == (0, 0) && ((x, y) != self.k.a.ziel || hub == 0.0)) {
                        continue;
                    }
                    let pb = Punkt { x: f64::from(bx) * G, y: f64::from(by) * G };
                    let l = (pb.x - pd.x).hypot(pb.y - pd.y);
                    let (dauer, verlust) = if l < 1e-9 {
                        (0.0, 0.0)
                    } else {
                        let (ux, uy) = ((pb.x - pd.x) / l, (pb.y - pd.y) / l);
                        let (laengs, quer) = (w.0 * ux + w.1 * uy, w.0 * uy - w.1 * ux);
                        let rr = p.polare.fahrt_ms * p.polare.fahrt_ms - quer * quer;
                        if rr <= 0.0 || laengs + rr.sqrt() <= 0.0 {
                            continue;
                        }
                        let d = l / (laengs + rr.sqrt());
                        (d, d * sinken)
                    };
                    let h1 = h + hub;
                    let hn = h1 - verlust;
                    if hn < -1e-12 || !self.hoehe_ok(pd, pb, h1, hn) || self.gesperrt(pd, pb) {
                        continue;
                    }
                    let pen = if (bx, by) != self.k.a.ziel { self.zuschlag(bx, by, hn) } else { 0.0 };
                    self.lauf(bx, by, g + ts + dauer, c + ts + dauer + pen, hn, zug + 1);
                }
            }
        }
    }
}

fn brute(k: &Klein, r: Risiko, tiefe: usize) -> (f64, f64) {
    let mut b = Brute { k, r, best_c: f64::INFINITY, best_t: f64::INFINITY, tiefe };
    // Start muss ueber dem Gelaende liegen (wie im Planer, der die erste Kante prueft)
    b.lauf(k.a.start.0, k.a.start.1, 0.0, 0.0, k.a.start_hoehe_m, 0);
    (b.best_c, b.best_t)
}

/// Gegenprobe der Dominanz: exakter Planer und Referenz == Aufzaehlung ohne Dominanz auf 3x2-Feldern (mit und ohne Risiko).
#[test]
fn drift_brute_force_gegenprobe() {
    let (mut geloest, mut risk_wirkt) = (0, 0);
    for seed in 0..120u64 {
        let k = klein(seed);
        let f = k.felder();
        for r in [Risiko::default(), Risiko { gewicht_s: 60.0, schwelle: 4.51 }, Risiko { gewicht_s: 300.0, schwelle: 1.5 }] {
            let (bc, bt) = brute(&k, r, 5);
            let p = Parameter { genau: Genau { exakt: true, drift: true, ..Genau::default() }, risiko: r, ..k.p };
            let e = plane(&p, &k.a, &f, None).unwrap();
            let rf = referenz(&p, &k.a, &f, None, 4_000_000).unwrap();
            assert_eq!(e.geloest(), bc.is_finite(), "Seed {seed} {r:?}: Planer {} Brute {bc}", e.kosten_s);
            assert_eq!(rf.kosten_s != KEINE_LOESUNG, bc.is_finite(), "Seed {seed} {r:?}: Referenz {} Brute {bc}", rf.kosten_s);
            if bc.is_finite() {
                geloest += 1;
                assert!(nah(e.kosten_s, bc), "Seed {seed} {r:?}: Planer {} Brute {bc}", e.kosten_s);
                assert!(nah(rf.kosten_s, bc), "Seed {seed} {r:?}: Referenz {} Brute {bc}", rf.kosten_s);
                if r.gewicht_s == 0.0 {
                    assert!(nah(e.gesamtzeit_s, bt) && nah(rf.gesamtzeit_s, bt), "Seed {seed}: Zeit");
                } else if bc > bt + 1e-6 {
                    risk_wirkt += 1;
                }
            }
        }
    }
    assert!(geloest > 150, "zu wenige loesbare Faelle: {geloest}");
    assert!(risk_wirkt > 20, "Zuschlag wirkte nur {risk_wirkt}-mal");
}

// ---------------------------------------------------------------- Teil 2: Risikozuschlag
/// Zuschlag nie negativ, mit wachsendem Knotengrad nicht steigend, null bei Gewicht 0 und ab der Schwelle.
#[test]
fn risiko_formel_eigenschaften() {
    let mut r = Lcg(77);
    for _ in 0..2000 {
        let rk = Risiko { gewicht_s: r.zw(0.0, 500.0), schwelle: r.zw(0.5, 12.0) };
        let mut vor = f64::INFINITY;
        for n in 0..40usize {
            let z = rk.zuschlag(n);
            assert!(z >= 0.0 && z.is_finite(), "{rk:?} n={n}: {z}");
            assert!(z <= vor, "{rk:?}: steigt bei n={n}");
            if n as f64 >= rk.schwelle {
                assert_eq!(z, 0.0, "{rk:?} n={n}");
            }
            vor = z;
        }
        assert!(rk.zuschlag(0) <= rk.gewicht_s + 1e-12);
    }
    assert_eq!(Risiko { gewicht_s: 0.0, schwelle: 4.51 }.zuschlag(0), 0.0);
    assert!(Risiko::default().gewicht_s == 0.0, "Standard muss AUS sein");
}

/// Eigenschaften ueber den Planer: Kosten >= Zeit; mit Risiko Kosten >= Kosten ohne Risiko (= Zeit); Zeit der Risikoroute >= Zeit
/// der Zeitroute; Kosten wachsen mit dem Gewicht (nicht fallend); der Zuschlag steht NUR in den Kosten, nicht in der Zeit des Pfades.
#[test]
fn risiko_eigenschaften_planer() {
    let (mut umweg, mut teurer) = (0, 0);
    for seed in 0..600u64 {
        let fall = windfall(seed);
        let f = fall.felder();
        for exakt in [false, true] {
            let p0 = Parameter { risiko: Risiko::default(), ..mit(&fall.p, exakt, true) };
            let base = plane(&p0, &fall.a, &f, None).unwrap();
            let mut vor = base.kosten_s;
            for gw in [10.0, 60.0, 400.0] {
                let p = Parameter { risiko: Risiko { gewicht_s: gw, schwelle: 4.51 }, ..p0 };
                let e = plane(&p, &fall.a, &f, None).unwrap();
                assert_eq!(base.geloest(), e.geloest(), "Seed {seed} exakt={exakt} gw={gw}: Loesbarkeit aendert sich");
                if !e.geloest() {
                    break;
                }
                assert!(e.kosten_s >= e.gesamtzeit_s - 1e-9, "Seed {seed}: Kosten < Zeit");
                assert!(e.kosten_s >= vor - 1e-6, "Seed {seed} exakt={exakt} gw={gw}: Kosten fallen mit dem Gewicht ({} < {vor})", e.kosten_s);
                assert!(e.gesamtzeit_s >= base.gesamtzeit_s - 1e-6, "Seed {seed}: Risikoroute schneller als Zeitroute");
                assert!(nah(e.pfad.last().unwrap().zeit_s, e.gesamtzeit_s), "Seed {seed}: Pfadzeit enthaelt Zuschlag");
                if e.gesamtzeit_s > base.gesamtzeit_s + 1e-6 {
                    umweg += 1;
                }
                if e.kosten_s > e.gesamtzeit_s + 1e-6 {
                    teurer += 1;
                }
                vor = e.kosten_s;
            }
        }
    }
    assert!(umweg > 40, "Risiko aenderte die Route nur {umweg}-mal");
    assert!(teurer > 200, "Zuschlag fiel nur {teurer}-mal an");
}

/// Windstille + gleichmaessiges Steigen ueberall + hohe Starthoehe: jeder Knoten hat Grad >= Schwelle, der Zuschlag ist 0,
/// der Planer fliegt den direkten Weg (Gerade Start -> Ziel, Zeit = Weg / Fahrt), auch bei riesigem Gewicht.
#[test]
fn risiko_windstille_gleichmaessig_direkt() {
    let (nx, ny) = (5, 3);
    let a = Aufgabe { gebiet: Gebiet { nx, ny }, start: (0, 1), start_hoehe_m: 3000.0, ziel: (4, 1) };
    let rew = Rew { nx, wert: vec![2.0; (nx * ny) as usize], periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let mut p = basis();
    p.steigdecke_m = 3200.0;
    for (exakt, drift) in [(false, false), (false, true), (true, false), (true, true)] {
        let q = Parameter { risiko: Risiko { gewicht_s: 1e6, schwelle: 4.51 }, ..mit(&p, exakt, drift) };
        let e = plane(&q, &a, &f, None).unwrap();
        assert!(e.geloest(), "exakt={exakt} drift={drift}");
        assert!(nah(e.gesamtzeit_s, 4.0 * G / 30.0), "exakt={exakt} drift={drift}: {}", e.gesamtzeit_s);
        assert!(nah(e.kosten_s, e.gesamtzeit_s), "Zuschlag trat trotz voller Vernetzung auf: {}", e.kosten_s);
        assert!(e.pfad.iter().all(|q| nah(q.y, G) && q.art != Art::Steigen), "Weg nicht direkt: {:?}", e.pfad);
    }
}

/// Gegenprobe zum Test davor: Steigen nur in einer Ecke, Startnaehe niedrig -> Zuschlag trifft, Zeit der Risikoroute ist nicht kuerzer,
/// die Route weicht ab (Kosten > reine Zeit).
#[test]
fn risiko_duenne_vernetzung_kostet() {
    let (nx, ny) = (5, 3);
    let a = Aufgabe { gebiet: Gebiet { nx, ny }, start: (0, 1), start_hoehe_m: 500.0, ziel: (4, 1) };
    let mut wert = vec![0.0; (nx * ny) as usize];
    wert[0] = 2.0;
    let rew = Rew { nx, wert, periode: None, sprung: None };
    let f = Felder { reward: Some(&rew), landbar: None, gelaende: None, gefahr: None, vertrauen: None };
    let p = basis();
    let ohne = plane(&mit(&p, true, false), &a, &f, None).unwrap();
    let mit_r = plane(&Parameter { risiko: Risiko { gewicht_s: 200.0, schwelle: 4.51 }, ..mit(&p, true, false) }, &a, &f, None).unwrap();
    assert!(ohne.geloest() && mit_r.geloest());
    assert!(mit_r.kosten_s > ohne.kosten_s + 1.0, "Kosten {} gegen {}", mit_r.kosten_s, ohne.kosten_s);
    assert!(mit_r.gesamtzeit_s >= ohne.gesamtzeit_s - 1e-9);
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

/// Messung (nicht in der Standardlaeufen): Fehler des Stufenplaners gegen die feine Drift-Referenz (Stufe 5 m) je Klasse,
/// vorher (w13: Wind nur beim Gleiten, Steigen am Ort) und nachher (w15: Drift), fuer Hoehenstufen 100/25/10 m.
/// Aufruf: cargo test --release --test reward_w15 messung -- --ignored --nocapture
#[test]
#[ignore]
fn messung_fehler_je_klasse() {
    let n: u64 = std::env::var("N").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    for k in ["frei", "steigen", "sperr", "gelaende", "alles"] {
        for dh in [100.0, 25.0, 10.0] {
            let (mut vor, mut nach, mut ex) = (Vec::new(), Vec::new(), Vec::new());
            let (mut verf_vor, mut verf_nach, mut verf_ex, mut ref_ok) = (0, 0, 0, 0);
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
                let a = plane(&mit(&pd, false, false), &fall.a, &f, None).unwrap();
                let b = plane(&mit(&pd, false, true), &fall.a, &f, None).unwrap();
                let c = plane(&mit(&pd, true, true), &fall.a, &f, None).unwrap();
                for (e, v, verf) in [(&a, &mut vor, &mut verf_vor), (&b, &mut nach, &mut verf_nach), (&c, &mut ex, &mut verf_ex)] {
                    if e.geloest() {
                        v.push((e.gesamtzeit_s - rf.gesamtzeit_s) / rf.gesamtzeit_s);
                    } else {
                        *verf += 1;
                    }
                }
            }
            eprintln!(
                "{k:9} dh {dh:5.0}: Referenz-Faelle {ref_ok:3} | vorher(w13, Steigen am Ort) {} (verfehlt {verf_vor}) | Stufen+Drift {} (verfehlt {verf_nach}) | exakt+Drift(dh={dh}) {} (verfehlt {verf_ex})",
                prozent(&mut vor),
                prozent(&mut nach),
                prozent(&mut ex)
            );
        }
    }
}





