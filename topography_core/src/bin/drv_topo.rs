// SPDX-License-Identifier: GPL-2.0-or-later
// Pruefreiber topography_core, Gegenstueck zu vergleich/drv_topo.cpp (gleiches Zeilenprotokoll und Ausgabeformat).
use geo_core::geo_bounds::GeoBounds;
use geo_core::GeoPoint;
use math_core::Angle;
use std::io::{self, BufRead, Write};
use std::rc::Rc;
use topography_core::bits::ms_get_next_bit;
use topography_core::index::{parse_topography_index_line, Bgra8Color, ResourceId, TopographyIndexEntry};
use topography_core::mapprimitive::{LineObj, PointObj, RectObj, ShapeObj};
use topography_core::mapshape::{ms_shapefile_open_virtual_file, MS_SUCCESS};
use topography_core::zipdir::zzip_open_rb;
use topography_core::mapxbase::ms_dbf_open;
use topography_core::shape_file::ShapeFile;
use topography_core::topography_file::{window_map_scale, TopographyFile};
use topography_core::topography_store::TopographyStore;
use topography_core::xshape::XShape;
use topography_core::zipdir::ZipDir;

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
fn hh(h: u64) -> String {
    format!("{:016x}", h)
}
fn hexs(s: &[u8]) -> String {
    s.iter().map(|c| format!("{:02x}", c)).collect()
}
fn unhex(h: &str) -> Vec<u8> {
    if h == "-" {
        return Vec::new();
    }
    let b = h.as_bytes();
    let mut o = Vec::new();
    let mut i = 0;
    while i + 1 < b.len() {
        o.push(u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    o
}
fn splitmix(z: u64) -> u64 {
    let mut z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

struct Tok<'a> {
    it: std::str::SplitWhitespace<'a>,
}
impl<'a> Tok<'a> {
    fn new(l: &'a str) -> Self {
        Tok { it: l.split_whitespace() }
    }
    fn s(&mut self) -> String {
        self.it.next().unwrap_or("").to_string()
    }
    fn n(&mut self) -> i64 {
        self.s().parse::<i64>().unwrap_or(0)
    }
    fn d(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(&self.s(), 16).unwrap_or(0))
    }
}

fn load_fs(t: &mut Tok) -> Rc<ZipDir> {
    let mut z = ZipDir::new();
    let nf = t.n();
    for _ in 0..nf {
        let name = t.s();
        let tok = t.s();
        // "hex:n" = hex-Kopf plus n Nullbytes
        let (hexpart, pad) = match tok.find(':') {
            Some(c) => (tok[..c].to_string(), tok[c + 1..].parse::<usize>().unwrap()),
            None => (tok.clone(), 0),
        };
        let mut data = unhex(&hexpart);
        data.resize(data.len() + pad, 0);
        z.add(name.as_bytes(), data);
    }
    Rc::new(z)
}

fn rid_name(r: ResourceId) -> String {
    match r.0 {
        None => "-".to_string(),
        Some(s) => s.to_string(),
    }
}

fn pts_str(p: &[PointObj]) -> String {
    let n = p.len();
    let mut o = format!("{}:", n);
    if n <= 24 {
        for (i, q) in p.iter().enumerate() {
            if i > 0 {
                o.push(';');
            }
            o += &format!("{},{},{},{}", hx(q.x), hx(q.y), hx(q.z), hx(q.m));
        }
    } else {
        let mut h = FNV0;
        for q in p {
            mix(&mut h, q.x.to_bits());
            mix(&mut h, q.y.to_bits());
            mix(&mut h, q.z.to_bits());
            mix(&mut h, q.m.to_bits());
        }
        o += &format!("H{}", hh(h));
    }
    o
}

fn shape_str(s: &ShapeObj) -> String {
    let mut o = format!(
        "T{} i{} b{},{},{},{} L{}",
        s.type_,
        s.index,
        hx(s.bounds.minx),
        hx(s.bounds.miny),
        hx(s.bounds.maxx),
        hx(s.bounds.maxy),
        s.line.len()
    );
    for l in &s.line {
        o += &format!(" [{}]", pts_str(&l.point));
    }
    o
}

#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
fn xshape_str(x: &XShape) -> String {
    let b = x.get_bounds();
    let mut o = format!(
        "b{},{},{},{}",
        hx(b.get_west().native_value()),
        hx(b.get_east().native_value()),
        hx(b.get_south().native_value()),
        hx(b.get_north().native_value())
    );
    o += &format!(" t{}", x.get_type());
    let lines = x.get_lines();
    o += &format!(" n{} l", lines.len());
    let mut total = 0usize;
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o += &l.to_string();
        total += *l as usize;
    }
    let p = x.get_points();
    o += &format!(" p{}:", total);
    if total <= 24 {
        for i in 0..total {
            if i > 0 {
                o.push(';');
            }
            o += &format!("{},{}", hx(p[i].longitude.native_value()), hx(p[i].latitude.native_value()));
        }
    } else {
        let mut h = FNV0;
        for i in 0..total {
            mix(&mut h, p[i].longitude.native_value().to_bits());
            mix(&mut h, p[i].latitude.native_value().to_bits());
        }
        o += &format!("H{}", hh(h));
    }
    o += " lab:";
    match x.get_label() {
        None => o.push('N'),
        Some(l) => o += &format!("L{}", hexs(l)),
    }
    o
}

