// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_plane (Rust-Seite); Format siehe vergleich/drv_k8_plane.cpp.
use computer::plane::{Plane, from_profile, keys, read_file, synchronize, write_file};
use engine_contest::settings::ContestSettings;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use profile_core::profile_map::ProfileMap;
use std::cell::Cell;
use std::fmt::Write as _;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

fn x(s: &str) -> u64 {
    if s.is_empty() { 0 } else { u64::from_str_radix(s, 16).unwrap_or(0) }
}
fn h(s: &str) -> f64 {
    f64::from_bits(x(s))
}
fn d(o: &mut String, v: f64) {
    let _ = write!(o, "{:x}", v.to_bits());
}
fn u(o: &mut String, v: u64) {
    let _ = write!(o, "{:x}", v);
}
fn txt(s: &str) -> Vec<u8> {
    let mut r = Vec::new();
    if s == "-" {
        return r;
    }
    let mut i = 0;
    while i + 2 <= s.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}
fn raw(o: &mut String, p: &[u8]) {
    for b in p {
        let _ = write!(o, "{:02x}", b);
    }
}
fn dump(o: &mut String, p: &Plane) {
    raw(o, &p.registration); o.push(' ');
    raw(o, &p.competition_id); o.push(' ');
    raw(o, &p.type_); o.push(' ');
    raw(o, &p.polar_name); o.push(' ');
    for pt in &p.polar_shape.points {
        d(o, pt.v); o.push(' ');
        d(o, pt.w); o.push(' ');
    }
    d(o, p.polar_shape.reference_mass); o.push(' ');
    d(o, p.empty_mass); o.push(' ');
    d(o, p.dry_mass_obsolete); o.push(' ');
    d(o, p.max_ballast); o.push(' ');
    d(o, p.max_speed); o.push(' ');
    d(o, p.wing_area); o.push(' ');
    u(o, p.dump_time as u64); o.push(' ');
    u(o, p.handicap as u64); o.push(' ');
    u(o, p.weglide_glider_type as u64);
}
fn put_file(path: &Path, content: &[u8]) {
    let _ = std::fs::write(path, content);
}

