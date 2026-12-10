// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k23_data.cpp (InfoBoxData: Data.cpp, Format.cpp, Units.cpp). Protokoll siehe C++-Treiber.
use basis_core::units::units as un;
use basis_core::{Unit, UnitSetting};
use infoboxen::data::{InfoBoxData, fmt_f, fmt_i};
use math_core::Angle;
use std::io::{BufRead, Write};

fn hx(s: &[u8]) -> String {
    if s.is_empty() {
        "-".to_string()
    } else {
        s.iter().map(|b| format!("{:02x}", b)).collect()
    }
}
fn bytes(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        let a: Vec<u8> = t[..11].iter().map(|x| x.parse().unwrap()).collect();
        let u = |i: usize| Unit::from_u8(a[i]);
        un::set_config(UnitSetting::new(u(0), u(1), u(2), u(3), u(4), u(5), u(6), u(7), u(8), u(9), u(10)));
        let mut d = InfoBoxData::default();
        d.title.assign(&bytes(t[11]));
        d.value.assign(&bytes(t[12]));
        d.comment.assign(&bytes(t[13]));
        d.title_color = t[14].parse().unwrap();
        d.value_color = t[15].parse().unwrap();
        d.comment_color = t[16].parse().unwrap();
        d.value_unit = Unit::from_u8(t[17].parse().unwrap());
        d.custom = t[18].parse().unwrap();
        let op = t[19];
        let arg = &t[20..];
        let f = |i: usize| f64::from_bits(u64::from_str_radix(arg[i], 16).unwrap());
        let l = |i: usize| arg[i].parse::<i64>().unwrap();
        let ang = |i: usize| Angle::degrees(f(i));
        match op {
            "clear" => d.clear(),
            "invalid" => d.set_invalid(),
            "valueinvalid" => d.set_value_invalid(),
            "commentinvalid" => d.set_comment_invalid(),
            "custom" => d.set_custom(arg[0].parse().unwrap()),
            "title" => d.set_title(&bytes(arg[0])),
            "value" => d.set_value(&bytes(arg[0])),
            "comment" => d.set_comment(&bytes(arg[0])),
            "colors" => d.set_all_colors(l(0) as u32),
            "unit" => d.set_value_unit(Unit::from_u8(l(0) as u8)),
            "fv_f21" => d.fmt_value(&fmt_f(2, 1, f(0))),
            "fv_f20" => d.fmt_value(&fmt_f(2, 0, f(0))),
            "fv_f30" => d.fmt_value(&fmt_f(3, 0, f(0))),
            "fv_f22" => d.fmt_value(&fmt_f(2, 2, f(0))),
            "fv_int" => d.fmt_value(&fmt_i(0, l(0) as i32 as i64)),
            "fv_0202" => {
                let mut s = fmt_i(2, l(0) as i32 as i64);
                s.push(b':');
                s.extend(fmt_i(2, l(1) as i32 as i64));
                d.fmt_value(&s)
            }
            "fv_03" => d.fmt_value(&fmt_i(3, l(0) as i32 as i64)),
            "fv_slash" => {
                let mut s = fmt_i(0, l(0) as u32 as i64);
                s.extend_from_slice(b" / ");
                s.extend(fmt_i(0, l(1) as u32 as i64));
                d.fmt_value(&s)
            }
            "fc_02" => d.fmt_comment(&fmt_i(2, l(0) as i32 as i64)),
            "fc_ft" => {
                let mut s = fmt_i(0, l(0) as i32 as i64);
                s.extend_from_slice(b"ft");
                d.fmt_comment(&s)
            }
            "fc_pts" => {
                let mut s = fmt_f(0, 1, f(0));
                s.extend_from_slice(b" pts");
                d.fmt_comment(&s)
            }
            "ft_altn" => {
                let mut s = b"Altn ".to_vec();
                s.extend(fmt_i(0, l(0) as u32 as i64 + 1));
                d.fmt_title(&s)
            }
            "angle" => d.set_value_angle(ang(0), &bytes(arg[1])),
            "beardiff" => d.set_value_from_bearing_difference(ang(0)),
            "gr" => d.set_value_from_glide_ratio(f(0)),
            "cangle" => d.set_comment_angle(ang(0), &bytes(arg[1])),
            "cbeardiff" => d.set_comment_from_bearing_difference(ang(0)),
            "two" => d.set_value_from_time_two_lines(l(0)),
            "percent" => d.set_value_from_percent(f(0)),
            "cpercent" => d.set_comment_from_percent(f(0)),
            "voltage" => d.set_value_from_voltage(f(0)),
            "dist" => d.set_value_from_distance(f(0)),
            "alt" => d.set_value_from_altitude(f(0)),
            "arr" => d.set_value_from_arrival(f(0)),
            "speed" => d.set_value_from_speed(f(0), l(1) != 0),
            "tspeed" => d.set_value_from_task_speed(f(0), l(1) != 0),
            "cdist" => d.set_comment_from_distance(f(0)),
            "caltalt" => d.set_comment_from_alternate_altitude(f(0)),
            "cspeed" => d.set_comment_from_speed(f(0), l(1) != 0),
            "ctspeed" => d.set_comment_from_task_speed(f(0), l(1) != 0),
            "cvspeed" => d.set_comment_from_vertical_speed(f(0), l(1) != 0),
            _ => panic!("unbekannter Befehl {op}"),
        }
        writeln!(
            out,
            "{} {} {} {} {} {} {} {}",
            hx(d.title.get()),
            hx(d.value.get()),
            hx(d.comment.get()),
            d.value_unit as u8,
            d.title_color,
            d.value_color,
            d.comment_color,
            d.custom
        )
        .unwrap();
    }
}
