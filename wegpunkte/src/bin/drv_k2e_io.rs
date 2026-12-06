// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber zu vergleich/drv_k2e_io.cpp: gleiches Zeilenprotokoll (Rust-Gegenstück).
#[allow(unused_imports)] // gemeinsame Einbindung, jeder Treiber braucht nur einen Teil
#[path = "../../k2e_common/mod.rs"]
mod common;
use common::*;

fn op_zip(it: &mut std::str::SplitWhitespace) -> String {
    let zh = it.next().unwrap();
    let var: i32 = it.next().unwrap().parse().unwrap();
    let name = unhex(it.next().unwrap());
    let ck = it.next().unwrap();
    let zip = spec(zh);
    let d = dir();
    let open_path = match var {
        0 => {
            wfile(&format!("{}/a.zip", d), &zip);
            format!("{}/a.zip", d)
        }
        1 => {
            wfile(&format!("{}/a.zip", d), &zip);
            format!("{}/a", d)
        }
        2 => {
            wfile(&format!("{}/a.ZIP", d), &zip);
            format!("{}/a", d)
        }
        3 => format!("{}/a.zip", d),
        4 => {
            let _ = std::fs::create_dir(format!("{}/a.zip", d));
            format!("{}/a.zip", d)
        }
        _ => {
            wfile(&format!("{}/a.zip", d), &zip);
            setmode(&format!("{}/a.zip", d), 0);
            format!("{}/a.zip", d)
        }
    };
    let mut o = String::new();
    match ZipArchive::open(open_path.as_bytes()) {
        Err(e) => o.push_str(&format!("A:{}", exc(&e))),
        Ok(za) => {
            o.push_str("A:OK");
            for n in za.names().into_iter().take(300).take_while(|n| !n.is_empty()) {
                o.push_str(&format!(" N:{}", tohex(&n)));
            }
            o.push_str(&format!(" E:{}", za.exists(&name) as u8));
            match ZipReader::new(&za, &name) {
                Err(e) => o.push_str(&format!(" R:{}", exc(&e))),
                Ok(mut zr) => {
                    o.push_str(&format!(" R:OK sz={} pos={}", zr.get_size(), zr.get_position()));
                    read_loop(&mut |b| zr.read(b), &chunks(ck), &mut o);
                    o.push_str(&format!(" pos={}", zr.get_position()));
                }
            }
        }
    }
    o
}

fn op_fr(it: &mut std::str::SplitWhitespace) -> String {
    let mode: i32 = it.next().unwrap().parse().unwrap();
    let dh = it.next().unwrap();
    let ck = it.next().unwrap();
    let p = format!("{}/a.bin", dir());
    match mode {
        0 => wfile(&p, &spec(dh)),
        2 => {
            let _ = std::fs::create_dir(&p);
        }
        3 => {
            wfile(&p, &spec(dh));
            setmode(&p, 0);
        }
        _ => {}
    }
    let mut o = String::new();
    match FileReader::open(p.as_bytes()) {
        Err(e) => o.push_str(&format!("F:{}", exc(&e))),
        Ok(mut fr) => {
            o.push_str(&format!("F:OK sz={} pos={}", fr.get_size(), fr.get_position()));
            read_loop(&mut |b| bs_read(&mut fr, b), &chunks(ck), &mut o);
            o.push_str(&format!(" pos={}", fr.get_position()));
        }
    }
    o
}

fn total_of(t: &str, size: u64) -> u64 {
    match t {
        "s" => size,
        "h" => size / 2,
        "d" => size * 2,
        "a" => size + 1,
        "b" => size.saturating_sub(1),
        _ => t[1..].parse().unwrap(),
    }
}

fn op_pr(it: &mut std::str::SplitWhitespace) -> String {
    let tot = it.next().unwrap();
    let data = spec(it.next().unwrap());
    let ck = it.next().unwrap();
    let p = format!("{}/a.bin", dir());
    wfile(&p, &data);
    let mut pr = RecProgress::default();
    let mut o = String::new();
    match FileReader::open(p.as_bytes()) {
        Err(e) => o.push_str(&format!(" X:{}", exc(&e))),
        Ok(mut fr) => {
            let t = total_of(tot, data.len() as u64);
            let mut rd = ProgressReader::new(&mut fr, t, &mut pr);
            read_loop(&mut |b| bs_read(&mut rd, b), &chunks(ck), &mut o);
        }
    }
    format!("P:{} |{}", pr.seq, o)
}

