// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Rust-Treiber k18_cloud (Gegenstück zu vergleich/drv_k18_cloud.cpp).

use geo_core::GeoPoint;
use math_core::Angle;
use std::io::{self, BufRead};
use verfolgung::cloud::*;

#[path = "../../bin_common/k7.rs"]
mod k7;
use k7::*;

fn mkaddr(t: &str) -> Addr {
    let p: Vec<&str> = t.split('-').collect();
    match p[0] {
        "a4" => {
            let b = unhex(p[1]);
            Addr::V4([b[0], b[1], b[2], b[3]], p[2].parse::<i32>().unwrap() as u16)
        }
        "a6" => {
            let b = unhex(p[1]);
            let mut a = [0u8; 16];
            a.copy_from_slice(&b);
            Addr::V6(a, p[2].parse::<i32>().unwrap() as u16)
        }
        _ => Addr::None,
    }
}

fn addr_str(a: &Addr) -> String {
    let host = a.host().unwrap_or_else(|| "unkown".to_string());
    format!("{}/{}", hex(host.as_bytes()), a.port())
}

fn ex_text(e: &CloudError) -> String {
    format!("Ex:{}", e.message())
}

fn ag(lon: f64, lat: f64) -> GeoPoint {
    GeoPoint::new(Angle::degrees(lon), Angle::degrees(lat))
}

fn dump(d: &CloudData) -> String {
    let mut o = format!("N{}", d.clients.next_id);
    for c in &d.clients.list {
        o += &format!(
            " C:{},{:x},{},{},{},{},{},{},{}",
            c.id,
            c.key,
            c.stamp,
            c.wants_traffic,
            c.wants_thermals,
            dbits(c.location.longitude.native_value()),
            dbits(c.location.latitude.native_value()),
            c.altitude,
            addr_str(&c.address)
        );
    }
    for t in &d.thermals.list {
        o += &format!(
            " T:{:x},{},{},{},{},{},{},{},{}",
            t.client_key,
            t.time,
            dbits(t.bottom_location.location.longitude.native_value()),
            dbits(t.bottom_location.location.latitude.native_value()),
            dbits(t.bottom_location.altitude),
            dbits(t.top_location.location.longitude.native_value()),
            dbits(t.top_location.location.latitude.native_value()),
            dbits(t.top_location.altitude),
            dbits(t.lift)
        );
    }
    o
}

fn xu(s: &str) -> u64 {
    u64::from_str_radix(s, 16).unwrap()
}