fn main() {
    let dir = std::env::var("TMPDIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/tmp".to_string());
    profile_core::local_path::set_single_data_path(dir.as_bytes());
    let pid = std::process::id();
    let file: PathBuf = PathBuf::from(format!("{}/k8_plane_{}.txt", dir, pid));
    let missing: PathBuf = PathBuf::from(format!("{}/k8_plane_{}_fehlt/x.txt", dir, pid));
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut o = String::new();
        let mut p = Plane::default();
        let mut map = ProfileMap::new();
        let n_message = Cell::new(0u32);
        for opfull in line.split_whitespace() {
            let mut parts = opfull.split(':');
            let op = parts.next().unwrap_or("");
            let a: Vec<&str> = parts.collect();
            let arg = |i: usize| -> &str { a.get(i).copied().unwrap_or("") };
            match op {
                "ky" => {
                    for (i, k) in [keys::POLAR, keys::POLAR_ID, keys::AIRCRAFT_REG, keys::COMPETITION_ID, keys::AIRCRAFT_TYPE, keys::POLAR_NAME,
                        keys::SAFTEY_SPEED, keys::CREW_WEIGHT_TEMPLATE, keys::BALLAST_SECS_TO_EMPTY, keys::HANDICAP, keys::WEGLIDE_AIRCRAFT_TYPE]
                        .iter().enumerate()
                    {
                        if i > 0 { o.push(' '); }
                        o.push_str(&String::from_utf8_lossy(k));
                    }
                }
                "pn" => {
                    p = Plane::zeroed();
                    map.clear();
                    n_message.set(0);
                    dump(&mut o, &p);
                }
                "sd" => {
                    let v = h(arg(1));
                    match arg(0) {
                        "p0v" => p.polar_shape.points[0].v = v,
                        "p0w" => p.polar_shape.points[0].w = v,
                        "p1v" => p.polar_shape.points[1].v = v,
                        "p1w" => p.polar_shape.points[1].w = v,
                        "p2v" => p.polar_shape.points[2].v = v,
                        "p2w" => p.polar_shape.points[2].w = v,
                        "rm" => p.polar_shape.reference_mass = v,
                        "em" => p.empty_mass = v,
                        "dm" => p.dry_mass_obsolete = v,
                        "mb" => p.max_ballast = v,
                        "ms" => p.max_speed = v,
                        "wa" => p.wing_area = v,
                        _ => {}
                    }
                    dump(&mut o, &p);
                }
                "su" => {
                    let v = x(arg(1)) as u32;
                    match arg(0) {
                        "dt" => p.dump_time = v,
                        "hc" => p.handicap = v,
                        "wg" => p.weglide_glider_type = v,
                        _ => {}
                    }
                    dump(&mut o, &p);
                }
                "st" => {
                    let t = txt(arg(1));
                    let dst: Option<&mut [u8]> = match arg(0) {
                        "rg" => Some(&mut p.registration[..]),
                        "ci" => Some(&mut p.competition_id[..]),
                        "ty" => Some(&mut p.type_[..]),
                        "pn" => Some(&mut p.polar_name[..]),
                        _ => None,
                    };
                    if let Some(dst) = dst {
                        dst.fill(0);
                        let n = t.len().min(dst.len());
                        dst[..n].copy_from_slice(&t[..n]);
                    }
                    dump(&mut o, &p);
                }
                "pr" => {
                    put_file(&file, &txt(arg(0)));
                    let r = read_file(&mut p, &file);
                    u(&mut o, r as u64);
                    o.push(' ');
                    dump(&mut o, &p);
                }
                "px" => {
                    let r = read_file(&mut p, &missing);
                    u(&mut o, r as u64);
                    o.push(' ');
                    dump(&mut o, &p);
                }
                "pw" => {
                    let _ = write_file(&p, &file);
                    raw(&mut o, &std::fs::read(&file).unwrap_or_default());
                }
                "pt" => {
                    let _ = write_file(&p, &file);
                    let mut q = Plane::zeroed();
                    let r = read_file(&mut q, &file);
                    u(&mut o, r as u64);
                    o.push(' ');
                    dump(&mut o, &q);
                }
                "pe" => o.push(if write_file(&p, &missing).is_ok() { 'K' } else { 'E' }),
                "mk" => {
                    map.set(&txt(arg(0)), &txt(arg(1)));
                    o.push('m');
                }
                "mp" => {
                    put_file(&file, &txt(arg(0)));
                    map.set_path(keys::PLANE_PATH, Some(file.to_string_lossy().as_bytes()));
                    o.push('m');
                }
                "mq" => {
                    map.set_path(keys::PLANE_PATH, Some(missing.to_string_lossy().as_bytes()));
                    o.push('m');
                }
                "pg" => {
                    from_profile(&mut p, &map, &|| n_message.set(n_message.get() + 1));
                    dump(&mut o, &p);
                    o.push(' ');
                    u(&mut o, n_message.get() as u64);
                }
                "sy" => {
                    let mut gp = GlidePolar::new(h(arg(0)), h(arg(1)), h(arg(2)));
                    let mut contest = ContestSettings::new();
                    contest.handicap = x(arg(3)) as u32;
                    let mut sp = Plane::zeroed();
                    synchronize(&p, &mut contest, &mut sp, &mut gp);
                    u(&mut o, contest.handicap as u64); o.push(' ');
                    raw(&mut o, &sp.registration); o.push(' ');
                    raw(&mut o, &sp.competition_id); o.push(' ');
                    raw(&mut o, &sp.type_); o.push(' ');
                    u(&mut o, sp.weglide_glider_type as u64); o.push(' ');
                    u(&mut o, gp.is_valid() as u64); o.push(' ');
                    for v in [gp.get_mc(), gp.get_bugs(), gp.get_ballast(), gp.get_ballast_ratio(), gp.get_reference_mass(), gp.get_empty_mass(),
                        gp.get_crew_mass(), gp.get_wing_area(), gp.get_v_min(), gp.get_v_max(), gp.get_v_best_ld(), gp.get_best_ld(),
                        gp.get_s_best_ld(), gp.get_s_min(), gp.get_s_max(), gp.get_cruise_efficiency(), gp.get_total_mass(),
                        gp.get_coefficients().a, gp.get_coefficients().b, gp.get_coefficients().c,
                        gp.get_real_coefficients().a, gp.get_real_coefficients().b, gp.get_real_coefficients().c].iter().enumerate()
                    {
                        if v.0 > 0 { o.push(' '); }
                        d(&mut o, *v.1);
                    }
                }
                _ => o.push('?'),
            }
            o.push(' ');
        }
        let _ = writeln!(w, "{}", o);
    }
    let _ = w.flush();
    let _ = std::fs::remove_file(&file);
}