fn geopt(g: &GeoPoint) -> String {
    format!("{},{}", hx(g.longitude.native_value()), hx(g.latitude.native_value()))
}

#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
fn iter_str(f: &TopographyFile) -> String {
    let mut o = String::new();
    let mut n = 0usize;
    for x in f.iter() {
        let b = x.get_bounds();
        let mut h = FNV0;
        mix(&mut h, b.get_west().native_value().to_bits());
        mix(&mut h, b.get_east().native_value().to_bits());
        mix(&mut h, b.get_south().native_value().to_bits());
        mix(&mut h, b.get_north().native_value().to_bits());
        mix(&mut h, x.get_type() as u64);
        let mut total = 0usize;
        for l in x.get_lines() {
            mix(&mut h, *l as u64);
            total += *l as usize;
        }
        let p = x.get_points();
        for k in 0..total {
            mix(&mut h, p[k].longitude.native_value().to_bits());
            mix(&mut h, p[k].latitude.native_value().to_bits());
        }
        let lab = match x.get_label() {
            None => "N".to_string(),
            Some(l) => format!("L{}", hexs(l)),
        };
        o += &format!(" {}/{}/{}/{}", x.get_type(), x.get_lines().len(), hh(h), lab);
        n += 1;
    }
    format!("N{}{}", n, o)
}

fn read_bounds(t: &mut Tok) -> GeoBounds {
    let w = t.d();
    let e = t.d();
    let s = t.d();
    let n = t.d();
    GeoBounds::from_angles(Angle::native(n), Angle::native(e), Angle::native(s), Angle::native(w))
}

fn cmd_vshp(t: &mut Tok) -> String {
    let z = load_fs(t);
    let a = t.s();
    let b = t.s();
    let c = t.s();
    let nm = unhex(&t.s());
    let fa = zzip_open_rb(Some(&z), a.as_bytes()).expect("shp");
    let fb = zzip_open_rb(Some(&z), b.as_bytes()).expect("shx");
    let fc = zzip_open_rb(Some(&z), c.as_bytes()).expect("dbf");
    match ms_shapefile_open_virtual_file(&nm, fa, fb, fc) {
        None => "fail".to_string(),
        Some(mut o) => {
            let r = format!(
                "ok {} {} {},{},{},{} {} {} {}",
                o.numshapes,
                o.type_,
                hx(o.bounds.minx),
                hx(o.bounds.miny),
                hx(o.bounds.maxx),
                hx(o.bounds.maxy),
                o.source.len(),
                o.isopen as i32,
                o.lastshape
            );
            o.close();
            r
        }
    }
}