fn run(line: &str) -> String {
    let mut steady: i64 = 0;
    let mut system: i64 = 0;
    let mut cur = CloudData::new();
    let mut out: Vec<String> = Vec::new();
    for op in line.split_whitespace() {
        let a: Vec<&str> = op.split(':').collect();
        match a[0] {
            "clk" => {
                steady = a[1].parse().unwrap();
                system = a[2].parse().unwrap();
            }
            "cl" => {
                let g = ag(hd(a[3]), hd(a[4]));
                let id = cur.clients.make(mkaddr(a[1]), xu(a[2]), g, a[5].parse().unwrap(), steady).id;
                out.push(format!("id{}", id));
            }
            "th" => {
                let b = AGeoPoint { location: ag(hd(a[2]), hd(a[3])), altitude: hd(a[4]) };
                let t = AGeoPoint { location: ag(hd(a[5]), hd(a[6])), altitude: hd(a[7]) };
                cur.thermals.make(xu(a[1]), b, t, hd(a[8]), steady);
            }
            "fnd" => match cur.clients.find(xu(a[1])) {
                Some(c) => out.push(format!("f{}", c.id)),
                None => out.push("f-".to_string()),
            },
            "exc" => cur.clients.expire(a[1].parse().unwrap()),
            "ext" => cur.thermals.expire(a[1].parse().unwrap()),
            "clr" => {
                cur.clients.clear();
                cur.thermals.clear();
            }
            "sav" | "savc" | "savt" => {
                let mut s = Serialiser::new(steady, system);
                match a[0] {
                    "sav" => cur.save(&mut s),
                    "savc" => cur.clients.save(&mut s),
                    _ => cur.thermals.save(&mut s),
                }
                out.push(hex(&s.buf));
            }
            "ld" => {
                let b = unhex(a[1]);
                cur = CloudData::new();
                let mut d = Deserialiser::new(&b, steady, system);
                match cur.load(&mut d) {
                    Ok(()) => out.push("ok".to_string()),
                    Err(e) => out.push(ex_text(&e)),
                }
            }
            "rt" => {
                let mut s = Serialiser::new(steady, system);
                cur.save(&mut s);
                steady = a[1].parse().unwrap();
                system = a[2].parse().unwrap();
                cur = CloudData::new();
                let mut d = Deserialiser::new(&s.buf, steady, system);
                match cur.load(&mut d) {
                    Ok(()) => out.push("ok".to_string()),
                    Err(e) => out.push(ex_text(&e)),
                }
            }
            "dmp" => out.push(dump(&cur)),
            "kml" => out.push(format!(
                "{},{},{}",
                hex(clients_to_kml(&cur.clients, steady).as_bytes()),
                hex(thermals_to_kml(&cur.thermals, steady).as_bytes()),
                hex(data_to_kml(&cur, steady).as_bytes())
            )),
            "fmtf" => out.push(hex(fmt_f(hd(a[1])).as_bytes())),
            "res" => {
                let node = unhex(a[1]);
                let node_c: &[u8] = match node.iter().position(|&b| b == 0) {
                    Some(i) => &node[..i],
                    None => &node,
                };
                match resolve(node_c, a[2].parse().unwrap()) {
                    Ok(ad) => out.push(addr_str(&ad)),
                    Err(e) => out.push(ex_text(&e)),
                }
            }
            "w" => {
                let mut s = Serialiser::new(steady, system);
                match a[1] {
                    "8" => s.write8(xu(a[2]) as u8),
                    "16" => s.write16(xu(a[2]) as u16),
                    "32" => s.write32(xu(a[2]) as u32),
                    "64" => s.write64(xu(a[2])),
                    "f" => s.write_float(f32::from_bits(xu(a[2]) as u32)),
                    "d" => s.write_double(hd(a[2])),
                    "s" => s.write_string(&unhex(a[2])),
                    "sn" => s.write_string(&vec![xu(a[3]) as u8; a[2].parse().unwrap()]),
                    "sys" => s.write_system(a[2].parse().unwrap()),
                    _ => s.write_steady(a[2].parse().unwrap()),
                }
                let h = hex(&s.buf);
                if h.len() > 400 {
                    out.push(format!("len{},{},{}", s.buf.len(), hex(&s.buf[..4]), hex(&s.buf[s.buf.len() - 4..])));
                } else {
                    out.push(h);
                }
            }
            "r" => {
                let b = unhex(a[1]);
                let mut d = Deserialiser::new(&b, steady, system);
                let r: Result<String, CloudError> = (|| {
                    Ok(match a[2] {
                        "8" => d.read8()?.to_string(),
                        "16" => d.read16()?.to_string(),
                        "32" => d.read32()?.to_string(),
                        "64" => d.read64()?.to_string(),
                        "f" => format!("{:08x}", d.read_float()?.to_bits()),
                        "d" => dbits(d.read_double()?),
                        "s" => {
                            let s = d.read_string()?;
                            if s.len() > 100 { format!("len{}", s.len()) } else { hex(&s) }
                        }
                        "sys" => d.read_system()?.to_string(),
                        _ => d.read_steady()?.to_string(),
                    })
                })();
                match r {
                    Ok(t) => out.push(t),
                    Err(e) => out.push(ex_text(&e)),
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { "-".to_string() } else { out.join(" ") }
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        println!("{}", run(&line.unwrap()));
    }
}
