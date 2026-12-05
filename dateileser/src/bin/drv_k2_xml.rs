// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k2_xml.cpp (gleiches Zeilenprotokoll).
use basis_core::RoughTime;
use dateileser::treiber::*;
use dateileser::xml::data_node::*;
use dateileser::xml::parser::{parse_file_bytes, parse_string};
use dateileser::xml::XmlNode;
use math_core::Angle;
use std::io::{self, BufRead, Write};

fn dump(n: &XmlNode, out: &mut String) {
    out.push('(');
    out.push_str(&hx(n.raw_name()));
    out.push_str(&format!(" {} ", n.is_declaration() as i32));
    out.push_str(&hx(n.text()));
    out.push_str(" [");
    for a in n.attributes() {
        out.push_str(&hx(&a.name));
        out.push('=');
        out.push_str(&hx(&a.value));
        out.push(',');
    }
    out.push(']');
    for c in n.children() {
        dump(c, out);
    }
    out.push(')');
}

fn ser(n: &XmlNode, format: bool) -> Vec<u8> {
    let mut v = Vec::new();
    n.serialise(&mut v, format);
    v
}

fn result(r: Result<XmlNode, String>, rt: bool, out: &mut String) {
    match r {
        Ok(n) => {
            out.push_str("OK ");
            dump(&n, out);
            let s0 = ser(&n, false);
            let s1 = ser(&n, true);
            out.push_str(" S0=");
            out.push_str(&hx(&s0));
            out.push_str(" S1=");
            out.push_str(&hx(&s1));
            if rt {
                for (label, s, f) in [(" R0=", &s0, false), (" R1=", &s1, true)] {
                    out.push_str(label);
                    match parse_string(s) {
                        Ok(r) => {
                            dump(&r, out);
                            out.push(' ');
                            out.push_str(&hx(&ser(&r, f)));
                        }
                        Err(e) => {
                            out.push_str("ERR ");
                            out.push_str(&hx(e.as_bytes()));
                        }
                    }
                }
            }
        }
        Err(e) => {
            out.push_str("ERR ");
            out.push_str(&hx(e.as_bytes()));
        }
    }
}