fn cmd_shp(t: &mut Tok) -> String {
    let z = load_fs(t);
    let name = t.s();
    let mut f = match ShapeFile::new(Some(&z), name.as_bytes()) {
        Ok(f) => f,
        Err(_) => return "fail".to_string(),
    };
    let b = *f.get_bounds();
    let mut o = format!(
        "ok {} {} {},{},{},{}",
        f.size(),
        f.obj_mut().type_,
        hx(b.minx),
        hx(b.miny),
        hx(b.maxx),
        hx(b.maxy)
    );
    let ni = t.n();
    for _ in 0..ni {
        let i = t.n();
        o += &format!(" | {} ", i);
        match f.read_shape(i as usize) {
            Ok(s) => o += &shape_str(&s),
            Err(_) => o.push('F'),
        }
        let mut r = RectObj { minx: 0.0, miny: 0.0, maxx: 0.0, maxy: 0.0 };
        let ret = f.obj_mut().hshp.read_bounds(i as i32, &mut r);
        o += &format!(" B{}", ret);
        if ret == 0 {
            o += &format!(":{},{},{},{}", hx(r.minx), hx(r.miny), hx(r.maxx), hx(r.maxy));
        }
    }
    f.obj_mut().close();
    f.obj_mut().close();
    o
}

fn cmd_tree(t: &mut Tok) -> String {
    let z = load_fs(t);
    let name = t.s();
    let mut f = match ShapeFile::new(Some(&z), name.as_bytes()) {
        Ok(f) => f,
        Err(_) => return "fail".to_string(),
    };
    let mut o = format!("ok {}", f.size());
    let nr = t.n();
    for _ in 0..nr {
        let r = RectObj { minx: t.d(), miny: t.d(), maxx: t.d(), maxy: t.d() };
        let ret = f.which_shapes(Some(&z), &r);
        o += &format!(" R{}:", ret);
        if ret == MS_SUCCESS {
            let size = f.size() as i32;
            if let Some(st) = f.get_status() {
                let mut first = true;
                let mut i = ms_get_next_bit(st, 0, size);
                while i >= 0 {
                    if !first {
                        o.push(',');
                    }
                    o += &i.to_string();
                    first = false;
                    i = ms_get_next_bit(st, i + 1, size);
                }
            }
        }
    }
    o
}

fn cmd_dbf(t: &mut Tok) -> String {
    let z = load_fs(t);
    let name = t.s();
    let mut h = match ms_dbf_open(Some(&z), name.as_bytes()) {
        Some(h) => h,
        None => return "fail".to_string(),
    };
    let mut o = format!("ok {} {} {} {}", h.n_records, h.n_fields, h.n_record_length, h.n_header_length);
    let nq = t.n();
    for _ in 0..nq {
        let e = t.n();
        let fl = t.n();
        let v = h.read_string_attribute(e as i32, fl as i32);
        o += &format!(
            " {},{}={}",
            e,
            fl,
            match v {
                Some(v) => format!("L{}", hexs(&v)),
                None => "N".to_string(),
            }
        );
    }
    o
}

