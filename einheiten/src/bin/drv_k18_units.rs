// k18 (Kopie k6): Rust-Treiber zu vergleich/drv_k6_units.cpp (Units: Descriptor, Settings, System, Temperature, Units, UnitsStore, UnitsGlue ohne UI).
use basis_core::atmosphere::{AtmosphericPressure, Temperature};
use basis_core::units::units as un;
use basis_core::units::units_glue::load_from_os_language_default;
use basis_core::units::units_store as store;
use basis_core::units::{Unit, UnitGroup, UnitSetting, descriptor, system};
use std::io::{BufRead, Write};

fn d(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn h(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn hx(s: &str) -> String {
    if s.is_empty() {
        "-".to_string()
    } else {
        s.bytes().map(|b| format!("{:02x}", b)).collect()
    }
}
fn group(g: u8) -> UnitGroup {
    match g {
        0 => UnitGroup::None,
        1 => UnitGroup::Distance,
        2 => UnitGroup::Altitude,
        3 => UnitGroup::Temperature,
        4 => UnitGroup::HorizontalSpeed,
        5 => UnitGroup::VerticalSpeed,
        6 => UnitGroup::WindSpeed,
        7 => UnitGroup::TaskSpeed,
        8 => UnitGroup::Pressure,
        9 => UnitGroup::WingLoading,
        10 => UnitGroup::Mass,
        _ => UnitGroup::Rotation,
    }
}
fn sp(s: &UnitSetting) -> String {
    format!(
        "{} {} {} {} {} {} {} {} {} {} {}",
        s.distance_unit as u8, s.altitude_unit as u8, s.temperature_unit as u8, s.speed_unit as u8, s.vertical_speed_unit as u8,
        s.wind_speed_unit as u8, s.task_speed_unit as u8, s.pressure_unit as u8, s.wing_loading_unit as u8, s.mass_unit as u8,
        s.rotation_unit as u8
    )
}
fn setting(a: &[u8]) -> UnitSetting {
    let u = |i: usize| Unit::from_u8(a[i]);
    UnitSetting::new(u(0), u(1), u(2), u(3), u(4), u(5), u(6), u(7), u(8), u(9), u(10))
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut buf = String::new();
    for line in stdin.lock().lines() {
        buf.clear();
        let line = line.unwrap();
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        let r = match t[0] {
            "desc" => {
                let u: u8 = t[1].parse().unwrap();
                let ud = &descriptor::UNIT_DESCRIPTORS[u as usize];
                format!("{} {} {}", hx(ud.name.unwrap_or("")), d(ud.factor_to_user), d(ud.offset_to_user))
            }
            "conv" => {
                let un_ = Unit::from_u8(t[1].parse().unwrap());
                let v = h(t[2]);
                format!("{} {}", d(system::to_user_unit(v, un_)), d(system::to_sys_unit(v, un_)))
            }
            "cfg" => {
                let a: Vec<u8> = (0..11).map(|i| t[1 + i].parse().unwrap()).collect();
                let v = h(t[12]);
                let s = setting(&a);
                un::set_config(s);
                let mut r = format!(
                    "{} {} {} {} {} {} {} {} {} {}",
                    un::get_user_wing_loading_unit() as u8, un::get_user_mass_unit() as u8, un::get_user_distance_unit() as u8,
                    un::get_user_altitude_unit() as u8, un::get_user_temperature_unit() as u8, un::get_user_speed_unit() as u8,
                    un::get_user_task_speed_unit() as u8, un::get_user_vertical_speed_unit() as u8, un::get_user_wind_speed_unit() as u8,
                    un::get_user_pressure_unit() as u8
                );
                for g in 0..=11u8 {
                    r += &format!(" {}", un::get_user_unit_by_group(group(g)) as u8);
                }
                r += &format!(
                    " {} {} {} {} {} {} {} {}",
                    hx(un::get_speed_name()), hx(un::get_vertical_speed_name()), hx(un::get_wind_speed_name()), hx(un::get_distance_name()),
                    hx(un::get_altitude_name()), hx(un::get_temperature_name()), hx(un::get_task_speed_name()), hx(un::get_pressure_name())
                );
                let vals = [
                    un::to_user_altitude(v), un::to_sys_altitude(v), un::to_user_distance(v), un::to_sys_distance(v), un::to_user_speed(v),
                    un::to_sys_speed(v), un::to_user_vspeed(v), un::to_sys_vspeed(v), un::to_user_task_speed(v), un::to_sys_task_speed(v),
                    un::to_user_wind_speed(v), un::to_sys_wind_speed(v), un::to_user_pressure_double(v), un::to_sys_pressure(v),
                    un::to_user_mass(v), un::to_sys_mass(v), un::to_user_rotation(v), un::to_sys_rotation(v),
                    un::to_user_pressure(AtmosphericPressure::hecto_pascal(v)), un::from_user_pressure(v).get_hecto_pascal(),
                    Temperature::from_user(v).to_kelvin(), Temperature::from_kelvin(v).to_user(), Temperature::from_celsius(v).to_kelvin(),
                    Temperature::from_kelvin(v).to_celsius(),
                ];
                for x in vals {
                    r += &format!(" {}", d(x));
                }
                r += &format!(" {}", store::equals_preset_units(s));
                r
            }
            "store" => {
                let i: usize = t[1].parse().unwrap();
                format!("{} {} {} {}", hx(store::get_name(i)), sp(&store::read(i)), store::count(), store::equals_preset_units(store::read(i)))
            }
            "tmp" => {
                let (a, b, k) = (Temperature::from_kelvin(h(t[1])), Temperature::from_kelvin(h(t[2])), h(t[3]));
                let (mut c6, mut c7, mut c8, mut c9) = (a, a, a, a);
                c6 -= b;
                c7 += b;
                c8 *= k;
                c9 /= k;
                let r = [-a, a - b, a + b, a * k, a / k, a.absolute(), c6, c7, c8, c9];
                let mut o = String::new();
                for x in r {
                    o += &format!("{} ", d(x.to_kelvin()));
                }
                o + &format!("{}{}{}{}{}{}", (a < b) as u8, (a <= b) as u8, (a > b) as u8, (a >= b) as u8, (a == b) as u8, (a != b) as u8)
            }
            "glue" => sp(&load_from_os_language_default()),
            "defaults" => {
                let mut s = UnitSetting::new(Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count, Unit::Count);
                s.set_defaults();
                sp(&s)
            }
            "eq" => {
                let a: Vec<u8> = (0..11).map(|i| t[1 + i].parse().unwrap()).collect();
                let b: Vec<u8> = (0..11).map(|i| t[12 + i].parse().unwrap()).collect();
                let (s, u) = (setting(&a), setting(&b));
                format!("{} {}", (s == u) as i32, (s != u) as i32)
            }
            _ => "?".to_string(),
        };
        writeln!(out, "{}", r).unwrap();
    }
}
