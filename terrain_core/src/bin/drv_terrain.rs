// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Prüftreiber: Gegenstück zu vergleich/drv_terrain.cpp (gleiches Zeilenprotokoll).
use std::io::{self, BufRead, Write};

use geo_core::geo_bounds::GeoBounds;
use geo_core::geo_point::GeoPoint;
use math_core::angle::Angle;
use terrain_core::height_matrix::HeightMatrix;
use terrain_core::map::RasterMap;
use terrain_core::projection::RasterProjection;
use terrain_core::settings::{Contours, SlopeShading, TerrainRendererSettings};
use terrain_core::tile::HeightMatrixIn;
use terrain_core::tile_cache::MarkerSegmentInfo;
use terrain_core::types::{ByteReader, RasterLocation, SignedRasterLocation, TerrainHeight};
use terrain_core::worldfile::load_world_file;

const FNV0: u64 = 0xcbf29ce484222325;

fn mix(h: &mut u64, v: u64) {
    *h ^= v;
    *h = h.wrapping_mul(0x100000001b3);
}

fn hx(d: f64) -> String {
    if d.is_nan() {
        return "nan".to_string();
    }
    format!("{:016x}", d.to_bits())
}

fn ud(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap_or(0))
}

fn splitmix(z: u64) -> u64 {
    let z = z.wrapping_add(0x9E3779B97F4A7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn genval(seed: u64, mode: i32, x: u64, y: u64) -> i32 {
    let h = splitmix(seed ^ x.wrapping_mul(0x9E3779B1) ^ (y << 32) ^ y.wrapping_mul(0x85EBCA6B));
    let r = h % 1000;
    const TAB: [i32; 6] = [40000, -40000, 65543, 32768, 32767, -32767];
    if r < 20 {
        return -32768;
    }
    if r < 30 {
        return TAB[((h >> 20) % 6) as usize];
    }
    if r < 80 {
        return -(((h >> 24) % 700) as i32);
    }
    if mode == 0 {
        return ((h >> 32) % 4000) as i32;
    }
    let base = 300 + ((x / 4) * 37 + (y / 4) * 61 + (seed % 97) * 11) % 1700;
    (base + (h >> 40) % 7) as i32
}

/// tempo3: ein Block wie `Mat::data` im C++-Treiber (vorher ein Vec je Zeile).
/// `inline(never)`: im Bench-Zweig (mode fest 1) eingesetzt, wurde die Schleife 60 % laenger (62 statt 38 Instr. je Wert).
#[inline(never)]
fn mat(nrows: u32, ncols: u32, seed: u64, mode: i32) -> Vec<i32> {
    let w = ncols as usize;
    let mut v = vec![0i32; nrows as usize * w];
    if w == 0 {
        return v;
    }
    for (y, row) in v.chunks_exact_mut(w).enumerate() {
        for (x, d) in row.iter_mut().enumerate() {
            *d = genval(seed, mode, x as u64, y as u64);
        }
    }
    v
}

struct Drv {
    mp: RasterMap,
    saved: Vec<u8>,
    hm: HeightMatrix,
}

fn amin(a: Angle, b: Angle) -> Angle {
    if b < a { b } else { a }
}
fn amax(a: Angle, b: Angle) -> Angle {
    if a < b { b } else { a }
}

fn mkbounds(lon_min: f64, lon_max: f64, lat_min: f64, lat_max: f64) -> GeoBounds {
    let a = Angle::degrees(lon_min);
    let b = Angle::degrees(lon_max);
    let c = Angle::degrees(lat_min);
    let d = Angle::degrees(lat_max);
    GeoBounds::from_nw_se(GeoPoint::new(amin(a, b), amax(c, d)), GeoPoint::new(amax(a, b), amin(c, d)))
}

fn bounds_str(b: &GeoBounds) -> String {
    if !b.is_valid() {
        return "inv".to_string();
    }
    format!(
        "{} {} {} {}",
        hx(b.get_west().native_value()),
        hx(b.get_east().native_value()),
        hx(b.get_south().native_value()),
        hx(b.get_north().native_value())
    )
}

fn geop(p: &GeoPoint) -> String {
    if !p.is_valid() {
        return "inv".to_string();
    }
    format!("{} {}", hx(p.longitude.native_value()), hx(p.latitude.native_value()))
}

fn gnat(a: &str, b: &str) -> GeoPoint {
    GeoPoint::new(Angle::native(ud(a)), Angle::native(ud(b)))
}

// tol2 (06.12.): Werte neben dem Hash (Hash bleibt eigenes Feld). Gegenstueck zu stat1() in vergleich/drv_terrain.cpp.
fn stat1(tag: &str, v: &[i32], width: usize) -> String {
    let n = v.len();
    let mut o = format!(" {} {}", tag, n);
    if n == 0 {
        return o;
    }
    let mn = *v.iter().min().unwrap();
    let mx = *v.iter().max().unwrap();
    let sum: i64 = v.iter().map(|&x| x as i64).sum();
    o.push_str(&format!(" {} {} {}", mn, mx, sum));
    let row = if width > 0 { width } else { n.div_ceil(32).max(1) };
    let rows = n.div_ceil(row);
    let g = rows.div_ceil(32);
    let chunk = row * g;
    o.push_str(&format!(" R {}", n.div_ceil(chunk)));
    for c in v.chunks(chunk) {
        let s: i64 = c.iter().map(|&x| x as i64).sum();
        o.push_str(&format!(" {}", s));
    }
    let step = n.div_ceil(40).max(16);
    let mut idx = std::collections::BTreeSet::new();
    let mut i = 0;
    while i < n {
        idx.insert(i);
        i += step;
    }
    idx.insert(n - 1);
    if width > 0 {
        idx.insert((n - 1).min(width - 1));
        idx.insert(n.saturating_sub(width));
    }
    o.push_str(&format!(" P {}", idx.len()));
    for i in idx {
        o.push_str(&format!(" {}", v[i]));
    }
    o
}

fn toint(v: &[TerrainHeight]) -> Vec<i32> {
    v.iter().map(|t| t.get_value() as i32).collect()
}

fn vals(v: &[TerrainHeight], width: usize) -> String {
    let mut h = FNV0;
    for t in v {
        mix(&mut h, t.get_value() as u16 as u64);
    }
    let mut s = format!("V {} {}", v.len(), h);
    for t in v.iter().take(4) {
        s.push_str(&format!(" {:04x}", t.get_value() as u16));
    }
    s.push_str(&stat1("ST", &toint(v), width));
    s
}

impl Drv {
    fn norm_tiles(&mut self) {
        let c = &mut self.mp.cache;
        for i in 0..c.tiles.get_size() {
            let t = c.tiles.get_linear_mut(i);
            t.distance = 0;
            t.request = false;
            if !t.is_defined() {
                t.end = RasterLocation::new(0, 0);
            }
        }
    }

    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    fn state(&self, data: bool) -> String {
        let c = &self.mp.cache;
        let ov = c.overview.get_size();
        let mut o = format!(
            "S {} {} {} {} {} {} {} {} {} {} {}",
            c.size.x,
            c.size.y,
            c.tile_size.0,
            c.tile_size.1,
            c.tiles.get_width(),
            c.tiles.get_height(),
            bounds_str(&c.bounds),
            c.dirty as u8,
            c.serial,
            ov.x,
            ov.y
        );
        let mut hs = FNV0;
        for s in &c.segments {
            mix(&mut hs, s.file_offset as u64);
            mix(&mut hs, s.tile as u64);
            mix(&mut hs, s.count as u64);
        }
        o.push_str(&format!(" seg {} {}", c.segments.len(), hs));
        let mut ht = FNV0;
        let (mut nd, mut nl) = (0u32, 0u32);
        let mut tt = String::new();
        let mut ntt = 0u32;
        let mut first_stat: Option<String> = None;
        let mut g: Option<(i32, i32)> = None;
        let mut gsum = 0i64;
        for i in 0..c.tiles.get_size() {
            let t = c.tiles.get_linear(i);
            mix(&mut ht, t.is_defined() as u64);
            mix(&mut ht, t.start.x as u64);
            mix(&mut ht, t.start.y as u64);
            mix(&mut ht, t.request as u64);
            mix(&mut ht, t.distance as u64);
            if t.is_defined() {
                nd += 1;
                mix(&mut ht, t.end.x as u64);
                mix(&mut ht, t.end.y as u64);
                mix(&mut ht, t.size.x as u64);
                mix(&mut ht, t.size.y as u64);
            }
            mix(&mut ht, t.is_loaded() as u64);
            if t.is_loaded() {
                nl += 1;
                let bs = t.buffer.get_size();
                mix(&mut ht, bs.x as u64);
                mix(&mut ht, bs.y as u64);
                if data {
                    let p = t.buffer.data.raw();
                    let m = bs.x as usize * bs.y as usize;
                    for k in 0..m {
                        mix(&mut ht, p[k].get_value() as u16 as u64);
                    }
                    if m > 0 {
                        let iv = toint(&p[..m]);
                        let mn = *iv.iter().min().unwrap();
                        let mx = *iv.iter().max().unwrap();
                        let sm: i64 = iv.iter().map(|&x| x as i64).sum();
                        g = Some(match g {
                            None => (mn, mx),
                            Some((a, b)) => (a.min(mn), b.max(mx)),
                        });
                        gsum += sm;
                        if ntt < 8 {
                            tt.push_str(&format!(" {} {} {}", mn, mx, sm));
                            ntt += 1;
                        }
                        if first_stat.is_none() {
                            first_stat = Some(stat1("TF", &iv, bs.x as usize));
                        }
                    }
                }
            }
        }
        o.push_str(&format!(" tiles {} {} {}", nd, nl, ht));
        if let (true, Some((gmn, gmx))) = (data, g) {
            o.push_str(&format!(" TS {} {} {} TT {}{}", gmn, gmx, gsum, ntt, tt));
            o.push_str(first_stat.as_deref().unwrap_or(""));
        }
        if data && c.overview.is_defined() {
            let mut hv = FNV0;
            let p = c.overview.data.raw();
            for k in 0..(ov.x as usize * ov.y as usize) {
                mix(&mut hv, p[k].get_value() as u16 as u64);
            }
            o.push_str(&format!(" ov {} max {}", hv, c.get_max_elevation().get_value() as i32));
            let m = ov.x as usize * ov.y as usize;
            o.push_str(&stat1("OV", &toint(&p[..m]), ov.x as usize));
        }
        o
    }

    fn setsize(&mut self, sx: u32, sy: u32, tsx: u32, tsy: u32, ntx: u32, nty: u32) {
        self.mp.cache.set_size(
            RasterLocation::new(sx, sy),
            (tsx as u16, tsy as u16),
            RasterLocation::new(ntx, nty),
        );
    }
}

#[allow(clippy::eq_op)] // bitgleich zu C++
fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut d = Drv { mp: RasterMap::new(), saved: Vec::new(), hm: HeightMatrix::new() };
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let cmd = match it.next() {
            Some(c) => c,
            None => continue,
        };
        macro_rules! s {
            () => {
                it.next().unwrap_or("0")
            };
        }
        macro_rules! u {
            () => {
                s!().parse::<u64>().unwrap_or(0) as u32
            };
        }
        macro_rules! i {
            () => {
                s!().parse::<i64>().unwrap_or(0) as i32
            };
        }
        macro_rules! u64v {
            () => {
                s!().parse::<u64>().unwrap_or(0)
            };
        }
        let res: String = match cmd {
            "setup" => {
                let (sx, sy, tsx, tsy, ntx, nty) = (u!(), u!(), u!(), u!(), u!(), u!());
                let (a, b, c, e) = (ud(s!()), ud(s!()), ud(s!()), ud(s!()));
                d.mp = RasterMap::default();
                d.setsize(sx, sy, tsx, tsy, ntx, nty);
                d.mp.cache.set_lat_lon_bounds(a, b, c, e);
                d.mp.update_projection();
                d.state(true)
            }
            "resize" => {
                let (sx, sy, tsx, tsy, ntx, nty) = (u!(), u!(), u!(), u!(), u!(), u!());
                d.setsize(sx, sy, tsx, tsy, ntx, nty);
                d.state(true)
            }
            "bounds" => {
                let (a, b, c, e) = (ud(s!()), ud(s!()), ud(s!()), ud(s!()));
                d.mp.cache.set_lat_lon_bounds(a, b, c, e);
                d.mp.update_projection();
                d.state(true)
            }
            "reset" => {
                d.mp.cache.reset();
                d.state(true)
            }
            "seg" => {
                let (off, tile, cnt) = (u!(), u!(), u!());
                let mut sg = MarkerSegmentInfo::new(off, tile as i32);
                sg.count = cnt as u16;
                d.mp.cache.append_segment(sg);
                d.state(true)
            }
            "starttile" => {
                let idx = u!();
                d.mp.cache.start_tile(idx);
                d.state(true)
            }
            "findseg" => {
                let off = u!();
                match d.mp.cache.find_marker_segment(off) {
                    None => "FS none".to_string(),
                    Some(s) => format!("FS {} {} {}", s.file_offset, s.tile, s.count),
                }
            }
            "ovtile" => {
                let (idx, sx, sy, ex, ey, nr, nc) = (u!(), u!(), u!(), u!(), u!(), u!(), u!());
                let seed = u64v!();
                let mode = i!();
                let m = mat(nr, nc, seed, mode);
                d.mp.cache.put_overview_tile(
                    idx,
                    RasterLocation::new(sx, sy),
                    RasterLocation::new(ex, ey),
                    &HeightMatrixIn { numrows: nr, numcols: nc, data: &m },
                );
                d.state(true)
            }
            "poll" => {
                let (px, py) = (i!(), i!());
                let rad = u!();
                let r = d.mp.cache.poll_tiles(SignedRasterLocation::new(px, py), rad);
                let c = &d.mp.cache;
                let mut o = format!("P {} {} {}", r as u8, c.dirty as u8, c.request_tiles.len());
                for t in &c.request_tiles {
                    o.push_str(&format!(" {}", t));
                }
                format!("{} {}", o, d.state(true))
            }
            "tdata" => {
                let idx = u!();
                let seed = u64v!();
                let mode = i!();
                let (defined, sz) = {
                    let t = d.mp.cache.tiles.get_linear(idx as usize);
                    (t.is_defined(), t.size)
                };
                if defined {
                    let m = mat(sz.y, sz.x, seed, mode);
                    d.mp.cache.put_tile_data(
                        idx,
                        &HeightMatrixIn { numrows: sz.y, numcols: sz.x, data: &m },
                    );
                }
                d.state(true)
            }
            "tdatas" => {
                let seed = u64v!();
                let mode = i!();
                let idxs: Vec<u32> = it.by_ref().map(|x| x.parse::<u64>().unwrap_or(0) as u32).collect();
                for idx in idxs {
                    let (defined, sz) = {
                        let t = d.mp.cache.tiles.get_linear(idx as usize);
                        (t.is_defined(), t.size)
                    };
                    if defined {
                        let m = mat(sz.y, sz.x, seed.wrapping_add(idx as u64), mode);
                        d.mp.cache.put_tile_data(
                            idx,
                            &HeightMatrixIn { numrows: sz.y, numcols: sz.x, data: &m },
                        );
                    }
                }
                d.state(true)
            }
            "finish" => {
                d.mp.cache.finish_tile_update();
                d.state(true)
            }
            "height" => {
                let (x, y) = (u!(), u!());
                format!("H {}", d.mp.cache.get_height(RasterLocation::new(x, y)).get_value() as i32)
            }
            "interp" => {
                let (x, y) = (u!(), u!());
                format!(
                    "H {}",
                    d.mp.cache.get_interpolated_height(RasterLocation::new(x, y)).get_value() as i32
                )
            }
            "scan" => {
                let (sx, sy, ex, ey, n) = (u!(), u!(), u!(), u!(), u!());
                let ip = i!();
                let mut v = vec![TerrainHeight::new(0x5555); n as usize];
                d.mp.cache.scan_line(
                    RasterLocation::new(sx, sy),
                    RasterLocation::new(ex, ey),
                    &mut v,
                    n,
                    ip != 0,
                );
                vals(&v, 0)
            }
            "fint" => {
                let (ox, oy, dx, dy) = (i!(), i!(), i!(), i!());
                let (ho, hd, sf, hc, hs, cl) = (i!(), i!(), i!(), i!(), i!(), i!());
                match d.mp.cache.first_intersection(
                    SignedRasterLocation::new(ox, oy),
                    SignedRasterLocation::new(dx, dy),
                    ho,
                    hd,
                    sf,
                    hc,
                    hs,
                    cl != 0,
                ) {
                    None => "F none".to_string(),
                    Some(r) => format!("F {} {} {}", r.location.x, r.location.y, r.height),
                }
            }
            "gint" => {
                let (ox, oy, dx, dy) = (i!(), i!(), i!(), i!());
                let (ho, sf, fl) = (i!(), i!(), i!());
                let r = d.mp.cache.ground_intersection(
                    SignedRasterLocation::new(ox, oy),
                    SignedRasterLocation::new(dx, dy),
                    ho,
                    sf,
                    fl,
                );
                format!("G {} {}", r.x, r.y)
            }
            "mheight" | "minterp" => {
                let (a, b) = (s!(), s!());
                let p = gnat(a, b);
                let h = if cmd == "mheight" {
                    d.mp.get_height(&p)
                } else {
                    d.mp.get_interpolated_height(&p)
                };
                format!("H {}", h.get_value() as i32)
            }
            "mscan" => {
                let (a, b, c, e) = (s!(), s!(), s!(), s!());
                let n = u!();
                let ip = i!();
                let mut v = vec![TerrainHeight::new(0x5555); n as usize];
                d.mp.scan_line(&gnat(a, b), &gnat(c, e), &mut v, n, ip != 0);
                vals(&v, 0)
            }
            "mfint" => {
                let (a, b) = (s!(), s!());
                let ho = i!();
                let (c, e) = (s!(), s!());
                let (hd, hv, hc, hs) = (i!(), i!(), i!(), i!());
                let r = d.mp.first_intersection(&gnat(a, b), ho, &gnat(c, e), hd, hv, hc, hs);
                format!("MF {} {}", geop(&r.location), r.height)
            }
            "mgint" => {
                let (a, b) = (s!(), s!());
                let (ho, hg) = (i!(), i!());
                let (c, e) = (s!(), s!());
                let fl = i!();
                let r = d.mp.ground_intersection(&gnat(a, b), ho, hg, &gnat(c, e), fl);
                format!("MG {}", geop(&r))
            }
            "mmisc" => {
                let (a, b) = (s!(), s!());
                let px = u!();
                let p = gnat(a, b);
                let rc = &d.mp.cache;
                format!(
                    "MM {} {} {} {} {} | {} {} {} {} {} {} {} {} {}",
                    d.mp.is_defined() as u8,
                    d.mp.is_inside(&p) as u8,
                    geop(&d.mp.get_map_center()),
                    d.mp.is_dirty() as u8,
                    hx(d.mp.pixel_distance(&p, px)),
                    rc.is_valid() as u8,
                    rc.is_dirty() as u8,
                    rc.get_serial(),
                    d.mp.get_serial(),
                    rc.get_size().x,
                    rc.get_size().y,
                    rc.get_fine_size().x,
                    rc.get_fine_size().y,
                    if rc.is_valid() { bounds_str(rc.get_bounds()) } else { "inv".to_string() }
                )
            }
            "tundef" => {
                let idx = u!();
                if (idx as usize) < d.mp.cache.tiles.get_size()
                    && !d.mp.cache.tiles.get_linear(idx as usize).is_defined() {
                        d.mp.cache.tiles.get_linear_mut(idx as usize).set_request();
                        let m = mat(1, 1, 5, 0);
                        d.mp.cache.put_tile_data(idx, &HeightMatrixIn { numrows: 1, numcols: 1, data: &m });
                        d.mp.cache.tiles.get_linear_mut(idx as usize).clear_request();
                    }
                d.state(true)
            }
            "acc" => {
                let (idx, x, y) = (u!() as usize, u!(), u!());
                let (a, b, c, e) = (ud(s!()), ud(s!()), ud(s!()), ud(s!()));
                let mut o = String::from("ACC");
                {
                    let f = terrain_core::tile::RasterTile::new();
                    o += &format!(" {}", f.is_defined() as u8);
                }
                let cache = &mut d.mp.cache;
                if idx < cache.tiles.get_size() {
                    let t = cache.tiles.get_linear_mut(idx);
                    let r0 = t.is_requested();
                    o += &format!(" {} {}", r0 as u8, t.get_distance());
                    t.set_request();
                    o += &format!(" {}", t.is_requested() as u8);
                    t.clear_request();
                    o += &format!(" {}", t.is_requested() as u8);
                    if r0 {
                        t.set_request();
                    }
                }
                if x < cache.tiles.get_width() && y < cache.tiles.get_height() {
                    let _ = cache.tiles.get_mut(x, y);
                    o += &format!(" g{}", cache.tiles.get(x, y).is_defined() as u8);
                }
                {
                    let dc = terrain_core::tile_cache::RasterTileCache::default();
                    o += &format!(" d{}{}", dc.is_valid() as u8, dc.get_serial());
                }
                o += &format!(" me{}", cache.get_max_elevation().get_value());
                o += if cache.tiles.capacity() >= cache.tiles.get_size() { " cap1" } else { " cap0" };
                let bb = mkbounds(a, b, c, e);
                if bb.is_valid() {
                    cache.set_bounds(bb);
                    o += &format!(" {}", bounds_str(cache.get_bounds()));
                }
                o
            }
            "proj" => {
                let (a, b, c, e) = (ud(s!()), ud(s!()), ud(s!()), ud(s!()));
                let (sx, sy) = (u!(), u!());
                let (e_s, f_s) = (s!(), s!());
                let px = u!();
                let dist = ud(s!());
                let mut pr = RasterProjection::new();
                pr.set(&mkbounds(a, b, c, e), sx, sy);
                let (ev, fv) = (ud(e_s), ud(f_s));
                let p = GeoPoint::new(Angle::degrees(ev), Angle::degrees(fv));
                let fi = pr.project_fine(&p);
                let co = pr.project_coarse(&p);
                let ro = pr.project_coarse_round(&p);
                let uf = pr.unproject_fine(fi);
                let uc = pr.unproject_coarse(co);
                format!(
                    "PR {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                    pr.left,
                    pr.top,
                    hx(pr.x_scale),
                    hx(pr.y_scale),
                    fi.x,
                    fi.y,
                    co.x,
                    co.y,
                    ro.x,
                    ro.y,
                    geop(&uf),
                    geop(&uc),
                    hx(pr.fine_pixel_distance(&p, px)),
                    hx(pr.coarse_pixel_distance(&p, px)),
                    pr.distance_pixels_fine(dist),
                    pr.distance_pixels_coarse(dist),
                    pr.angle_to_width(Angle::degrees(fv)),
                    pr.angle_to_height(Angle::degrees(fv)),
                    hx(pr.width_to_angle(px as f64).native_value()),
                    hx(pr.height_to_angle(px as f64).native_value())
                )
            }
            "save" => match d.mp.cache.save_cache() {
                Ok(v) => {
                    let mut h = FNV0;
                    for b in &v {
                        mix(&mut h, *b as u64);
                    }
                    let r = format!("SAVE {} {}", v.len(), h);
                    d.saved = v;
                    r
                }
                Err(e) => format!("SAVE err {}", e.0),
            },
            "load" => {
                let mode = i!();
                let a = u64v!();
                let b = u64v!();
                let mut buf = d.saved.clone();
                match mode {
                    1 => {
                        if (a as usize) < buf.len() {
                            buf.truncate(a as usize);
                        }
                    }
                    2 => {
                        if (a as usize) < buf.len() {
                            buf[a as usize] ^= b as u8;
                        }
                    }
                    3
                        if a as usize + 4 <= buf.len() => {
                            buf[a as usize..a as usize + 4].copy_from_slice(&(b as u32).to_le_bytes());
                        }
                    _ => {}
                }
                d.mp = RasterMap::new();
                let r = d.mp.load_cache(&mut ByteReader::new(&buf));
                let (ok, msg) = match r {
                    Ok(()) => (true, String::new()),
                    Err(e) => (false, e.0),
                };
                d.norm_tiles();
                let st = d.state(ok);
                format!("L {} {}", if ok { "ok".to_string() } else { format!("err {}", msg) }, st)
            }
            "th" => {
                let (v, di, dw) = (i!() as i16, i!(), i!());
                let h = TerrainHeight::new(v);
                let t = match h.get_type() {
                    terrain_core::types::TerrainType::Ground => 0,
                    terrain_core::types::TerrainType::Water => 1,
                    terrain_core::types::TerrainType::Unknown => 2,
                };
                format!(
                    "TH {} {} {} {} {} {} {} {}",
                    h.is_invalid() as i32, h.is_water() as i32, h.is_special() as i32, t, h.get_value(), h.get_value_or_0(),
                    h.to_double(di as f64, dw as f64) as i64, TerrainHeight::INVALID.is_invalid() as i32
                )
            }
            "rl" => {
                let (x, y, x2, y2, bits) = (u!(), u!(), u!(), u!(), u!());
                let a = terrain_core::types::RasterLocation::new(x, y);
                let b = terrain_core::types::RasterLocation::new(x2, y2);
                let (r1, r2, r3, r4, r5) = (a.shr(bits), a.shl(bits), a.rounding_right_shift(bits), a.wrapping_sub(b), a.wrapping_add(b));
                format!(
                    "RL {} {} {} {} {} {} {} {} {} {} {}",
                    r1.x, r1.y, r2.x, r2.y, r3.x, r3.y, r4.x, r4.y, r5.x, r5.y, a.manhattan_distance(b)
                )
            }
            "hmfill" => {
                let (a, b, c, e) = (ud(s!()), ud(s!()), ud(s!()), ud(s!()));
                let (w, h) = (u!(), u!());
                let ip = i!();
                d.hm.fill(&d.mp, &mkbounds(a, b, c, e), (w, h), ip != 0);
                let v: Vec<TerrainHeight> = d.hm.data[..(w as usize * h as usize)].to_vec();
                let sz = d.hm.get_size();
                format!("HM {} {} {}", sz.0, sz.1, vals(&v, w as usize))
            }
            "hmq" => {
                let (w, h, q) = (u!(), u!(), u!());
                let mut m2 = HeightMatrix::new();
                m2.set_size_quantised((w, h), q);
                let sz = m2.get_size();
                format!("HQ {} {}", sz.0, sz.1)
            }
            "wf" => {
                let hexs = s!().to_string();
                let (w, h) = (u!(), u!());
                let bounds = if hexs == "-" {
                    load_world_file(None, w, h)
                } else {
                    let bytes: Vec<u8> = (0..hexs.len() / 2)
                        .map(|k| u8::from_str_radix(&hexs[2 * k..2 * k + 2], 16).unwrap_or(0))
                        .collect();
                    load_world_file(Some(&bytes), w, h)
                };
                format!("WF {}", bounds_str(&bounds))
            }
            "ts" => {
                let mut v = [0i32; 12];
                for x in v.iter_mut() {
                    *x = i!();
                }
                let mk = |o: usize| TerrainRendererSettings {
                    enable: v[o] & 1 != 0,
                    slope_shading: match v[o + 1] & 3 {
                        0 => SlopeShading::Off,
                        1 => SlopeShading::Fixed,
                        2 => SlopeShading::Sun,
                        _ => SlopeShading::Wind,
                    },
                    contrast: v[o + 2] as i16,
                    brightness: v[o + 3] as i16,
                    ramp: v[o + 4] as u16,
                    contours: if v[o + 5] & 1 != 0 { Contours::On } else { Contours::Off },
                };
                let (s1, s2) = (mk(0), mk(6));
                let mut s3 = TerrainRendererSettings::default();
                s3.set_defaults();
                format!(
                    "TS {}{}{} {} {} {} {} {} {} {}",
                    (s1 == s2) as u8,
                    (s1 != s2) as u8,
                    (s1 == s1) as u8,
                    s3.enable as u8,
                    s3.slope_shading as i32,
                    s3.contrast,
                    s3.brightness,
                    s3.ramp,
                    s3.contours as i32,
                    TerrainRendererSettings::NUM_RAMPS
                )
            }
            "bench" => {
                // tol2: Mikro-Benchmark (kein Teil des Vergleichs); Gegenstueck zu "bench" in drv_terrain.cpp
                let w = s!().to_string();
                let reps = u!().max(1);
                let nops = u64v!();
                let nops = if nops == 0 { 100000 } else { nops };
                let (sx, sy) = (d.mp.cache.size.x as u64, d.mp.cache.size.y as u64);
                let mut t: Vec<f64> = Vec::new();
                let mut sink: u64 = 0;
                for _ in 0..reps {
                    let mut st: u64 = 88172645463325252;
                    sink = 0;
                    let mut ids: Vec<u32> = Vec::new();
                    let mut ms: Vec<(u32, u32, Vec<i32>)> = Vec::new();
                    let mut units = nops;
                    // tempo3: matgen = nur Matrizen erzeugen (Abzugswert fuer Instruktionen je Kachel)
                    if w == "tdata" || w == "ovtile" || w == "matgen" {
                        for i in 0..d.mp.cache.tiles.get_size() {
                            let tt = d.mp.cache.tiles.get_linear(i);
                            if tt.is_defined() {
                                ids.push(i as u32);
                                ms.push((tt.size.y, tt.size.x, mat(tt.size.y, tt.size.x, 7 + i as u64, 1)));
                            }
                        }
                        units = ids.len() as u64;
                    }
                    let bb = *d.mp.cache.get_bounds();
                    let t0 = std::time::Instant::now();
                    match w.as_str() {
                        "tdata" => {
                            for k in 0..ids.len() {
                                let (r, c2, m) = &ms[k];
                                d.mp.cache.put_tile_data(ids[k], &HeightMatrixIn { numrows: *r, numcols: *c2, data: m });
                            }
                        }
                        "ovtile" => {
                            for k in 0..ids.len() {
                                let (r, c2, m) = &ms[k];
                                let (st0, en0) = {
                                    let tt = d.mp.cache.tiles.get_linear(ids[k] as usize);
                                    (tt.start, tt.end)
                                };
                                d.mp.cache.put_overview_tile(ids[k], st0, en0, &HeightMatrixIn { numrows: *r, numcols: *c2, data: m });
                            }
                        }
                        "height" => {
                            for _ in 0..nops {
                                st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                let h = d.mp.cache.get_height(RasterLocation::new(((st >> 33) % sx) as u32, ((st >> 13) % sy) as u32));
                                sink = sink.wrapping_add(h.get_value() as u16 as u64);
                            }
                        }
                        "interp" => {
                            for _ in 0..nops {
                                st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                let h = d.mp.cache.get_interpolated_height(RasterLocation::new(((st >> 33) % (sx << 8)) as u32, ((st >> 13) % (sy << 8)) as u32));
                                sink = sink.wrapping_add(h.get_value() as u16 as u64);
                            }
                        }
                        "scan" => {
                            let mut v = vec![TerrainHeight::new(0); 2048];
                            for _ in 0..nops {
                                st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                d.mp.cache.scan_line(
                                    RasterLocation::new(((st >> 33) % (sx << 8)) as u32, ((st >> 13) % (sy << 8)) as u32),
                                    RasterLocation::new(((st >> 43) % (sx << 8)) as u32, ((st >> 23) % (sy << 8)) as u32),
                                    &mut v,
                                    2048,
                                    true,
                                );
                                sink = sink.wrapping_add(v[((st >> 50) % 2048) as usize].get_value() as u16 as u64);
                            }
                        }
                        "hm" => {
                            for k in 0..nops {
                                d.hm.fill(&d.mp, &bb, (256, 256), true);
                                sink = sink.wrapping_add(d.hm.data[((k * 977) % (256 * 256)) as usize].get_value() as u16 as u64);
                            }
                        }
                        "mheight" => {
                            let (w0, e0, s0, n0) = (bb.get_west().native_value(), bb.get_east().native_value(), bb.get_south().native_value(), bb.get_north().native_value());
                            for _ in 0..nops {
                                st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                let fx = ((st >> 33) % 1000000) as f64 / 1e6;
                                let fy = ((st >> 13) % 1000000) as f64 / 1e6;
                                let p = GeoPoint::new(Angle::native(w0 + fx * (e0 - w0)), Angle::native(s0 + fy * (n0 - s0)));
                                sink = sink.wrapping_add(d.mp.get_interpolated_height(&p).get_value() as u16 as u64);
                            }
                        }
                        // tempo5: Gleitpfad-Strahlen bis 300 Rasterzellen je Achse; raygen = nur Eingaben erzeugen (Abzugswert)
                        "raygen" | "fint" | "gint" | "mfint" | "mgint" => {
                            let kind = w.as_str();
                            let (w0, s0) = (bb.get_west().native_value(), bb.get_south().native_value());
                            let (px, py) = ((bb.get_east().native_value() - w0) / sx as f64, (bb.get_north().native_value() - s0) / sy as f64);
                            let geo = |x: i32, y: i32| GeoPoint::new(Angle::native(w0 + x as f64 * px), Angle::native(s0 + y as f64 * py));
                            for k in 0..nops {
                                st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                let (ox, oy) = (((st >> 33) % sx) as i32, ((st >> 13) % sy) as i32);
                                st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                                let (ex, ey) = (((st >> 33) % 601) as i32 - 300, ((st >> 13) % 601) as i32 - 300);
                                let ho = 1500 + ((st >> 45) % 2000) as i32;
                                let g = 2 + ((st >> 3) % 5) as i32;
                                let dist = (ex.abs() + ey.abs()).max(1);
                                let o = SignedRasterLocation::new(ox, oy);
                                let e = SignedRasterLocation::new(ox + ex, oy + ey);
                                let v: u64 = match kind {
                                    "raygen" => (ox + oy + ex + ey + ho + g + dist) as u64,
                                    "fint" => match d.mp.cache.first_intersection(o, e, ho, ho - g * dist, g << 12, 5000, 150, (k & 1) != 0) {
                                        Some(r) => (r.location.x as u64 * 31)
                                            .wrapping_add(r.location.y as u64 * 17)
                                            .wrapping_add(r.height as u64),
                                        None => 1,
                                    },
                                    "gint" => {
                                        let r = d.mp.cache.ground_intersection(o, e, ho, g << 12, 200);
                                        (r.x as u64).wrapping_mul(31).wrapping_add(r.y as u64)
                                    }
                                    _ => {
                                        let (a, b) = (geo(ox, oy), geo(ox + ex, oy + ey));
                                        let (q, h) = if kind == "mfint" {
                                            let r = d.mp.first_intersection(&a, ho, &b, ho - g * dist, g * dist, 5000, 150);
                                            (r.location, r.height)
                                        } else {
                                            (d.mp.ground_intersection(&a, ho, g * dist, &b, 200), 0)
                                        };
                                        if q.is_valid() {
                                            q.longitude.native_value().to_bits()
                                                .wrapping_add(q.latitude.native_value().to_bits().wrapping_mul(3))
                                                .wrapping_add(h as u64)
                                        } else {
                                            1
                                        }
                                    }
                                };
                                sink = sink.wrapping_add(v);
                            }
                        }
                        _ => {}
                    }
                    t.push(t0.elapsed().as_nanos() as f64 / units.max(1) as f64);
                }
                t.sort_by(|a, b| a.partial_cmp(b).unwrap());
                format!("BENCH {} {} {}", w, t[t.len() / 2] as i64, sink)
            }
            "sort" => {
                let n = u!() as usize;
                let key: Vec<i32> = (0..n).map(|_| i!()).collect();
                let mut idx: Vec<u16> = (0..n as u16).collect();
                terrain_core::libcxx_sort::sort_by(&mut idx[..], |&a, &b| key[a as usize] < key[b as usize]);
                let mut r = String::from("SORT");
                for v in idx {
                    r.push_str(&format!(" {}", v));
                }
                r
            }
            _ => "unbekannt".to_string(),
        };
        writeln!(out, "{}", res).unwrap();
    }
}
