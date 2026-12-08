// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k21_input.cpp (gleiches Zeilenprotokoll).
use dateileser::treiber::{hx, txt};
use eingabe::input_config::{InputConfig, MAX_MENU_ITEMS, MAX_MODE};
use eingabe::input_defaults::load_defaults;
use eingabe::input_keys::{MAX_KEY, parse_key_code};
use eingabe::input_lookup::{find_event, find_gce, find_ne};
use eingabe::input_parser::parse_input_file;
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};

fn dump(c: &InputConfig, o: &mut String) {
    let _ = write!(o, "M{}", c.modes.len());
    for m in &c.modes {
        let _ = write!(o, " {}", hx(m));
    }
    let _ = write!(o, " E{}", c.events.len());
    for (i, e) in c.events.iter().enumerate() {
        let idx: i32 = if i == 0 { -1 } else { e.event as i32 };
        let _ = write!(o, " {}:{}:{}", idx, hx(&e.misc), e.next);
    }
    o.push_str(" K");
    for m in 0..MAX_MODE {
        for k in 0..MAX_KEY {
            if c.key2event[m][k] != 0 {
                let _ = write!(o, " {}.{}={}", m, k, c.key2event[m][k]);
            }
        }
    }
    o.push_str(" G");
    for (k, v) in c.gesture2event.pairs() {
        let _ = write!(o, " {}={}", hx(k), v);
    }
    o.push_str(" C");
    for (i, v) in c.gc2event.iter().enumerate() {
        if *v != 0 {
            let _ = write!(o, " {}={}", i, v);
        }
    }
    o.push_str(" N");
    for (i, v) in c.n2event.iter().enumerate() {
        if *v != 0 {
            let _ = write!(o, " {}={}", i, v);
        }
    }
    o.push_str(" L");
    for m in 0..MAX_MODE {
        for l in 0..MAX_MENU_ITEMS {
            let it = &c.menus[m].items[l];
            if it.label.is_some() || it.event != 0 {
                let _ = write!(o, " {}.{}=", m, l);
                match &it.label {
                    Some(x) => o.push_str(&hx(x)),
                    None => o.push('N'),
                }
                let _ = write!(o, ":{}", it.event);
            }
        }
    }
}

fn num(t: &[&str], i: usize) -> u32 {
    profile_core::number_parser::parse_unsigned(t[i].as_bytes(), 10).0
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    let mut c = InputConfig::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split(' ').collect();
        let mut o = String::new();
        match t[0] {
            "reset" => {
                c.set_defaults();
                o.push('R');
            }
            "defs" => {
                load_defaults(&mut c);
                o.push('D');
            }
            "parse" => {
                let d = txt(t[1]);
                let mut logs = Vec::new();
                let ok = parse_input_file(&mut c, &d, &mut logs).is_ok();
                let mut l = Vec::new();
                for x in &logs {
                    l.extend_from_slice(x);
                    l.push(b'\n');
                }
                let _ = write!(o, "{} {} ", if ok { "P ok" } else { "P exc" }, hx(&l));
                dump(&c, &mut o);
            }
            "key" => {
                let _ = write!(o, "K {}", c.get_key_event(num(&t, 1) as usize, num(&t, 2)));
            }
            "kn" => {
                let _ = write!(o, "N {}", parse_key_code(&txt(t[1])));
            }
            "fe" => {
                let _ = write!(o, "FE {}", find_event(&txt(t[1])).map(|x| x as i32).unwrap_or(-1));
            }
            "fg" => {
                let _ = write!(o, "FG {}", find_gce(&txt(t[1])));
            }
            "fn" => {
                let _ = write!(o, "FN {}", find_ne(&txt(t[1])));
            }
            "lm" => {
                let _ = write!(o, "LM {}", c.lookup_mode(&txt(t[1])));
            }
            "mm" => {
                let _ = write!(o, "MM {}", c.make_mode(&txt(t[1])));
            }
            "am" => {
                let _ = write!(o, "AM {}", c.append_mode(&txt(t[1])));
            }
            "ae" => {
                let _ = write!(o, "AE {}", c.append_event(num(&t, 1) as u16, &txt(t[2]), num(&t, 3)));
            }
            "ak" => {
                c.set_key_event(num(&t, 1) as usize, num(&t, 2), num(&t, 3));
                o.push_str("AK");
            }
            "ad" => {
                c.append_menu(num(&t, 1) as usize, &txt(t[3]), num(&t, 2), num(&t, 4));
                o.push_str("AD");
            }
            "mi" => {
                let it = c.get_menu_item(num(&t, 1) as usize, num(&t, 2) as usize);
                let l = match &it.label {
                    Some(x) => hx(x),
                    None => "N".to_string(),
                };
                let _ = write!(o, "MI {} {} {} {}", l, it.event, it.is_defined() as i32, it.is_dynamic() as i32);
            }
            "fbe" => {
                let _ = write!(o, "FB {}", c.menus[num(&t, 1) as usize].find_by_event(num(&t, 2)));
            }
            "dump" => dump(&c, &mut o),
            _ => o.push_str("BAD"),
        }
        let _ = writeln!(out, "{}", o);
    }
}
