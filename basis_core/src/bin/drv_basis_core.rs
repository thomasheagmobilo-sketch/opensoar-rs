// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
use std::io::{self, BufRead};

use basis_core::atmosphere::{air_density, air_density_ratio, calculate_dew_point};
use basis_core::calendar::{days_in_february, days_in_month, days_in_year, is_leap_year};
use basis_core::polar::file_glue::load_from_lines;
use basis_core::polar::parser::{format_polar, format_polar_shape, parse_polar, parse_polar_shape};
use basis_core::polar::store::{get_all, get_default};
use basis_core::time::date_time::{time_raster, time_str};
use basis_core::time::local_time::time_local;
use basis_core::units::descriptor::get_unit_name;
use basis_core::units::units_glue::load_from_os_language_default;
use basis_core::units::units_store as ustore;
use basis_core::units::units as unit_system;
use basis_core::{
    AtmosphericPressure, BrokenDate, BrokenDateTime, BrokenTime, DeltaTime, GpsClock, PeriodClock,
    PolarCoefficients, PolarInfo, PolarPoint, PolarShape, ReplayClock, RoughAltitude, RoughAngle,
    RoughDistance, RoughSpeed, RoughTime, RoughTimeDelta, RoughTimeSpan, RoughVSpeed, Temperature,
    TimeStamp, TimeoutClock, Unit, UnitGroup, UnitSetting, WrapClock,
};
use math_core::Angle;

struct Args {
    tokens: Vec<String>,
    pos: usize,
}

impl Args {
    fn new(line: &str) -> Self {
        Self {
            tokens: line.split_whitespace().map(|s| s.to_string()).collect(),
            pos: 1,
        }
    }

    fn n(&mut self) -> f64 {
        let s = &self.tokens[self.pos];
        self.pos += 1;
        f64::from_bits(u64::from_str_radix(s, 16).unwrap())
    }

    fn i(&mut self) -> i32 {
        let v = self.tokens[self.pos].parse::<i32>().unwrap();
        self.pos += 1;
        v
    }

    fn u(&mut self) -> u32 {
        let v = self.tokens[self.pos].parse::<u32>().unwrap();
        self.pos += 1;
        v
    }

    fn l(&mut self) -> i64 {
        let v = self.tokens[self.pos].parse::<i64>().unwrap();
        self.pos += 1;
        v
    }

    fn w(&mut self) -> String {
        let v = self.tokens[self.pos].clone();
        self.pos += 1;
        v
    }
}