fn cmd_xsh(t: &mut Tok) -> String {
    let ty = t.n() as i32;
    let bounds = RectObj { minx: t.d(), miny: t.d(), maxx: t.d(), maxy: t.d() };
    let clon = t.d();
    let clat = t.d();
    let center = GeoPoint { longitude: Angle::native(clon), latitude: Angle::native(clat) };
    let lab = t.s();
    let nl = t.n();
    let mut lines: Vec<LineObj> = Vec::new();
    for _ in 0..nl {
        let np = t.n();
        let kind = t.s();
        let mut pts: Vec<PointObj> = Vec::new();
        if kind == "G" {
            let seed = t.n() as u64;
            for k in 0..np as u64 {
                let a = splitmix(seed.wrapping_add(2 * k));
                let b = splitmix(seed.wrapping_add(2 * k + 1));
                pts.push(PointObj {
                    x: ((a % 3600000) as f64 / 10000.0) - 180.0,
                    y: ((b % 1800000) as f64 / 10000.0) - 90.0,
                    z: 0.0,
                    m: 0.0,
                });
            }
        } else {
            for _ in 0..np {
                let x = t.d();
                let y = t.d();
                pts.push(PointObj { x, y, z: 0.0, m: 0.0 });
            }
        }
        lines.push(LineObj { point: pts });
    }
    let shape = ShapeObj { line: lines, bounds, type_: ty, index: -1 };
    let lb: Option<Vec<u8>> = if lab != "N" { Some(unhex(&lab[1..])) } else { None };
    match XShape::new(&shape, &center, lb.as_deref()) {
        Ok(x) => format!("ok {}", xshape_str(&x)),
        Err(e) => format!("exc {}", e),
    }
}

fn cmd_upd(t: &mut Tok) -> String {
    let z = load_fs(t);
    let name = t.s();
    let thr = t.d();
    let lthr = t.d();
    let ithr = t.d();
    let r = t.n() as u8;
    let g = t.n() as u8;
    let b = t.n() as u8;
    let a = t.n() as u8;
    let lf = t.n() as i32;
    let pen = t.n() as u32;
    let mut f = match TopographyFile::new(
        Some(z.clone()),
        name.as_bytes(),
        thr,
        lthr,
        ithr,
        Bgra8Color { red: r, green: g, blue: b, alpha: a },
        lf,
        ResourceId::null(),
        ResourceId::null(),
        ResourceId::null(),
        pen,
    ) {
        Ok(f) => f,
        Err(e) => return format!("exc {}", e),
    };
    let mut o = format!("ok c{} rc{} s{}", geopt(f.get_center()), z.refcount.get(), f.get_serial());
    let nq = t.n();
    for _ in 0..nq {
        let k = t.s();
        if k == "A" {
            match f.load_all() {
                Ok(()) => o += " | A:ok",
                Err(e) => o += &format!(" | A:exc {}", e),
            }
            o += &format!(" s{} {}", f.get_serial(), iter_str(&f));
            continue;
        }
        let w = t.n() as u32;
        let h = t.n() as u32;
        let scale = t.d();
        let bb = read_bounds(t);
        let ms = window_map_scale(w, h, scale);
        o += " | U:";
        match f.update(ms, &bb) {
            Ok(v) => o += if v { "1" } else { "0" },
            Err(e) => o += &format!("exc {}", e),
        }
        o += &format!(
            " m{} s{} v{}{}{} nt{} sk{} {}",
            hx(ms),
            f.get_serial(),
            if f.is_visible(ms) { "1" } else { "0" },
            if f.is_label_visible(ms) { "1" } else { "0" },
            if f.is_label_important(ms) { "1" } else { "0" },
            hx(f.get_next_scale_threshold(ms)),
            f.get_skip_steps(ms),
            iter_str(&f)
        );
    }
    o
}

fn entry_str(e: &Option<TopographyIndexEntry>) -> String {
    let e = match e {
        None => return "none".to_string(),
        Some(e) => e,
    };
    let mut o = format!(
        "n{} sr{} lr{} ir{}",
        hexs(&e.name),
        hx(e.shape_range),
        hx(e.label_range),
        hx(e.important_label_range)
    );
    if e.icon.is_defined() {
        o += &format!(" ic{},{},{}", rid_name(e.icon), rid_name(e.big_icon), rid_name(e.ultra_icon));
    } else {
        o += " ic-";
    }
    o += &format!(
        " sf{} c{},{},{},{} pw{}",
        e.shape_field, e.red, e.green, e.blue, e.alpha, e.pen_width
    );
    o
}