fn op_prz(it: &mut std::str::SplitWhitespace) -> String {
    let tot = it.next().unwrap();
    let zip = spec(it.next().unwrap());
    let name = unhex(it.next().unwrap());
    let ck = it.next().unwrap();
    wfile(&format!("{}/a.zip", dir()), &zip);
    let mut pr = RecProgress::default();
    let mut o = String::new();
    match ZipArchive::open(format!("{}/a.zip", dir()).as_bytes()) {
        Err(e) => o.push_str(&format!(" X:{}", exc(&e))),
        Ok(za) => match ZipReader::new(&za, &name) {
            Err(e) => o.push_str(&format!(" X:{}", exc(&e))),
            Ok(mut zr) => {
                let t = total_of(tot, zr.get_size());
                let mut rd = ProgressReader::new(&mut zr, t, &mut pr);
                read_loop(&mut |b| bs_read(&mut rd, b), &chunks(ck), &mut o);
            }
        },
    }
    format!("P:{} |{}", pr.seq, o)
}

fn op_rwf(it: &mut std::str::SplitWhitespace) -> String {
    let kind = it.next().unwrap();
    let ty: u32 = it.next().unwrap().parse().unwrap();
    let origin: u32 = it.next().unwrap().parse().unwrap();
    let mode: u32 = it.next().unwrap().parse().unwrap();
    let ext = unhex(it.next().unwrap());
    let data = spec(it.next().unwrap());
    let nh = if kind == "z" { Some(unhex(it.next().unwrap())) } else { None };
    let mut wps = Waypoints::new();
    let terrain = SynthTerrain { mode: if mode > 0 { (mode - 1) as i32 } else { 0 } };
    let factory = WaypointFactory::new(origin_from(origin), if mode > 0 { Some(&terrain) } else { None });
    let ft = match ty {
        0 => WaypointFileType::Unknown,
        1 => WaypointFileType::WinPilot,
        2 => WaypointFileType::SeeYou,
        3 => WaypointFileType::Zander,
        4 => WaypointFileType::OziExplorer,
        5 => WaypointFileType::Fs,
        _ => WaypointFileType::CompeGps,
    };
    let mut pr = RecProgress::default();
    let d = dir();
    let res: Result<(), IoError> = if let Some(n) = nh {
        wfile(&format!("{}/a.zip", d), &data);
        match ZipArchive::open(format!("{}/a.zip", d).as_bytes()) {
            Err(e) => Err(e),
            Ok(za) => read_waypoint_file_zip(&za, &n, ft, &mut wps, factory, &mut pr).map_err(|e| e.to_io_error()),
        }
    } else {
        let mut p = format!("{}/wp", d).into_bytes();
        p.extend_from_slice(&ext);
        if kind == "d" {
            let _ = std::fs::create_dir(String::from_utf8_lossy(&p).as_ref()); // Verzeichnis statt Datei: open geht, read schlaegt fehl
        } else {
            wfile(&String::from_utf8_lossy(&p), &data);
            if kind == "c" {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(String::from_utf8_lossy(&p).as_ref(), std::fs::Permissions::from_mode(0o0)); // nicht lesbar: open schlaegt fehl
            }
        }
        if kind == "p" {
            read_waypoint_file_path_type(&p, ft, &mut wps, factory, &mut pr).map_err(|e| e.to_io_error())
        } else {
            read_waypoint_file_path(&p, &mut wps, factory, &mut pr).map_err(|e| e.to_io_error())
        }
    };
    let r = match res {
        Ok(()) => "OK".to_string(),
        Err(e) => exc(&e),
    };
    format!("{} P:{} |{}", r, pr.seq, dump_all(&wps))
}

#[repr(C)]
struct RLimit {
    cur: u64,
    max: u64,
}
unsafe extern "C" {
    fn getrlimit(res: i32, lim: *mut RLimit) -> i32;
    fn setrlimit(res: i32, lim: *const RLimit) -> i32;
    fn signal(sig: i32, handler: usize) -> usize;
}

