// SPDX-License-Identifier: GPL-2.0-or-later
// Rust-Treiber der Reward-Planer-Gegenueberstellung w12 (Gegenstueck: vergleich/drv_reward.cpp).
// Eingabe wie dort ("FALL ...", Feldzeilen R/T/H/L, "END") plus "CAL fahrt gleitzahl gitter hoehenstufe" (Eichung aus dem C++-Treiber).
// Ausgabe je Fall: "E id found zeit_s expandiert npfad us" und je Pfadknoten "P x y hoehe t".
use engine_route::reward::{
    Aufgabe, Felder, Gebiet, Genau, Gleitpolare, HazardField, LandableField, Parameter, Punkt, RewardField, Risiko, Stufen, TerrainField, Wind, plane, referenz,
};
use std::io::{self, Read};
use std::time::Instant;

struct Fall {
    nx: i32,
    ny: i32,
    g: f64,
    r: Vec<f64>,
    t: Vec<f64>,
    h: Vec<f64>,
    l: Vec<f64>,
    zeit: bool,
    tsw: f64,
    tfac: f64,
    h0: f64,
    h1: f64,
}

macro_rules! num {
    ($it:expr) => {
        $it.next().unwrap().parse::<f64>().unwrap()
    };
}

fn bil(a: &[f64], f: &Fall, x: f64, y: f64) -> f64 {
    if a.is_empty() {
        return 0.0;
    }
    let fx = (x / f.g).clamp(0.0, f64::from(f.nx - 1));
    let fy = (y / f.g).clamp(0.0, f64::from(f.ny - 1));
    let mut ix = fx.floor() as i32;
    let mut iy = fy.floor() as i32;
    if ix >= f.nx - 1 {
        ix = (f.nx - 2).max(0);
    }
    if iy >= f.ny - 1 {
        iy = (f.ny - 2).max(0);
    }
    let (tx, ty) = (fx - f64::from(ix), fy - f64::from(iy));
    let ix1 = (ix + 1).min(f.nx - 1);
    let iy1 = (iy + 1).min(f.ny - 1);
    let v = |i: i32, j: i32| a[(j * f.nx + i) as usize];
    (v(ix, iy) * (1.0 - tx) + v(ix1, iy) * tx) * (1.0 - ty) + (v(ix, iy1) * (1.0 - tx) + v(ix1, iy1) * tx) * ty
}

struct Fr<'a>(&'a Fall);
impl RewardField for Fr<'_> {
    fn steigrate(&self, o: Punkt, t: f64) -> f64 {
        let f = self.0;
        let mut r = bil(&f.r, f, o.x, o.y);
        if f.zeit && t < f.tsw {
            r *= f.tfac;
        }
        r
    }
}
struct Ft<'a>(&'a Fall);
impl TerrainField for Ft<'_> {
    fn hoehe(&self, o: Punkt) -> f64 {
        bil(&self.0.t, self.0, o.x, o.y)
    }
}
struct Fh<'a>(&'a Fall);
impl HazardField for Fh<'_> {
    fn gesperrt(&self, o: Punkt, t: f64) -> bool {
        let f = self.0;
        if t < f.h0 || t >= f.h1 {
            return false;
        }
        let ix = ((o.x / f.g).round() as i32).clamp(0, f.nx - 1);
        let iy = ((o.y / f.g).round() as i32).clamp(0, f.ny - 1);
        // Zelle blockiert nur in einem Kasten +-0.45 Gitterlaengen um den Knoten (keine Entscheidung auf der Zellgrenze)
        if (o.x / f.g - f64::from(ix)).abs() > 0.45 || (o.y / f.g - f64::from(iy)).abs() > 0.45 {
            return false;
        }
        f.h[(iy * f.nx + ix) as usize] != 0.0
    }
}
struct Fl<'a>(&'a Fall);
impl LandableField for Fl<'_> {
    fn landbar(&self, o: Punkt) -> bool {
        let f = self.0;
        let ix = ((o.x / f.g).round() as i32).clamp(0, f.nx - 1);
        let iy = ((o.y / f.g).round() as i32).clamp(0, f.ny - 1);
        f.l[(iy * f.nx + ix) as usize] != 0.0
    }
}

fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let (mut fahrt, mut gl, mut gitter, mut dh) = (44.0, 39.0, 2446.0, 100.0);
    let mut out = String::new();
    // OPT exakt direkt delfin luft zeitexakt (je 0/1) und MODUS plane|ref (w13); gelten bis zur naechsten Zeile
    let mut genau = Genau::default();
    let mut refmodus = false;
    let limit_s: f64 = std::env::var("REFLIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(20.0);
    while let Some(tag) = it.next() {
        if tag == "OPT" {
            let mut b = || num!(it) as i32 != 0;
            genau = Genau { exakt: b(), direktkante: b(), delfin: b(), reserve_luftlinie: b(), zeit_exakt: b(), drift: std::env::var("DRIFT").is_ok_and(|v| v == "1"), ..Genau::default() };
            continue;
        }
        if tag == "MODUS" {
            refmodus = it.next().unwrap() == "ref";
            continue;
        }
        if tag == "CAL" {
            fahrt = num!(it);
            gl = num!(it);
            gitter = num!(it);
            dh = num!(it);
            continue;
        }
        if tag != "FALL" {
            continue;
        }
        let id = num!(it) as i32;
        let (nx, ny) = (num!(it) as i32, num!(it) as i32);
        let _g = num!(it);
        let (sx, sy, sh, gx, gy) = (num!(it) as i32, num!(it) as i32, num!(it), num!(it) as i32, num!(it) as i32);
        let zeit = num!(it) as i32 != 0;
        let (wx, wy) = (num!(it), num!(it));
        let (reserve, terrain, hazard) = (num!(it) as i32 != 0, num!(it) as i32 != 0, num!(it) as i32 != 0);
        let (h0, h1, tsw, tfac, margin, _mc) = (num!(it), num!(it), num!(it), num!(it), num!(it), num!(it));
        let mut f = Fall { nx, ny, g: gitter, r: vec![], t: vec![], h: vec![], l: vec![], zeit, tsw, tfac, h0, h1 };
        loop {
            let t2 = it.next().unwrap();
            if t2 == "END" {
                break;
            }
            let n = it.next().unwrap().parse::<usize>().unwrap();
            let v: Vec<f64> = (0..n).map(|_| it.next().unwrap().parse::<f64>().unwrap()).collect();
            match t2 {
                "R" => f.r = v,
                "T" => f.t = v,
                "H" => f.h = v,
                "L" => f.l = v,
                _ => {}
            }
        }
        let p = Parameter {
            polare: Gleitpolare { gleitzahl: gl, fahrt_ms: fahrt, sinkfaktor: 1.0 },
            wind: Wind { x_ms: wx, y_ms: wy },
            hoehenstufe_m: dh,
            min_steigrate_ms: std::env::var("MINSTEIG").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5),
            gitter_m: gitter,
            steigdecke_m: 6000.0,
            knotengrenze: 2_000_000,
            zeitstufe_s: std::env::var("ZS").ok().and_then(|v| v.parse().ok()).unwrap_or(if zeit { 120.0 } else { 60.0 }),
            zeithorizont_s: 21_600.0,
            zentrierverlust_s: 0.0,
            min_ankunft_m: 0.0,
            bodenabstand_m: margin,
            aussenlande_reserve_m: 0.0,
            uhr_versatz_s: 0.0,
            stufen: Stufen { heuristik: true, dominanz: true, reserve, zeit },
            genau,
            risiko: Risiko {
                gewicht_s: std::env::var("RISIKO_GEWICHT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0),
                schwelle: std::env::var("RISIKO_SCHWELLE").ok().and_then(|v| v.parse().ok()).unwrap_or(4.51),
            },
        };
        let a = Aufgabe { gebiet: Gebiet { nx, ny }, start: (sx, sy), start_hoehe_m: sh, ziel: (gx, gy) };
        let (fr, ft, fh, fl) = (Fr(&f), Ft(&f), Fh(&f), Fl(&f));
        let fe = Felder {
            reward: Some(&fr),
            landbar: if reserve { Some(&fl) } else { None },
            gelaende: if terrain { Some(&ft) } else { None },
            gefahr: if hazard { Some(&fh) } else { None },
            vertrauen: None,
        };
        let t0 = Instant::now();
        if refmodus {
            let r = referenz(&p, &a, &fe, Some(std::time::Duration::from_secs_f64(limit_s)), 4_000_000);
            let us = t0.elapsed().as_micros();
            match r {
                Ok(r) => {
                    let ok = r.gesamtzeit_s != engine_route::reward::KEINE_LOESUNG;
                    out.push_str(&format!(
                        "E {} {} {:.17} {} 0 {} {}\n",
                        id,
                        i32::from(ok),
                        if ok { r.gesamtzeit_s } else { -1.0 },
                        r.etiketten,
                        us,
                        i32::from(r.vollstaendig)
                    ));
                }
                Err(er) => out.push_str(&format!("E {} -1 -1 0 0 0 0 # {:?}\n", id, er)),
            }
            continue;
        }
        let res = plane(&p, &a, &fe, None);
        let us = t0.elapsed().as_micros();
        match res {
            Ok(e) => {
                let ok = e.geloest();
                out.push_str(&format!(
                    "E {} {} {:.17} {} {} {} {}\n",
                    id,
                    i32::from(ok),
                    if ok { e.gesamtzeit_s } else { -1.0 },
                    e.expandiert,
                    e.pfad.len(),
                    us,
                    0
                ));
                for q in &e.pfad {
                    out.push_str(&format!("P {:.17} {:.17} {:.9} {:.17}\n", q.x, q.y, q.hoehe_m, q.zeit_s));
                }
            }
            Err(er) => out.push_str(&format!("E {} -1 -1 0 0 0 0 # {:?}\n", id, er)),
        }
    }
    print!("{}", out);
}