fn cmd_idx(t: &mut Tok) -> String {
    let line = unhex(&t.s());
    format!(
        "A:{} | G:{}",
        entry_str(&parse_topography_index_line(&line, false)),
        entry_str(&parse_topography_index_line(&line, true))
    )
}

fn cmd_store(t: &mut Tok, nodir: bool) -> String {
    let z = load_fs(t);
    let dir = t.s();
    let tpl = unhex(&t.s());
    let safe = t.n() != 0;
    let mut lines: Vec<Vec<u8>> = Vec::new();
    let mut s = 0usize;
    while s < tpl.len() {
        let e = tpl[s..].iter().position(|&c| c == b'\n').map(|p| p + s).unwrap_or(tpl.len());
        lines.push(tpl[s..e].to_vec());
        s = e + 1;
    }
    let mut st = TopographyStore::new();
    if dir == "-" {
        st.load(lines.into_iter(), None, if nodir { None } else { Some(z.clone()) });
    } else {
        let d = unhex(&dir);
        st.load(lines.into_iter(), Some(&d), if nodir { None } else { Some(z.clone()) });
    }
    let mut o = "ok".to_string();
    o += &format!(" files{} log{}", st.files.len(), st.log.len());
    for m in &st.log {
        o += &format!(":{}", hexs(m.as_bytes()));
    }
    o += &format!(" rc{}", z.refcount.get());
    for f in &st.files {
        let ic = f.get_icon();
        o += &format!(
            " [st{} lt{} it{} lf{} pw{} c{},{},{},{} ic{}{} sz{} ctr{}]",
            hx(f.scale_threshold()),
            hx(f.label_threshold()),
            hx(f.important_label_threshold()),
            f.get_label_field(),
            f.get_pen_width(),
            f.get_color().red,
            f.get_color().green,
            f.get_color().blue,
            f.get_color().alpha,
            rid_name(ic),
            if ic.is_defined() {
                format!(",{},{}", rid_name(f.get_big_icon()), rid_name(f.get_ultra_icon()))
            } else {
                String::new()
            },
            f.file_size(),
            geopt(f.get_center())
        );
    }
    let nq = t.n();
    for _ in 0..nq {
        let k = t.s();
        if k == "T" {
            let ms = t.d();
            o += &format!(" | T{}", hx(st.get_next_scale_threshold(ms)));
        } else if k == "A" {
            if safe {
                st.load_all().expect("LoadAll");
                o += " | A";
                for f in &st.files {
                    o += " ";
                    o += &iter_str(f);
                }
            } else {
                o += " | A-";
            }
        } else {
            let w = t.n() as u32;
            let h = t.n() as u32;
            let scale = t.d();
            let bb = read_bounds(t);
            let mx = t.n() as u32;
            let ms = window_map_scale(w, h, scale);
            let n = st.scan_visibility(ms, &bb, mx);
            o += &format!(" | S{} ss{} lg{}", n, st.get_serial(), st.log.len());
            for f in &st.files {
                o += &format!(" {}/{}", f.get_serial(), iter_str(f));
            }
        }
    }
    o
}

fn cmd_str(t: &mut Tok) -> String {
    let b = unhex(&t.s());
    format!("ok {}", hexs(&topography_core::mapstring::ms_strdup(&b)))
}