fn unhex(s: &str) -> String {
    let b: Vec<u8> = (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect();
    String::from_utf8(b).unwrap()
}
fn sp() { print!(" "); }
fn d(x: f64) { print!("{:016x}", x.to_bits()); }
fn b(v: bool) { print!("{}", if v { 1 } else { 0 }); }
fn u32_out(v: u32) { print!("{}", v); }
fn i64_out(v: i64) { print!("{}", v); }
fn ns_wrap(seconds: i64) -> i64 { seconds.wrapping_mul(basis_core::time::SYSTEM_CLOCK_TICKS_PER_SEC) }
fn bd_out(d_value: &BrokenDate) {
    i64_out(d_value.year as i64); sp(); i64_out(d_value.month as i64); sp();
    i64_out(d_value.day as i64); sp(); i64_out(d_value.day_of_week as i64);
}
fn bt_out(t: &BrokenTime) {
    i64_out(t.hour as i64); sp(); i64_out(t.minute as i64); sp(); i64_out(t.second as i64);
}
fn bdt_out(x: &BrokenDateTime) { bd_out(&x.date); sp(); bt_out(&x.time); }
fn p_out(p: &PolarPoint) { d(p.v); sp(); d(p.w); }
fn co_out(c: &PolarCoefficients) {
    d(c.a); sp(); d(c.b); sp(); d(c.c); sp(); b(c.is_valid());
}
fn unit_fields(u: &UnitSetting) {
    i64_out(u.distance_unit.index() as i64); sp();
    i64_out(u.altitude_unit.index() as i64); sp();
    i64_out(u.temperature_unit.index() as i64); sp();
    i64_out(u.speed_unit.index() as i64); sp();
    i64_out(u.vertical_speed_unit.index() as i64); sp();
    i64_out(u.wind_speed_unit.index() as i64); sp();
    i64_out(u.task_speed_unit.index() as i64); sp();
    i64_out(u.pressure_unit.index() as i64); sp();
    i64_out(u.wing_loading_unit.index() as i64); sp();
    i64_out(u.mass_unit.index() as i64); sp();
    i64_out(u.rotation_unit.index() as i64);
}
fn ts(a: &mut Args) -> TimeStamp { TimeStamp::new(a.n()) }
fn bd(a: &mut Args) -> BrokenDate { BrokenDate::new(a.u(), a.u(), a.u()) }
fn bt(a: &mut Args) -> BrokenTime { BrokenTime::new(a.u(), a.u(), a.u()) }
const GROUPS: [UnitGroup; 12] = [
    UnitGroup::None, UnitGroup::Distance, UnitGroup::Altitude, UnitGroup::Temperature,
    UnitGroup::HorizontalSpeed, UnitGroup::VerticalSpeed, UnitGroup::WindSpeed,
    UnitGroup::TaskSpeed, UnitGroup::Pressure, UnitGroup::WingLoading, UnitGroup::Mass,
    UnitGroup::Rotation,
];

fn decode_hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

struct TestProfile { polar: Option<String>, ex: bool, exid: bool, msgs: std::cell::Cell<u32> }
impl basis_core::polar::glue::ProfileAccess for TestProfile {
    fn get_polar(&self) -> Option<String> { self.polar.clone() }
    fn exists_polar(&self) -> bool { self.ex }
    fn exists_polar_id(&self) -> bool { self.exid }
    fn show_message(&self, _text: &str, _caption: &str) { self.msgs.set(self.msgs.get() + 1); }
}

fn xt(a: &mut Args) {
    let op = a.w();
    print!("{} ", op);
    match op.as_str() {
        "btsm" => {
            let l = a.l();
            let x = BrokenTime::from_since_midnight(l.rem_euclid(86400)); bt_out(&x); sp();
            let y = BrokenTime::from_since_midnight_checked(l); bt_out(&y);
        }
        "rtsm" => {
            let l = a.l(); let m = a.u(); let st = ts(a);
            let x = RoughTime::from_since_midnight(l.rem_euclid(86400));
            u32_out(x.get_minute_of_day()); sp();
            let y = RoughTime::from_minute_of_day(m); u32_out(y.get_minute_of_day()); sp();
            let z = RoughTime::from_since_midnight_checked(l); u32_out(z.get_minute_of_day()); sp();
            let w = RoughTime::from_stamp(st); u32_out(w.get_minute_of_day());
            let inv = basis_core::time::rough_time_plus(RoughTime::invalid(), RoughTimeDelta::from_minutes(5));
            sp(); b(inv.is_valid());
        }
        "bdtx" => {
            let date = bd(a);
            let v = BrokenDateTime::new(a.u(), a.u(), a.u(), a.u(), a.u(), a.u());
            let w = BrokenDateTime::new(a.u(), a.u(), a.u(), a.u(), a.u(), a.u());
            bdt_out(&BrokenDateTime::from_date(date)); sp();
            i64_out(ns_wrap(v.difference(&w)));
        }
        "clk" => {
            use basis_core::calendar::{RealSystemClock, SystemClock};
            let n0 = basis_core::time::date_time::now();
            let sys = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
            b((n0 - sys).abs() <= 2); sp();
            b((<RealSystemClock as SystemClock>::now_unix() - sys).abs() <= 2); sp();
            let y = basis_core::time::date_time::str_now("%Y"); b(y.len() == 4 && y.parse::<i64>().unwrap() >= 2024); sp();
            let u1 = BrokenDateTime::now_utc::<RealSystemClock>();
            let u2 = BrokenDateTime::now_local::<RealSystemClock>(3600);
            b((u2.difference(&u1) - 3600).abs() <= 2); sp();
            b(u1.is_plausible()); sp();
            d(basis_core::calendar::stamp_from_unix(1234567).value);
            let u3 = basis_core::calendar::now_utc::<RealSystemClock>();
            let u4 = basis_core::calendar::now_local::<RealSystemClock>(-7200);
            sp(); b((u3.difference(&u4) - 7200).abs() <= 2);
        }
        "incd" => {
            let (y, m, dd) = (a.u(), a.u(), a.u()); let dow = a.i();
            let mut v = BrokenDate::new(y, m, dd); v.day_of_week = dow as i8;
            v.increment_day(); bd_out(&v);
            v.decrement_day(); sp(); bd_out(&v);
        }
        "ug2" => {
            use basis_core::units::units_glue::{auto_detect, LanguageDetector};
            struct Uk; struct Au; struct Xx;
            impl LanguageDetector for Uk { fn detect() -> Option<String> { Some("en_UK".to_string()) } }
            impl LanguageDetector for Au { fn detect() -> Option<String> { Some("en_AU".to_string()) } }
            impl LanguageDetector for Xx { fn detect() -> Option<String> { Some("xx_XX".to_string()) } }
            i64_out(auto_detect::<Uk>() as i64); sp(); i64_out(auto_detect::<Au>() as i64);
            sp(); i64_out(auto_detect::<Xx>() as i64);
            let s = basis_core::units::units_glue::load_from_os_language::<Uk>();
            sp(); i64_out(s.get_by_group(basis_core::units::UnitGroup::Altitude) as i64);
        }
        "sysclk" => {
            use std::time::{Duration, UNIX_EPOCH};
            let us = a.l();
            let t = if us >= 0 { UNIX_EPOCH + Duration::from_micros(us as u64) }
                    else { UNIX_EPOCH - Duration::from_micros(us.unsigned_abs()) };
            i64_out(basis_core::time::period_clock::nanos_since_epoch(t)); sp();
            i64_out(basis_core::calendar::unix_from_system_time(t));
        }
        "fut" => { let x = BrokenDateTime::from_unix_time(a.l()); bdt_out(&x); }
        "cusseq" => {
            use basis_core::atmosphere::{CuSonde, Measurement};
            let n = a.i();
            let mut sonde = CuSonde::default(); sonde.reset();
            for _ in 0..n {
                let alt = a.n(); let agl = a.n(); let temp = a.n(); let hum = a.n();
                let flying = a.i() != 0; let ta = a.i() != 0; let ha = a.i() != 0;
                let m = Measurement {
                    flying, temperature_available: ta, temperature: Temperature::from_kelvin(temp),
                    humidity_available: ha, humidity: hum, any_altitude: Some(alt), altitude_agl: agl,
                };
                sonde.update_measurements(&m);
                sp(); u32_out(sonde.last_level as u32); sp(); d(sonde.ground_height);
                sp(); d(sonde.thermal_height); sp(); d(sonde.cloud_base);
            }
        }
        "uidx" => { let n = a.i(); i64_out(Unit::from_u8(n as u8) as i64); }
        "tsf" => {
            let fmt = unhex(&a.w()); let t = a.l();
            print!("{}", time_str(t, &fmt));
        }
        "ug" => {
            let g = GROUPS[(a.i().clamp(0, 11)) as usize];
            i64_out(basis_core::units::units::get_user_wing_loading_unit() as i64); sp();
            i64_out(basis_core::units::units::get_user_mass_unit() as i64); sp();
            i64_out(basis_core::units::units::get_user_unit_by_group(g) as i64); sp();
            let def = UnitSetting::default(); unit_fields(&def);
            sp(); i64_out(basis_core::units::units_glue::find_language("en_UK") as i64);
            sp(); i64_out(basis_core::units::units_glue::find_language("en_AU") as i64);
            sp(); i64_out(basis_core::units::units_glue::find_language("xx_XX") as i64);
            sp(); i64_out(basis_core::units::units_glue::language_table_len() as i64);
        }
        "temp2" => {
            let x = a.n(); let y = a.n();
            let mut p = Temperature::from_kelvin(x); let q = Temperature::from_kelvin(y);
            p -= q; d(p.to_kelvin()); p += q; sp(); d(p.to_kelvin());
            p *= 1.5; sp(); d(p.to_kelvin()); p /= 1.5; sp(); d(p.to_kelvin());
            sp(); d(p.to_kelvin() / q.to_kelvin());
        }
        "pres2" => {
            let x = a.n(); let y = a.n();
            let p = AtmosphericPressure::hecto_pascal(x); let q = AtmosphericPressure::hecto_pascal(y);
            b(p < q); sp(); b(p <= q); sp(); b(p > q); sp(); b(p >= q); sp(); b(p == q);
        }
        "pc" => {
            let dur = a.l();
            let mut p = PeriodClock::default();
            b(p.is_defined()); p.update_now(); sp(); b(p.is_defined());
            sp(); b(p.elapsed_now() >= 0 && p.elapsed_now() < 5_000_000_000);
            sp(); b(p.check_now(0)); sp(); b(p.check_now(1_000_000_000_000));
            p.update_with_offset(10_000_000_000); sp(); b(p.elapsed_now() < 0);
            p.reset(); sp(); b(p.check_update(dur)); sp(); b(p.elapsed_now() < 5_000_000_000);
            sp(); b(p.check_update(1_000_000_000_000)); sp(); b(p.check_always_update(1_000_000_000_000));
            sp(); b(p.check_always_update(0)); sp(); b(p.elapsed_update() >= 0);
            let t = TimeoutClock::new(1_000_000_000_000);
            sp(); b(t.has_expired(0));
            use basis_core::time::SteadyClock; let n = basis_core::time::RealSteadyClock::now();
            sp(); b(!t.has_expired(n)); sp(); b(t.remaining_signed(n) > 0); sp(); b(t.remaining_or_zero(n) > 0);
        }
        "profile" => {
            let polar = unhex(&a.w()); let ex = a.i() != 0; let exid = a.i() != 0; let some = a.i() != 0;
            let pr = TestProfile { polar: if some { Some(polar) } else { None }, ex, exid, msgs: std::cell::Cell::new(0) };
            let r = basis_core::polar::glue::load_from_profile_or_default(&pr);
            u32_out(pr.msgs.get()); sp(); b(r.is_valid()); sp(); co_out(&r.calculate_coefficients());
            sp(); d(r.shape.reference_mass); sp(); d(basis_core::polar::glue::get_default().max_ballast);
        }
        "polfile" => {
            let content = decode_hex_bytes(&a.w());
            let mut path = std::env::temp_dir(); path.push(format!("drvbc_{}.txt", std::process::id()));
            std::fs::write(&path, &content).unwrap();
            let zero = PolarShape::new([PolarPoint { v: 0.0, w: 0.0 }; 3], 0.0);
            let mut polar = PolarInfo { max_ballast: 0.0, shape: zero, wing_area: 0.0, v_no: 0.0 };
            let found = basis_core::polar::file_glue::load_from_file(&mut polar, &path).unwrap();
            b(found); sp(); d(polar.max_ballast); sp(); d(polar.shape.reference_mass);
            let mut p2 = path.clone(); p2.set_extension("out");
            basis_core::polar::file_glue::save_to_file(&polar, &p2).unwrap();
            let back = std::fs::read_to_string(&p2).unwrap();
            sp(); print!("{}", back.trim_end_matches('\n'));
            let nf = basis_core::polar::file_glue::load_from_file(&mut polar, std::path::Path::new("/nonexistent/x/y")).is_err();
            sp(); b(nf);
            let sf = basis_core::polar::file_glue::save_to_file(&polar, std::path::Path::new("/nonexistent/x/o.out")).is_err();
            sp(); b(sf);
            let _ = std::fs::remove_file(&path); let _ = std::fs::remove_file(&p2);
        }
        "cus3" => {
            use basis_core::atmosphere::CuSonde;
            let f0 = a.i() != 0; let f1 = a.i() != 0; let d0 = a.i() != 0; let d1 = a.i() != 0;
            let t0 = a.n(); let t1 = a.n(); let hum = a.n(); let forecast = a.n();
            let mut sonde = CuSonde::new(); sonde.reset();
            if f0 { sonde.cslevels[0].update_temps(d0, hum, Temperature::from_kelvin(t0)); sonde.cslevels[0].update_thermal_index(0.0, sonde.max_ground_temperature); }
            if f1 { sonde.cslevels[1].update_temps(d1, hum, Temperature::from_kelvin(t1)); sonde.cslevels[1].update_thermal_index(100.0, sonde.max_ground_temperature); }
            sonde.set_forecast_temperature(Temperature::from_kelvin(forecast));
            sonde.find_thermal_height(0); sonde.find_cloud_base(0);
            d(sonde.thermal_height); sp(); d(sonde.cloud_base);
            sp(); d(sonde.cslevels[0].thermal_height); sp(); d(sonde.cslevels[0].cloud_base);
        }
        _ => { print!("UNBEKANNT"); }
    }
}

fn run(line: &str) {
    let a = &mut Args::new(line);
    let cmd = a.tokens[0].clone();
    print!("{} ", cmd);

    match cmd.as_str() {
        "calendar" => {
            let year = a.u(); let month = a.u();
            b(is_leap_year(year)); sp(); u32_out(days_in_february(year)); sp();
            u32_out(days_in_month(month, year)); sp(); u32_out(days_in_year(year));
        }
        "bdate" => {
            let value = bd(a); let other = bd(a);
            bd_out(&value); sp(); b(value.is_plausible()); sp(); b(value == other); sp();
            b(value > other); sp(); b(value < other); sp(); i64_out(value.days_since(&other) as i64);
            let mut value = value; value.increment_day(); sp(); bd_out(&value);
            value.decrement_day(); sp(); bd_out(&value);
            value.clear(); sp(); b(value.is_plausible()); sp(); bd_out(&BrokenDate::invalid());
        }
        "julian" => {
            let value = BrokenDate::from_julian_date(a.u());
            bd_out(&value); sp(); i64_out(value.days_since(&BrokenDate::new(2000, 1, 1)) as i64);
        }
        "btime" => {
            let value = BrokenTime::new(a.u(), a.u(), a.u());
            let sod = a.u(); let mod_value = a.u(); let checked = a.u();
            let plus = a.i(); let minus = a.i();
            b(value.is_plausible()); sp(); u32_out(value.get_second_of_day()); sp();
            u32_out(value.hour as u32 * 60 + value.minute as u32); sp();
            i64_out(value.duration_since_midnight());
            let x = BrokenTime::from_second_of_day(sod); sp(); bt_out(&x);
            let y = BrokenTime::from_second_of_day_checked(checked); sp(); bt_out(&y);
            let z = BrokenTime::from_minute_of_day(mod_value); sp(); bt_out(&z);
            let w = BrokenTime::from_minute_of_day_checked(checked); sp(); bt_out(&w);
            let p = value.add_seconds(plus as i64); sp(); bt_out(&p);
            let m = value.sub_seconds(minus as i64); sp(); bt_out(&m);
            sp(); bt_out(&BrokenTime::midnight()); sp(); bt_out(&BrokenTime::invalid());
        }
        "bdt" => {
            let value = BrokenDateTime::new(a.u(), a.u(), a.u(), a.u(), a.u(), a.u());
            let utc = a.l();
            bdt_out(&value); sp(); b(value.is_plausible()); sp();
            b(value.is_date_plausible()); sp(); b(value.is_time_plausible());
            sp(); i64_out(ns_wrap(value.to_time_point()));
            let other = BrokenDateTime::from_unix_time(utc); sp(); bdt_out(&other);
            sp(); bdt_out(&value.at_midnight());
            let p = value.add_seconds(3661); sp(); bdt_out(&p);
            let m = value.sub_seconds(3661); sp(); bdt_out(&m);
            sp(); i64_out(ns_wrap(value.to_time_point()).wrapping_sub(ns_wrap(other.to_time_point()))); sp(); bdt_out(&BrokenDateTime::invalid());
            let date = bd(a); sp();
            bdt_out(&BrokenDateTime::from_date_time(date, BrokenTime::new(1, 2, 3)));
        }
        "timeraster" => { i64_out(time_raster(a.l(), a.l(), a.u() as u16)); }
        "timestr" => {
            let t = a.l();
            print!("{} {}", time_str(t, "%Y%m%d_%H%M%S"), time_str(t, "%Y-%m-%d %H:%M:%S"));
            println!();
            return;
        }
        "stamp" => {
            let x = ts(a);
            b(x.is_defined()); sp(); d(x.to_duration()); sp();
            i64_out(x.cast_minutes()); sp(); i64_out(x.cast_seconds());
            d(basis_core::time::stamp::fdim(x, TimeStamp::new(1.0))); sp();
            d((x + 5.0).value); sp(); d((x - 5.0).value);
        }
        "delta" => {
            let x = ts(a); let y = ts(a); let mind = a.n(); let tol = a.n();
            let mut delta = DeltaTime::default(); delta.reset(); sp(); b(delta.is_defined());
            sp(); d(delta.update(x, mind, tol)); sp(); d(delta.update(y, mind, tol));
            sp(); d(delta.update(y, mind, tol));
            delta.reset(); sp(); b(delta.is_defined()); sp(); d(delta.update(x, mind, tol));
        }
        "gpsclock" => {
            let x = ts(a); let y = ts(a); let dt = a.n();
            let mut g = GpsClock::default(); sp(); b(g.check_advance(x, dt));
            sp(); b(g.check_advance(y, dt)); sp(); b(g.check_reverse(y - 1.0));
            g.reset(); sp(); b(g.check_advance(x, dt));
        }
        "replayclock" => {
            let x = ts(a); let y = ts(a); let z = ts(a);
            let mut r = ReplayClock::default(); r.reset();
            d(r.next_clock(x).value); sp(); d(r.next_clock(y).value); sp(); d(r.next_clock(z).value);
            r.reset(); sp(); d(r.next_clock(z).value); sp(); d(r.next_clock(x).value);
        }
        "periodclock" => {
            let now1 = a.l(); let now2 = a.l(); let dur = a.l();
            let mut p = PeriodClock::new();
            sp(); b(p.is_defined()); sp(); i64_out(p.elapsed(now1));
            sp(); b(p.check(now1, dur));
            p.update(now2); sp(); b(p.is_defined()); sp(); i64_out(p.elapsed(now2));
            let mut up = false;
            if p.check(now2 + dur, dur) { p.update(now2 + dur); up = true; }
            sp(); b(up);
            let always = p.check(now2 + dur, dur); p.update(now2 + dur); sp(); b(always);
            p.reset(); sp(); b(p.is_defined());
        }
        "timeoutclock" => {
            let now = a.l(); let max_duration = a.l();
            let clock = TimeoutClock::new_at(now, max_duration);
            let e = clock.clock.elapsed(now);
            sp(); b(clock.has_expired(now)); sp(); i64_out(e);
            sp(); i64_out(clock.remaining_signed(now)); sp(); i64_out(clock.remaining_or_zero(now));
        }
        "roughtime" => {
            let value = RoughTime::new(a.u(), a.u());
            let other = RoughTime::new(a.u(), a.u());
            let checked_min = a.i();
            let sod = a.u();
            let plus = a.i(); let minus = a.i();
            u32_out(value.get_minute_of_day()); sp(); b(value.is_valid()); sp();
            u32_out(value.get_hour()); sp(); u32_out(value.get_minute());
            sp(); b(value == other); sp(); b(value != other); sp(); b(value.less_than(other));
            sp(); b(value.greater_than(other)); sp(); b(value.less_equal(other));
            sp(); b(value.greater_equal(other));
            let mut y = value; y.increment(); sp(); u32_out(y.get_minute_of_day());
            y.decrement(); sp(); u32_out(y.get_minute_of_day());
            let mut z = RoughTime::invalid(); sp(); b(z.is_valid()); z.set_invalid(); sp(); b(z.is_valid());
            let r1 = RoughTime::from_minute_of_day_checked_int(checked_min); sp(); u32_out(r1.get_minute_of_day());
            let r2 = RoughTime::from_second_of_day_checked(sod); sp(); u32_out(r2.get_minute_of_day());
            let cp = basis_core::time::rough_time_plus(value, RoughTimeDelta::from_minutes(plus));
            sp(); u32_out(cp.get_minute_of_day());
            let cm = basis_core::time::rough_time_minus(value, RoughTimeDelta::from_minutes(minus));
            sp(); u32_out(cm.get_minute_of_day());
            sp(); d(value.to_stamp().value);
        }
        "roughtimespan" => {
            let start = RoughTime::new(a.u(), a.u()); let end = RoughTime::new(a.u(), a.u());
            let now = RoughTime::new(a.u(), a.u());
            let span = RoughTimeSpan::new(start, end);
            b(span.is_defined()); sp(); b(span.has_begun(now)); sp(); b(span.has_ended(now));
            sp(); b(span.is_inside(now)); sp(); u32_out(span.start.get_minute_of_day());
            sp(); u32_out(span.end.get_minute_of_day()); sp(); b(RoughTimeSpan::invalid().is_defined());
        }
        "roughtimedelta" => {
            let v = a.i();
            let delta = RoughTimeDelta::from_minutes(v);
            i64_out(delta.as_minutes() as i64); sp(); i64_out(delta.as_seconds() as i64);
            sp(); i64_out(delta.neg().as_minutes() as i64);
            let s = RoughTimeDelta::from_seconds(v * 60); sp(); i64_out(s.as_minutes() as i64);
            let h = RoughTimeDelta::from_hours(v); sp(); i64_out(h.as_minutes() as i64);
            let z = RoughTimeDelta::from_duration(v as i64 * 60); sp(); i64_out(z.as_minutes() as i64);
            sp(); b(delta == RoughTimeDelta::from_minutes(v)); sp();
            b(delta != RoughTimeDelta::from_hours(v / 60 + 1));
        }
        "time_local" => {
            let x = ts(a); let off = a.i();
            d(time_local(x, RoughTimeDelta::from_minutes(off)).value);
        }
        "wrapclock" => {
            let mut clock = WrapClock::default(); clock.reset();
            for _ in 0..3 {
                let stamp = ts(a); let mut date = bd(a); let time = bt(a);
                let result = clock.normalise(stamp, &mut date, &time);
                sp(); d(result.value); sp(); bd_out(&date);
            }
        }
        "unit" => {
            let unit = Unit::from_u8(a.i() as u8); let x = a.n();
            print!("{} ", get_unit_name(unit));
            d(basis_core::units::system::to_user_unit(x, unit)); sp();
            d(basis_core::units::system::to_sys_unit(x, unit));
        }
        "unitsettings" => {
            let group = GROUPS[(a.i().clamp(0, 11)) as usize];
            let mut setting = UnitSetting::defaults(); setting.set_defaults();
            sp(); unit_fields(&basis_core::units::units::current()); sp(); unit_fields(&setting);
            sp(); i64_out(setting.get_by_group(group).index() as i64);
        }
        "unitstore" => {
            let i = a.u() as usize;
            print!("{} ", ustore::get_name(i));
            unit_fields(&ustore::read(i)); sp(); u32_out(ustore::count() as u32); sp();
            u32_out(ustore::equals_preset_units(ustore::read(i))); sp();
            u32_out(ustore::equals_preset_units(UnitSetting::new(
                Unit::Undefined, Unit::Undefined, Unit::Undefined, Unit::Undefined,
                Unit::Undefined, Unit::Undefined, Unit::Undefined, Unit::Undefined,
                Unit::Undefined, Unit::Undefined, Unit::Undefined,
            )));
        }
        "unitsglue" => { unit_fields(&load_from_os_language_default()); }
        "unitconvert" => {
            let preset = a.u() as usize; let x = a.n();
            basis_core::units::units::set_config(ustore::read(preset));
            print!("{} {} {} {} {} {} {} {}",
                basis_core::units::units::get_speed_name(),
                unit_system::get_vertical_speed_name(), unit_system::get_wind_speed_name(),
                basis_core::units::units::get_distance_name(),
                basis_core::units::units::get_altitude_name(),
                basis_core::units::units::get_temperature_name(),
                basis_core::units::units::get_task_speed_name(),
                basis_core::units::units::get_pressure_name());
            sp(); sp(); d(basis_core::units::units::to_user_altitude(x)); sp(); d(basis_core::units::units::to_sys_altitude(x));
            sp(); d(basis_core::units::units::to_user_distance(x)); sp(); d(basis_core::units::units::to_sys_distance(x));
            sp(); d(basis_core::units::units::to_user_speed(x)); sp(); d(basis_core::units::units::to_sys_speed(x));
            sp(); d(basis_core::units::units::to_user_vspeed(x)); sp(); d(basis_core::units::units::to_sys_vspeed(x));
            sp(); d(basis_core::units::units::to_user_task_speed(x)); sp(); d(basis_core::units::units::to_sys_task_speed(x));
            sp(); d(basis_core::units::units::to_user_wind_speed(x)); sp(); d(basis_core::units::units::to_sys_wind_speed(x));
            sp(); d(unit_system::to_user_pressure_double(x)); sp(); d(unit_system::to_sys_pressure(x));
            sp(); d(basis_core::units::units::to_user_mass(x)); sp(); d(basis_core::units::units::to_sys_mass(x));
            sp(); d(basis_core::units::units::to_user_rotation(x)); sp(); d(basis_core::units::units::to_sys_rotation(x));
            sp(); d(Temperature::from_user(x).to_kelvin()); sp(); d(Temperature::from_kelvin(x).to_user());
            sp(); d(unit_system::to_user_pressure(AtmosphericPressure::hecto_pascal(x))); sp();
            d(basis_core::units::units::from_user_pressure(x).get_hecto_pascal());
            let mut defaults = UnitSetting::defaults(); defaults.set_defaults();
            basis_core::units::units::set_config(defaults);
        }
        "temperature" => {
            let x = a.n(); let y = a.n();
            let p = Temperature::from_kelvin(x); let q = Temperature::from_celsius(y);
            d(p.to_kelvin()); sp(); d(p.to_celsius()); sp(); d(q.to_kelvin()); sp(); d(q.to_celsius());
            sp(); d((p + q).to_kelvin()); sp(); d((p - q).to_kelvin()); sp(); d((-p).to_kelvin());
            sp(); d((p * 1.5).to_kelvin()); sp(); d((p / 2.5).to_kelvin()); sp(); d(p.absolute().to_kelvin());
            sp(); b(p < q); sp(); b(p == q); sp(); d(p.to_user()); sp(); d(Temperature::from_user(x).to_kelvin());
        }
        "pressure" => {
            let alt = a.n(); let ps_hpa = a.n(); let qnh_hpa = a.n();
            let qnh = AtmosphericPressure::hecto_pascal(qnh_hpa);
            let ps = AtmosphericPressure::hecto_pascal(ps_hpa);
            b(qnh.is_plausible()); sp(); b(qnh.is_positive()); sp(); b(AtmosphericPressure::zero().is_plausible());
            sp(); d(qnh.get_pascal()); sp(); d(qnh.get_hecto_pascal());
            sp(); d(AtmosphericPressure::standard().get_hecto_pascal()); sp();
            d(AtmosphericPressure::pascal(ps_hpa).get_hecto_pascal());
            sp(); d(qnh.qnh_altitude_to_static_pressure(alt).get_hecto_pascal());
            sp(); d(qnh.static_pressure_to_qnh_altitude(ps));
            sp(); d(qnh.pressure_altitude_to_qnh_altitude(alt));
            sp(); d(qnh.qnh_altitude_to_pressure_altitude(alt));
            sp(); d(AtmosphericPressure::static_pressure_to_pressure_altitude(ps));
            sp(); d(AtmosphericPressure::pressure_altitude_to_static_pressure(alt).get_hecto_pascal());
            sp(); d(AtmosphericPressure::find_qnh_from_pressure(ps, alt).get_hecto_pascal());
            sp(); d((qnh + ps).get_hecto_pascal()); sp(); d((qnh - ps).get_hecto_pascal());
        }
        "airdensity" => { let alt = a.n(); d(air_density(alt)); sp(); d(air_density_ratio(alt)); }
        "dewpoint" => {
            let temp = a.n(); let hum = a.n();
            d(calculate_dew_point(Temperature::from_kelvin(temp), hum).to_kelvin());
        }
        "cusondelevel" => {
            use basis_core::atmosphere::Level;
            let temp = a.n(); let hum = a.n(); let hagl = a.n(); let max_temp = a.n(); let valid = a.i() != 0;
            let mut level = Level::default();
            level.update_temps(valid, hum, Temperature::from_kelvin(temp));
            level.update_thermal_index(hagl, Temperature::from_kelvin(max_temp));
            b(level.empty()); sp(); b(level.dewpoint_empty()); sp(); d(level.air_temperature.to_kelvin());
            if !level.dewpoint_empty() { sp(); d(level.dewpoint.to_kelvin()); }
            sp(); d(level.dry_temperature.to_kelvin()); sp(); d(level.thermal_index.to_kelvin());
        }
        "cusondestore" => {
            use basis_core::atmosphere::CuSonde;
            let t1 = a.n(); let h1 = a.n(); let t2 = a.n(); let h2 = a.n();
            let hg1 = a.n(); let hg2 = a.n(); let forecast = a.n();
            let mut sonde = CuSonde::new(); sonde.reset();
            sonde.cslevels[0].update_temps(h1 > 0.0, h1, Temperature::from_kelvin(t1));
            sonde.cslevels[0].update_thermal_index(hg1, sonde.max_ground_temperature);
            sonde.cslevels[1].update_temps(h2 > 0.0, h2, Temperature::from_kelvin(t2));
            sonde.cslevels[1].update_thermal_index(hg2, sonde.max_ground_temperature);
            sonde.set_forecast_temperature(Temperature::from_kelvin(forecast));
            d(sonde.max_ground_temperature.to_kelvin()); sp(); d(sonde.ground_height); sp();
            d(sonde.thermal_height); sp(); d(sonde.cloud_base); sp(); u32_out(sonde.last_level as u32);
            sp(); d(sonde.cslevels[0].thermal_index.to_kelvin()); sp(); d(sonde.cslevels[1].thermal_index.to_kelvin());
        }
        "cusondemeas" => {
            use basis_core::atmosphere::{CuSonde, Measurement};
            let alt1 = a.n(); let agl1 = a.n(); let temp1 = a.n(); let hum1 = a.n();
            let alt2 = a.n(); let agl2 = a.n(); let temp2 = a.n(); let hum2 = a.n();
            let flying = a.i() != 0; let tavail = a.i() != 0; let havail = a.i() != 0;
            let mut measurement = Measurement {
                flying, temperature_available: tavail, temperature: Temperature::from_kelvin(temp1),
                humidity_available: havail, humidity: hum1,
                any_altitude: if alt1 >= 0.0 { Some(alt1) } else { None }, altitude_agl: agl1,
            };
            let mut sonde = CuSonde::default(); sonde.reset(); sonde.update_measurements(&measurement);
            u32_out(sonde.last_level as u32); sp(); d(sonde.ground_height);
            measurement.temperature = Temperature::from_kelvin(temp2); measurement.humidity = hum2;
            measurement.any_altitude = if alt2 >= 0.0 { Some(alt2) } else { None };
            measurement.altitude_agl = agl2;
            sonde.update_measurements(&measurement);
            sp(); u32_out(sonde.last_level as u32); sp(); d(sonde.ground_height); sp();
            d(sonde.thermal_height); sp(); d(sonde.cloud_base);
            for level in sonde.cslevels.iter().take(4) {
                sp(); let nonempty = !level.empty(); b(nonempty);
                if nonempty {
                    sp(); d(level.air_temperature.to_kelvin());
                    sp(); d(level.thermal_index.to_kelvin());
                }
            }
        }
        "coeff" => {
            let v1 = a.n(); let v2 = a.n(); let v3 = a.n(); let w1 = a.n(); let w2 = a.n();
            let w3 = a.n(); let v4 = a.n(); let w4 = a.n();
            co_out(&PolarCoefficients::from_3vw(v1, v2, v3, w1, w2, w3)); sp();
            co_out(&PolarCoefficients::from_2vw(v1, v4, w1, w4)); sp();
            co_out(&PolarCoefficients::invalid()); sp();
            b(PolarCoefficients::from_2vw(v1, v4, w1, w4).is_valid());
            let mut ci = PolarCoefficients::from_2vw(v1, v4, w1, w4); ci.set_invalid();
            sp(); co_out(&ci);
        }
        "polarshape" => {
            let v1 = a.n(); let v2 = a.n(); let v3 = a.n();
            let w1 = a.n(); let w2 = a.n(); let w3 = a.n(); let mass = a.n();
            let shape = PolarShape::new([
                PolarPoint { v: v1, w: w1 }, PolarPoint { v: v2, w: w2 }, PolarPoint { v: v3, w: w3 },
            ], mass);
            co_out(&shape.calculate_coefficients()); sp(); b(shape.is_valid()); sp(); d(shape.reference_mass);
            for i in 0..3 { sp(); p_out(&shape.at(i)); }
            let mut sh2 = shape; sh2.at_mut(1).v = v3; sh2.at_mut(1).w = w1;
            sp(); p_out(&sh2.at(1));
        }
        "polarinfo" => {
            let mass = a.n(); let ballast = a.n(); let v1 = a.n(); let w1 = a.n();
            let v2 = a.n(); let w2 = a.n(); let v3 = a.n(); let w3 = a.n();
            let area = a.n(); let v_no = a.n();
            let polar = PolarInfo {
                max_ballast: ballast,
                shape: PolarShape::new([
                    PolarPoint { v: v1, w: w1 }, PolarPoint { v: v2, w: w2 }, PolarPoint { v: v3, w: w3 },
                ], mass),
                wing_area: area, v_no,
            };
            co_out(&polar.calculate_coefficients()); sp(); b(polar.is_valid()); sp(); d(polar.max_ballast);
            sp(); d(polar.wing_area); sp(); d(polar.v_no);
        }
        "polarparse" | "polarparsex" => {
            let s = a.w(); let s = if cmd == "polarparsex" { unhex(&s) } else { s };
            let zero_shape = PolarShape::new([PolarPoint { v: 0.0, w: 0.0 }; 3], 0.0);
            let mut shape = zero_shape;
            let ok_shape = parse_polar_shape(&mut shape, &s);
            b(ok_shape); sp(); d(shape.reference_mass);
            for i in 0..3 { sp(); p_out(&shape.at(i)); }
            sp(); print!("{}", format_polar_shape(&shape));
            let mut polar = PolarInfo { max_ballast: 0.0, shape: zero_shape, wing_area: 0.0, v_no: 0.0 };
            let ok_polar = parse_polar(&mut polar, &s);
            sp(); b(ok_polar); sp(); d(polar.max_ballast); sp(); d(polar.wing_area); sp(); d(polar.v_no);
            sp(); print!("{}", format_polar(&polar, false));
            sp(); print!("{}", format_polar(&polar, true));
        }
        "polarstore" => {
            let i = a.u() as usize;
            let def = get_default();
            print!("{} ", def.name);
            d(def.reference_mass); sp(); d(def.max_ballast); sp(); d(def.v1); sp(); d(def.w1);
            sp(); d(def.v2); sp(); d(def.w2); sp(); d(def.v3); sp(); d(def.w3); sp(); d(def.wing_area);
            sp(); d(def.v_no); sp(); u32_out(def.contest_handicap); sp(); u32_out(def.empty_mass);
            sp(); u32_out(get_all().len() as u32);
            let item = &get_all()[i];
            sp(); print!("{} ", item.name);
            d(item.reference_mass); sp(); d(item.max_ballast); sp(); d(item.v1); sp(); d(item.w1);
            sp(); d(item.v2); sp(); d(item.w2); sp(); d(item.v3); sp(); d(item.w3); sp(); d(item.wing_area);
            sp(); d(item.v_no); sp(); u32_out(item.contest_handicap); sp(); u32_out(item.empty_mass);
            let shape = item.to_polar_shape();
            co_out(&shape.calculate_coefficients()); sp(); d(shape.reference_mass);
            let info = item.to_polar_info(); sp(); d(info.max_ballast); sp(); d(info.wing_area); sp(); d(info.v_no);
        }
        "polarglue" | "polargluex" => {
            let s = a.w(); let s = if cmd == "polargluex" { unhex(&s) } else { s };
            let zero = PolarShape::new([PolarPoint { v: 0.0, w: 0.0 }; 3], 0.0);
            let mut polar = PolarInfo { max_ballast: 0.0, shape: zero, wing_area: 0.0, v_no: 0.0 };
            let ok = parse_polar(&mut polar, &s);
            if !ok || !polar.is_valid() { polar = get_default().to_polar_info(); }
            b(ok); sp(); b(polar.is_valid()); sp(); co_out(&polar.calculate_coefficients());
            sp(); d(polar.shape.reference_mass);
        }
        "polarfileglue" => {
            let l1 = a.w(); let l2 = a.w();
            let zero = PolarShape::new([PolarPoint { v: 0.0, w: 0.0 }; 3], 0.0);
            let mut polar = PolarInfo { max_ballast: 0.0, shape: zero, wing_area: 0.0, v_no: 0.0 };
            let found = load_from_lines(&mut polar, &[&l1, &l2]);
            b(found); sp(); d(polar.max_ballast); sp(); d(polar.shape.reference_mass);
            sp(); print!("{}", basis_core::polar::file_glue::save_to_string(&polar).trim_end_matches('\n'));
        }
        "roughaltitude" => {
            let x = a.i() as i16; let y = a.i() as i16; let dbl = a.n(); let factor = a.n();
            let p = RoughAltitude::new(x); let q = RoughAltitude::new(y); let r = RoughAltitude::from_double(dbl);
            i64_out(p.as_short() as i64); sp(); i64_out(r.as_short() as i64); sp(); b(p.is_positive());
            sp(); b(q.is_negative()); sp(); b(p < q); sp(); b(p == q); sp(); b(p > q);
            sp(); i64_out((p + q).as_short() as i64); sp(); i64_out((p - q).as_short() as i64);
            sp(); d(p * factor); sp(); d(factor * p);
            sp(); d(p / factor); sp(); d(p / q); sp(); i64_out(p.as_int() as i64); sp(); d(p.as_double());
            let mut z = p; z += q; z -= p; sp(); i64_out(z.as_short() as i64);
            z.set_short(5); z.set_int(-7); z.set_double(dbl); sp(); i64_out(z.as_short() as i64);
            sp(); i64_out(RoughAltitude::max().as_short() as i64);
        }
        "roughangle" => {
            let x = a.n(); let y = a.n();
            let p = RoughAngle::new(Angle::radians(x)); let q = RoughAngle::new(Angle::radians(y));
            i64_out(p.value as i64); sp(); i64_out(q.value as i64); sp(); d(p.to_angle().radians_value());
            sp(); d(q.to_angle().radians_value());
            let r = p - q; sp(); i64_out(r.value as i64);
            let mut s = RoughAngle::from_raw(0); s.set(Angle::radians(y)); sp(); i64_out(s.value as i64);
        }
        "roughdistance" => {
            let x = a.n(); let y = a.n();
            let p = RoughDistance::new(x); let q = RoughDistance::new(y);
            u32_out(p.value); sp(); u32_out(q.value); sp(); d(p.as_double()); sp(); b(p < q);
            sp(); b(p > q); sp(); b(p.is_zero());
            let mut r = RoughDistance::from_raw(0); r.set(y); sp(); u32_out(r.value);
        }
        "roughspeed" => {
            let x = a.n(); let y = a.n();
            let p = RoughSpeed::new(x);
            u32_out(p.value as u32); sp(); d(p.as_double());
            let mut q = RoughSpeed::from_raw(0); q.set(y); sp(); u32_out(q.value as u32); sp(); d(q.as_double());
        }
        "roughvspeed" => {
            let x = a.n(); let y = a.n();
            let p = RoughVSpeed::new(x);
            i64_out(p.value as i64); sp(); d(p.as_double());
            let mut q = RoughVSpeed::from_raw(0); q.set(y); sp(); i64_out(q.value as i64); sp(); d(q.as_double());
        }
        "xt" => { xt(a); }
        _ => { print!("UNBEKANNT"); }
    }
    println!();
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if !line.trim().is_empty() { run(&line); }
    }
}
