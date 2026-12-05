// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Driver matching the C++ test harness exactly

use math_core::{
    Angle, FastIntegerRotation, FastRotation, DoublePoint2D, IntPoint2D,
    isqrt4, ihypot,
    fastsine, fastcosine, invfastcosine, ifastsine, ifastcosine,
};
use std::io::{self, BufRead, Write};

fn double_to_hex(x: f64) -> String {
    let bits = x.to_bits();
    format!("{:016x}", bits)
}

fn hex_to_double(s: &str) -> f64 {
    let bits = u64::from_str_radix(s, 16).unwrap();
    f64::from_bits(bits)
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut parts = line.split_whitespace();
        let cmd = match parts.next() {
            Some(c) => c,
            None => continue,
        };

        print!("{} ", cmd);
        stdout.flush().unwrap();

        match cmd {
            "isqrt4" => {
                let a1 = parts.next().unwrap().parse::<u32>().unwrap();
                print!("{}", isqrt4(a1));
            }
            "ihypot" => {
                let a1 = parts.next().unwrap().parse::<i32>().unwrap();
                let a2 = parts.next().unwrap().parse::<i32>().unwrap();
                print!("{}", ihypot(a1, a2));
            }
            "fastsine" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.fastsine()));
            }
            "fastcosine" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.fastcosine()));
            }
            "invfastcosine" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.invfastcosine()));
            }
            "ifastsine" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", angle.ifastsine());
            }
            "ifastcosine" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", angle.ifastcosine());
            }
            "asbearing" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.as_bearing().native_value()));
            }
            "asdelta" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.as_delta().native_value()));
            }
            "reciprocal" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.reciprocal().native_value()));
            }
            "absdeg" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                print!("{}", double_to_hex(angle.absolute_degrees()));
            }
            "halfangle" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = hex_to_double(parts.next().unwrap());
                let angle1 = Angle::native(a1);
                let angle2 = Angle::native(a2);
                print!("{}", double_to_hex(angle1.half_angle(angle2).native_value()));
            }
            "fraction" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = hex_to_double(parts.next().unwrap());
                let a3 = hex_to_double(parts.next().unwrap());
                let angle1 = Angle::native(a1);
                let angle2 = Angle::native(a2);
                print!("{}", double_to_hex(angle1.fraction(angle2, a3).native_value()));
            }
            "between" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = hex_to_double(parts.next().unwrap());
                let a3 = hex_to_double(parts.next().unwrap());
                let angle1 = Angle::native(a1);
                let angle2 = Angle::native(a2);
                let angle3 = Angle::native(a3);
                print!("{}", if angle1.between(angle2, angle3) { 1 } else { 0 });
            }
            "compareroughly" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = hex_to_double(parts.next().unwrap());
                let a3 = hex_to_double(parts.next().unwrap());
                let angle1 = Angle::native(a1);
                let angle2 = Angle::native(a2);
                let threshold = Angle::native(a3);
                print!("{}", if angle1.compare_roughly(angle2, threshold) { 1 } else { 0 });
            }
            "todms" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                let dms = angle.to_dms();
                print!("{} {} {} {}", dms.degrees, dms.minutes, dms.seconds, if dms.negative { 1 } else { 0 });
            }
            "todmm" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                let dmm = angle.to_dmm();
                print!("{} {} {} {}", dmm.degrees, dmm.minutes, dmm.decimal_minutes, if dmm.positive { 1 } else { 0 });
            }
            "fromxy" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = hex_to_double(parts.next().unwrap());
                let angle = Angle::from_xy(a1, a2);
                print!("{}", double_to_hex(angle.native_value()));
            }
            "rotate" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = hex_to_double(parts.next().unwrap());
                let a3 = hex_to_double(parts.next().unwrap());
                let angle = Angle::native(a1);
                let rot = FastRotation::from_angle(angle);
                let p = rot.rotate(DoublePoint2D::new(a2, a3));
                print!("{} {}", double_to_hex(p.x), double_to_hex(p.y));
            }
            "irotate" => {
                let a1 = hex_to_double(parts.next().unwrap());
                let a2 = parts.next().unwrap().parse::<i32>().unwrap();
                let a3 = parts.next().unwrap().parse::<i32>().unwrap();
                let angle = Angle::native(a1);
                let rot = FastIntegerRotation::from_angle(angle);
                let p = rot.rotate(IntPoint2D::new(a2, a3));
                print!("{} {}", p.x, p.y);
            }
            _ => {
                print!("UNBEKANNT");
            }
        }
        println!();
    }
}