fn cmd_bit(t: &mut Tok) -> String {
    use topography_core::bits::{ms_alloc_bit_array, ms_flip_bit, ms_get_bit, ms_get_bit_array_size, ms_set_all_bits, ms_set_bit};
    let n = t.n() as i32;
    let mut a = ms_alloc_bit_array(n);
    let mut o = String::from("ok");
    let k = t.n();
    for _ in 0..k {
        let op = t.s();
        match op.as_str() {
            "S" => {
                let i = t.n() as i32;
                let v = t.n() != 0;
                ms_set_bit(&mut a, i, v);
            }
            "A" => {
                let v = t.n() != 0;
                ms_set_all_bits(&mut a, n, v);
            }
            "F" => {
                let i = t.n() as i32;
                ms_flip_bit(&mut a, i);
            }
            "G" => {
                let i = t.n() as i32;
                o += &format!(" g{}", if ms_get_bit(&a, i) { 1 } else { 0 });
            }
            "N" => {
                let i = t.n() as i32;
                o += &format!(" n{}", ms_get_next_bit(&a, i, n));
            }
            _ => {}
        }
    }
    let w = ms_get_bit_array_size(n);
    o += &format!(" sz{}", w);
    for i in 0..w {
        o += &format!(" {:08x}", a.words[i]);
    }
    o
}

fn read_rect_t(t: &mut Tok) -> RectObj {
    let minx = t.d();
    let miny = t.d();
    let maxx = t.d();
    let maxy = t.d();
    RectObj { minx, miny, maxx, maxy }
}
fn rect_str(r: &RectObj) -> String {
    format!("{},{},{},{}", hx(r.minx), hx(r.miny), hx(r.maxx), hx(r.maxy))
}

fn cmd_rect(t: &mut Tok) -> String {
    use topography_core::mapsearch::{ms_point_in_rect, ms_rect_contained, ms_rect_intersect, ms_rect_overlap};
    let a = read_rect_t(t);
    let b = read_rect_t(t);
    let x = t.d();
    let y = t.d();
    let p = PointObj { x, y, z: 0.0, m: 0.0 };
    let mut o = format!("ok ov{} co{} pt{}", ms_rect_overlap(&a, &b), ms_rect_contained(&a, &b), ms_point_in_rect(&p, &a));
    let mut c = a;
    let r = ms_rect_intersect(&mut c, &b);
    o += &format!(" is{}:{}", r, rect_str(&c));
    o
}

fn cmd_prim(t: &mut Tok) -> String {
    use topography_core::mapprimitive::{ms_free_shape, ms_init_shape};
    let mut s = ms_init_shape();
    let mut o = format!("ok init{},{},{},{}", s.type_, s.index, rect_str(&s.bounds), s.numlines());
    let nl = t.n();
    for l in 0..nl {
        let np = t.n();
        let mut ln = LineObj::default();
        for k in 0..np {
            ln.point.push(PointObj { x: k as f64, y: l as f64, z: 0.0, m: 0.0 });
        }
        s.line.push(ln);
    }
    o += &format!(" lines{}", s.numlines());
    for l in &s.line {
        o += &format!(" p{}", l.numpoints());
    }
    s.type_ = t.n() as i32;
    s.index = t.n() as i32;
    ms_free_shape(&mut s);
    o += &format!(
        " free{},{},{},{}{}",
        s.type_,
        s.index,
        rect_str(&s.bounds),
        s.numlines(),
        if s.line.is_empty() { ",null" } else { ",set" }
    );
    o
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let mut t = Tok::new(&line);
        let cmd = t.s();
        let res = match cmd.as_str() {
            "shp" => cmd_shp(&mut t),
            "tree" => cmd_tree(&mut t),
            "dbf" => cmd_dbf(&mut t),
            "xsh" => cmd_xsh(&mut t),
            "upd" => cmd_upd(&mut t),
            "idx" => cmd_idx(&mut t),
            "store" => cmd_store(&mut t, false),
            "store0" => cmd_store(&mut t, true),
            "str" => cmd_str(&mut t),
            "vshp" => cmd_vshp(&mut t),
            "bit" => cmd_bit(&mut t),
            "rect" => cmd_rect(&mut t),
            "prim" => cmd_prim(&mut t),
            _ => "?".to_string(),
        };
        writeln!(out, "{}", res).unwrap();
    }
}