fn node_at<'a>(root: &'a mut XmlNode, path: &[usize]) -> &'a mut XmlNode {
    let mut n = root;
    for &i in path {
        n = &mut n.children_mut()[i];
    }
    n
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut o = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().split(b'\n') {
        let line = line.unwrap();
        let line = String::from_utf8_lossy(&line).to_string();
        if line.is_empty() {
            writeln!(o).unwrap();
            continue;
        }
        let t: Vec<&str> = line.split(' ').collect();
        let c = t[0];
        let mut out = String::new();
        match c {
            "parse" => {
                let s = txt(t[1]);
                result(parse_string(&s), true, &mut out);
            }
            "file" => {
                let s = txt(t[1]);
                result(parse_file_bytes(&s), false, &mut out);
            }
            "dnw" => {
                let mut root = XmlNode::create_root(&txt(t[1]));
                let mut path: Vec<usize> = Vec::new();
                let mut i = 2;
                while i < t.len() {
                    let op = t[i];
                    match op {
                        "c" => {
                            let n = node_at(&mut root, &path);
                            let mut w = WritableDataNodeXml::new(n);
                            w.append_child(&txt(t[i + 1]));
                            let len = node_at(&mut root, &path).children().len();
                            path.push(len - 1);
                            i += 2;
                        }
                        "u" => {
                            if !path.is_empty() {
                                path.pop();
                            }
                            i += 1;
                        }
                        "a" | "d" | "g" | "i" | "n" | "b" | "t" | "f" => {
                            let name = txt(t[i + 1]);
                            let mut w = WritableDataNodeXml::new(node_at(&mut root, &path));
                            match op {
                                "a" => w.set_attribute(&name, &txt(t[i + 2])),
                                "d" => w.set_attribute_f64(&name, h(t[i + 2])),
                                "g" => w.set_attribute_angle(&name, Angle::degrees(h(t[i + 2]))),
                                "i" => w.set_attribute_i32(&name, atoll(t[i + 2]) as i32),
                                "n" => w.set_attribute_u32(&name, atoll(t[i + 2]) as u32),
                                "b" => w.set_attribute_bool(&name, t[i + 2] != "0"),
                                "t" => w.set_attribute_duration_unsigned(&name, atoll(t[i + 2]) as u32),
                                _ => w.set_attribute_float_duration(&name, h(t[i + 2])),
                            }
                            i += 3;
                        }
                        "r" => {
                            let name = txt(t[i + 1]);
                            let hh = atoll(t[i + 2]) as i32;
                            let mm = atoll(t[i + 3]) as i32;
                            let mut w = WritableDataNodeXml::new(node_at(&mut root, &path));
                            let v = if hh < 0 { RoughTime::invalid() } else { RoughTime::new(hh as u32, mm as u32) };
                            w.set_attribute_rough_time(&name, v);
                            i += 4;
                        }
                        _ => break,
                    }
                }
                out.push_str("OK ");
                dump(&root, &mut out);
                out.push_str(" S0=");
                out.push_str(&hx(&ser(&root, false)));
                out.push_str(" S1=");
                out.push_str(&hx(&ser(&root, true)));
            }
            "dnr" => {
                let s = txt(t[1]);
                match parse_string(&s) {
                    Err(e) => {
                        out.push_str("ERR ");
                        out.push_str(&hx(e.as_bytes()));
                    }
                    Ok(root) => {
                        let r = ConstDataNodeXml::new(&root);
                        out.push_str("OK ");
                        out.push_str(&hx(r.get_name()));
                        for a in &t[2..] {
                            let a = txt(a);
                            out.push_str(" |");
                            match r.get_attribute(&a) {
                                Some(v) => out.push_str(&hx(v)),
                                None => out.push_str("null"),
                            }
                            let mut dv = 7.5;
                            let bd = r.get_attribute_f64(&a, &mut dv);
                            out.push_str(&format!(" {}:{}", bd as i32, d(dv)));
                            let mut av = Angle::degrees(1.25);
                            let ba = r.get_attribute_angle(&a, &mut av);
                            out.push_str(&format!(" {}:{}", ba as i32, d(av.native_value())));
                            let mut fd = 2.5;
                            let bf = r.get_attribute_float_duration(&a, &mut fd);
                            out.push_str(&format!(" {}:{}", bf as i32, d(fd)));
                            let mut du = 9u32;
                            let bu = r.get_attribute_duration_unsigned(&a, &mut du);
                            out.push_str(&format!(" {}:{}", bu as i32, du));
                            let mut iv = -7i32;
                            let bi = r.get_attribute_i32(&a, &mut iv);
                            out.push_str(&format!(" {}:{}", bi as i32, iv));
                            let mut uv = 77u32;
                            let bun = r.get_attribute_u32(&a, &mut uv);
                            out.push_str(&format!(" {}:{}", bun as i32, uv));
                            let mut bv = true;
                            let bb = r.get_attribute_bool(&a, &mut bv);
                            out.push_str(&format!(" {}:{}", bb as i32, bv as i32));
                            let rt = r.get_attribute_rough_time(&a);
                            out.push_str(&format!(" rt{}:{}", rt.is_valid() as i32, if rt.is_valid() { rt.get_minute_of_day() } else { 0 }));
                            let sp = r.get_attribute_rough_time_span(&a, b"b");
                            out.push_str(&format!(" sp{}{}", sp.start.is_valid() as i32, sp.end.is_valid() as i32));
                            out.push_str(" ch");
                            if let Some(ch) = r.get_child_named(&a) {
                                out.push_str(&hx(ch.get_name()));
                            }
                            out.push_str(&format!(" n{}", r.list_children_named(&a).len()));
                        }
                        out.push_str(" L");
                        for x in r.list_children() {
                            out.push_str(&hx(x.get_name()));
                            out.push(',');
                        }
                    }
                }
            }
            _ => out.push_str("UNBEKANNT"),
        }
        writeln!(o, "{}", out).unwrap();
    }
}