/// RLIMIT_FSIZE (1) setzen und den alten weichen Wert liefern; SIGXFSZ (25) wird ignoriert, damit der Schreibaufruf EFBIG meldet
fn fsize_limit(new: Option<u64>) -> u64 {
    let mut old = RLimit { cur: 0, max: 0 };
    // SAFETY: einfache libc-Aufrufe mit gültigen Zeigern auf lokale Strukturen
    unsafe {
        getrlimit(1, &mut old);
        signal(25, 1);
        if let Some(n) = new {
            setrlimit(1, &RLimit { cur: n, max: old.max });
        }
    }
    old.cur
}

fn op_fo(it: &mut std::str::SplitWhitespace) -> String {
    let s: i32 = it.next().unwrap().parse().unwrap();
    let mode: i32 = it.next().unwrap().parse().unwrap();
    let ops = it.next().unwrap_or("");
    let d = dir();
    let mut target = format!("{}/t.bin", d);
    match s {
        1 => wfile(&target, b"OLD"),
        2 => {
            let _ = std::fs::create_dir(&target);
        }
        3 => {
            let _ = std::fs::create_dir(format!("{}.tmp", target));
        }
        4 => target = format!("{}/nodir/t.bin", d),
        6 => {
            wfile(&target, b"OLD");
            wfile(&format!("{}.tmp", target), b"STALE");
        }
        7 => {
            wfile(&target, b"OLD");
            setmode(&target, 0o444);
        }
        8 => {
            let _ = std::fs::create_dir(format!("{}.tmp", target));
            wfile(&target, b"OLD");
        }
        9 => wfile(&format!("{}.tmp", target), b"STALE"),
        _ => {}
    }
    if s == 5 {
        setmode(&d, 0o555);
    }
    let old_fsize = if s == 10 { Some(fsize_limit(Some(10))) } else { None };
    let mut o = String::new();
    {
        let m = if mode == 0 { Mode::Create } else { Mode::AppendOrCreate };
        match FileOutputStream::new(target.as_bytes(), m) {
            Err(e) => o.push_str(&format!("C:{}", exc(&e))),
            Ok(mut fos) => {
                o.push_str("C:OK");
                let v: Vec<&str> = ops.split(',').filter(|x| !x.is_empty()).collect();
                run_ops(&mut fos, &v, &mut o);
            }
        }
    }
    if s == 5 {
        setmode(&d, 0o755);
    }
    if let Some(old) = old_fsize {
        fsize_limit(Some(old));
    }
    format!("{} |{}", o, listing())
}

fn run_ops(fos: &mut FileOutputStream, ops: &[&str], o: &mut String) {
    let mut bos = BufferedOutputStream::new(fos);
    for it in ops {
        match it.as_bytes()[0] {
            b'w' => match bos.write(&spec(&it[2..])) {
                Ok(()) => o.push_str(" w"),
                Err(e) => o.push_str(&format!(" w:{}", exc(&e))),
            },
            b'W' => match bos.inner().write(&spec(&it[2..])) {
                Ok(()) => o.push_str(" W"),
                Err(e) => o.push_str(&format!(" W:{}", exc(&e))),
            },
            b'f' => match bos.flush() {
                Ok(()) => o.push_str(" f"),
                Err(e) => o.push_str(&format!(" f:{}", exc(&e))),
            },
            b'c' => match bos.inner().commit() {
                Ok(()) => o.push_str(" c"),
                Err(e) => o.push_str(&format!(" c:{}", exc(&e))),
            },
            _ => {}
        }
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let op = it.next().unwrap_or("");
        mkcase();
        let r = match op {
            "zip" => op_zip(&mut it),
            "fr" => op_fr(&mut it),
            "pr" => op_pr(&mut it),
            "prz" => op_prz(&mut it),
            "rwf" => op_rwf(&mut it),
            "fo" => op_fo(&mut it),
            _ => "?".to_string(),
        };
        writeln!(out, "{}", r).unwrap();
        rmcase();
    }
}
