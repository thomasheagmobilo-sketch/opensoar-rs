// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber k8_atmo (Rust-Seite); Format siehe vergleich/drv_k8_atmo.cpp.
use basis_core::atmosphere::{
    AtmosphericPressure, CuSonde, Measurement, Temperature, air_density, air_density_ratio, calculate_dew_point,
    celsius_to_kelvin, kelvin_to_celsius,
};
use std::fmt::Write as _;
use std::io::{BufRead, Write};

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
fn b(o: &mut String, v: bool) {
    u(o, v as u64);
}
fn fnv(mut hh: u64, v: f64) -> u64 {
    let bits = v.to_bits();
    for i in 0..8 {
        hh ^= (bits >> (8 * i)) & 0xff;
        hh = hh.wrapping_mul(1099511628211);
    }
    hh
}

fn state(o: &mut String, s: &CuSonde) {
    u(o, s.last_level as u64); o.push(' ');
    d(o, s.ground_height); o.push(' ');
    d(o, s.thermal_height); o.push(' ');
    d(o, s.cloud_base); o.push(' ');
    d(o, s.max_ground_temperature.to_kelvin()); o.push(' ');
    let mut hh: u64 = 1469598103934665603;
    let mut n = 0u64;
    for l in &s.cslevels {
        hh = fnv(hh, l.has_data as u8 as f64);
        hh = fnv(hh, l.has_dewpoint as u8 as f64);
        hh = fnv(hh, l.air_temperature.to_kelvin());
        hh = fnv(hh, l.dewpoint.to_kelvin());
        hh = fnv(hh, l.dry_temperature.to_kelvin());
        hh = fnv(hh, l.thermal_index.to_kelvin());
        hh = fnv(hh, l.thermal_height);
        hh = fnv(hh, l.cloud_base);
        if l.has_data {
            n += 1;
        }
    }
    u(o, n); o.push(' ');
    u(o, hh);
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut o = String::new();
        let mut cs: Option<CuSonde> = None;
        for opfull in line.split_whitespace() {
            let mut parts = opfull.split(':');
            let op = parts.next().unwrap_or("");
            let a: Vec<&str> = parts.collect();
            let arg = |i: usize| -> &str { a.get(i).copied().unwrap_or("") };
            match op {
                "pr" => {
                    let qnh = AtmosphericPressure::hecto_pascal(h(arg(0)));
                    let ps = AtmosphericPressure::hecto_pascal(h(arg(1)));
                    let alt = h(arg(2));
                    d(&mut o, qnh.get_pascal()); o.push(' ');
                    d(&mut o, qnh.get_hecto_pascal()); o.push(' ');
                    d(&mut o, AtmosphericPressure::pascal(h(arg(1))).get_hecto_pascal()); o.push(' ');
                    d(&mut o, qnh.qnh_altitude_to_static_pressure(alt).get_hecto_pascal()); o.push(' ');
                    d(&mut o, qnh.static_pressure_to_qnh_altitude(ps)); o.push(' ');
                    d(&mut o, qnh.pressure_altitude_to_qnh_altitude(alt)); o.push(' ');
                    d(&mut o, qnh.qnh_altitude_to_pressure_altitude(alt)); o.push(' ');
                    d(&mut o, AtmosphericPressure::static_pressure_to_pressure_altitude(ps)); o.push(' ');
                    d(&mut o, AtmosphericPressure::pressure_altitude_to_static_pressure(alt).get_hecto_pascal()); o.push(' ');
                    d(&mut o, AtmosphericPressure::find_qnh_from_pressure(ps, alt).get_hecto_pascal()); o.push(' ');
                    d(&mut o, (qnh + ps).get_hecto_pascal()); o.push(' ');
                    d(&mut o, (qnh - ps).get_hecto_pascal()); o.push(' ');
                    b(&mut o, qnh.is_plausible()); b(&mut o, qnh.is_positive());
                    b(&mut o, qnh < ps); b(&mut o, qnh == ps); b(&mut o, qnh > ps); b(&mut o, qnh <= ps); b(&mut o, qnh >= ps);
                    o.push(' ');
                    b(&mut o, AtmosphericPressure::zero().is_plausible()); b(&mut o, AtmosphericPressure::standard().is_plausible());
                    o.push(' ');
                    d(&mut o, AtmosphericPressure::zero().get_hecto_pascal());
                }
                "ad" => {
                    let alt = h(arg(0));
                    d(&mut o, air_density(alt)); o.push(' '); d(&mut o, air_density_ratio(alt));
                }
                "dp" => {
                    d(&mut o, calculate_dew_point(Temperature::from_kelvin(h(arg(0))), h(arg(1))).to_kelvin());
                }
                "tp" => {
                    let v = h(arg(0));
                    let wv = h(arg(1));
                    let t = Temperature::from_kelvin(v);
                    let uu = Temperature::from_celsius(wv);
                    d(&mut o, t.to_celsius()); o.push(' ');
                    d(&mut o, uu.to_kelvin()); o.push(' ');
                    d(&mut o, t.absolute().to_kelvin()); o.push(' ');
                    d(&mut o, (t + uu).to_kelvin()); o.push(' ');
                    d(&mut o, (t - uu).to_kelvin()); o.push(' ');
                    d(&mut o, (-t).to_kelvin()); o.push(' ');
                    d(&mut o, (t * wv).to_kelvin()); o.push(' ');
                    d(&mut o, (t / wv).to_kelvin()); o.push(' ');
                    d(&mut o, kelvin_to_celsius(v)); o.push(' ');
                    d(&mut o, celsius_to_kelvin(wv)); o.push(' ');
                    b(&mut o, t < uu); b(&mut o, t == uu); b(&mut o, t > uu); b(&mut o, t <= uu); b(&mut o, t >= uu);
                    let mut m = t;
                    m += uu; o.push(' '); d(&mut o, m.to_kelvin());
                    m -= uu; o.push(' '); d(&mut o, m.to_kelvin());
                    m *= wv; o.push(' '); d(&mut o, m.to_kelvin());
                    m /= wv; o.push(' '); d(&mut o, m.to_kelvin());
                    o.push(' '); d(&mut o, Temperature::from_native(v).to_native());
                }
                "cn" => {
                    let mut s = CuSonde::default();
                    s.reset();
                    state(&mut o, &s);
                    cs = Some(s);
                }
                "cr" => {
                    let s = cs.as_mut().unwrap();
                    s.reset();
                    state(&mut o, s);
                }
                "cm" => {
                    let s = cs.as_mut().unwrap();
                    let m = Measurement {
                        flying: x(arg(4)) != 0,
                        temperature_available: x(arg(5)) != 0,
                        temperature: Temperature::from_kelvin(h(arg(2))),
                        humidity_available: x(arg(6)) != 0,
                        humidity: h(arg(3)),
                        any_altitude: if x(arg(7)) == 0 { Some(h(arg(0))) } else { None },
                        altitude_agl: h(arg(1)),
                    };
                    s.update_measurements(&m);
                    state(&mut o, s);
                }
                "cf" => {
                    let s = cs.as_mut().unwrap();
                    s.set_forecast_temperature(Temperature::from_kelvin(h(arg(0))));
                    state(&mut o, s);
                }
                "cu" => {
                    let s = cs.as_mut().unwrap();
                    let lv = x(arg(0)) as usize;
                    let mgt = s.max_ground_temperature;
                    let l = &mut s.cslevels[lv];
                    l.update_temps(x(arg(3)) != 0, h(arg(2)), Temperature::from_kelvin(h(arg(1))));
                    l.update_thermal_index(h(arg(4)), mgt);
                    state(&mut o, s);
                }
                "ct" => {
                    let s = cs.as_mut().unwrap();
                    s.find_thermal_height(x(arg(0)) as u16);
                    state(&mut o, s);
                }
                "cb" => {
                    let s = cs.as_mut().unwrap();
                    s.find_cloud_base(x(arg(0)) as u16);
                    state(&mut o, s);
                }
                "cg" => {
                    let s = cs.as_mut().unwrap();
                    s.ground_height = h(arg(0));
                    state(&mut o, s);
                }
                _ => o.push('?'),
            }
            o.push(' ');
        }
        let _ = writeln!(w, "{}", o);
    }
    let _ = w.flush();
}
