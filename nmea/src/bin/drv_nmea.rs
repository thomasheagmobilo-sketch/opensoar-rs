// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für nmea (Rust-Seite); Format siehe vergleich/drv_nmea.cpp.
use basis_core::TimeStamp;
use basis_core::atmosphere::temperature::Temperature;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use nmea::flarm::StaticString;
use nmea::info::NmeaInfo;
use nmea::parser::NmeaParser;
use nmea::validity::Validity;
use nmea::attitude::AttitudeState;
use nmea::checksum::{append_nmea_checksum, nmea_checksum, verify_nmea_checksum};
use nmea::csv_line::CsvLine;
use nmea::input_line::NmeaInputLine;
use basis_core::atmosphere::pressure::AtmosphericPressure;
use basis_core::BrokenDate;
use std::io::{BufRead, Write};

struct W(String);

impl W {
    fn u(&mut self, x: u64) {
        self.0.push_str(&format!("{:x} ", x));
    }
    fn i(&mut self, x: i32) {
        self.u(x as u32 as u64);
    }
    fn f32(&mut self, x: f32) {
        self.u(x.to_bits() as u64);
    }
    fn d(&mut self, x: f64) {
        self.u(x.to_bits());
    }
    fn a(&mut self, x: Angle) {
        self.d(x.native_value());
    }
    fn v(&mut self, x: &Validity) {
        self.u(x.to_integer() as u64);
    }
    fn t(&mut self, x: TimeStamp) {
        self.d(x.to_duration());
    }
    fn s<const N: usize>(&mut self, x: &StaticString<N>) {
        self.0.push('s');
        for c in x.as_bytes() {
            self.0.push_str(&format!("{:02x}", c));
        }
        self.0.push(' ');
    }
    fn g(&mut self, g: &GeoPoint) {
        self.a(g.longitude);
        self.a(g.latitude);
    }
    fn sv(&mut self, s: &SpeedVector) {
        self.a(s.bearing);
        self.d(s.norm);
    }
}

fn dump(w: &mut W, n: &NmeaInfo) {
    w.t(n.clock);
    w.v(&n.alive);
    w.u(n.gps.fix_quality as u64);
    w.v(&n.gps.fix_quality_available);
    w.i(n.gps.satellites_used);
    w.v(&n.gps.satellites_used_available);
    for i in 0..12 {
        w.i(n.gps.satellite_ids[i]);
    }
    w.v(&n.gps.satellite_ids_available);
    w.d(n.gps.hdop);
    w.d(n.gps.pdop);
    w.d(n.gps.vdop);
    w.u(n.gps.real as u64);
    w.u(n.gps.replay as u64);
    w.u(n.gps.simulator as u64);
    w.u(n.gps.nonexpiring_internal_gps as u64);
    w.a(n.attitude.bank_angle);
    w.a(n.attitude.pitch_angle);
    w.a(n.attitude.heading);
    w.v(&n.attitude.bank_angle_available);
    w.v(&n.attitude.pitch_angle_available);
    w.v(&n.attitude.heading_available);
    w.v(&n.location_available);
    w.g(&n.location);
    w.v(&n.track_available);
    w.a(n.track);
    w.u(n.airspeed_real as u64);
    w.v(&n.ground_speed_available);
    w.v(&n.airspeed_available);
    w.d(n.ground_speed);
    w.d(n.true_airspeed);
    w.d(n.indicated_airspeed);
    w.v(&n.gps_altitude_available);
    w.d(n.gps_altitude);
    w.d(n.static_pressure.value);
    w.v(&n.static_pressure_available);
    w.d(n.pitot_pressure.value);
    w.v(&n.pitot_pressure_available);
    w.d(n.dyn_pressure.value);
    w.v(&n.dyn_pressure_available);
    w.d(n.sensor_calibration_offset);
    w.d(n.sensor_calibration_factor);
    w.v(&n.sensor_calibration_available);
    w.v(&n.baro_altitude_available);
    w.d(n.baro_altitude);
    w.d(n.pressure_altitude);
    w.v(&n.pressure_altitude_available);
    w.u(n.baro_altitude_weak as u64);
    w.u(n.pressure_altitude_weak as u64);
    w.v(&n.time_available);
    w.t(n.time);
    w.u(n.date_time_utc.date.year as u64);
    w.u(n.date_time_utc.date.month as u64);
    w.u(n.date_time_utc.date.day as u64);
    w.u(n.date_time_utc.date.day_of_week as u8 as u64);
    w.u(n.date_time_utc.time.hour as u64);
    w.u(n.date_time_utc.time.minute as u64);
    w.u(n.date_time_utc.time.second as u64);
    w.v(&n.noncomp_vario_available);
    w.v(&n.total_energy_vario_available);
    w.v(&n.netto_vario_available);
    w.d(n.noncomp_vario);
    w.d(n.total_energy_vario);
    w.d(n.netto_vario);
    w.v(&n.external_wind_available);
    w.sv(&n.external_wind);
    w.v(&n.external_instantaneous_wind_available);
    w.sv(&n.external_instantaneous_wind);
    w.v(&n.variation_available);
    w.a(n.variation);
    w.v(&n.heart_rate_available);
    w.u(n.heart_rate as u64);
    w.v(&n.engine_noise_level_available);
    w.u(n.engine_noise_level as u64);
    w.v(&n.voltage_available);
    w.d(n.voltage);
    w.v(&n.battery_level_available);
    w.d(n.battery_level);
    w.d(n.stall_ratio);
    w.v(&n.stall_ratio_available);
    let f = &n.flarm;
    w.v(&f.error.available);
    w.u(f.error.severity as u64);
    w.u(f.error.code as u64);
    w.v(&f.version.available);
    w.s(&f.version.hardware_version);
    w.s(&f.version.software_version);
    w.s(&f.version.obstacle_version);
    w.v(&f.hardware.available);
    w.s(&f.hardware.device_type);
    w.s(&f.hardware.capabilities);
    w.u(f.status.rx as u64);
    w.u(f.status.tx as u64);
    w.u(f.status.gps as u64);
    w.u(f.status.alarm_level as u64);
    w.v(&f.status.available);
    w.v(&f.traffic.modified);
    w.v(&f.traffic.new_traffic);
    w.u(f.traffic.size as u64);
    for i in 0..f.traffic.size {
        let t = &f.traffic.array[i];
        w.g(&t.location);
        w.d(t.turn_rate);
        w.d(t.climb_rate);
        w.d(t.climb_rate_avg30s);
        w.d(t.relative_north);
        w.d(t.relative_east);
        w.v(&t.valid);
        w.u(t.id as u64);
        w.u(t.distance.value as u64);
        w.u(t.track.value as u16 as u64);
        w.u(t.speed.value as u64);
        w.u(t.altitude.value as u16 as u64);
        w.u(t.relative_altitude.value as u16 as u64);
        w.s(&t.name);
        w.u(t.alarm_level as u64);
        w.u(t.type_ as u64);
        w.u(t.stealth as u64);
        w.u(t.location_available as u64);
        w.u(t.track_received as u64);
        w.u(t.speed_received as u64);
        w.u(t.altitude_available as u64);
        w.u(t.turn_rate_received as u64);
        w.u(t.climb_rate_received as u64);
        w.u(t.climb_rate_avg30s_available as u64);
    }
    w.0.push_str("| ");
}

fn unhex(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut r = Vec::new();
    let mut i = 1;
    while i + 2 <= b.len() {
        r.push(u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0));
        i += 2;
    }
    r
}

fn split_list(t: &str) -> Vec<Vec<u8>> {
    if t == "-" || t.is_empty() {
        return Vec::new();
    }
    t.split(',').map(unhex).collect()
}

fn fresh() -> NmeaInfo {
    let mut info = NmeaInfo::zeroed();
    info.reset();
    info.clock = TimeStamp::new(1.25);
    info
}

fn run_list(parser: &mut NmeaParser, info: &mut NmeaInfo, sents: &[Vec<u8>], base: f64, show: Option<&mut W>) -> f64 {
    let mut c = base;
    let mut show = show;
    for (k, s) in sents.iter().enumerate() {
        c = base + (k as f64 + 1.0) * 1.25;
        info.clock = TimeStamp::new(c);
        let r = parser.parse_line(s, info);
        if let Some(w) = show.as_deref_mut() {
            w.0.push_str(if r { "R1 " } else { "R0 " });
            dump(w, info);
        }
    }
    c
}

fn hexs(w: &mut W, v: &[u8]) {
    w.0.push('x');
    for c in v {
        w.0.push_str(&format!("{:02x}", c));
    }
    w.0.push(' ');
}
fn bo(w: &mut W, b: bool) {
    w.0.push_str(if b { "t " } else { "f " });
}
fn splitc(t: &str) -> Vec<&str> {
    t.split(',').collect()
}
fn csv_op(w: &mut W, l: &mut CsvLine, op: char) -> bool {
    match op {
        'v' => {
            let v = l.read_view();
            hexs(w, &v);
        }
        's' => l.skip(),
        'n' => l.skip_n(2),
        'f' => {
            let c = l.read_first_char();
            w.u(c as u64);
        }
        'o' => {
            let c = l.read_one_char();
            w.u(c as u64);
        }
        'r' => {
            let v = l.read_str(6);
            hexs(w, &v);
        }
        'c' => {
            let r = l.read_compare(b"AB");
            bo(w, r);
        }
        'l' => {
            let x = l.read_long(77);
            w.u(x as u64);
        }
        'i' => {
            let x = l.read_int(-5);
            w.i(x);
        }
        'b' => {
            let x = l.read_bool(true);
            bo(w, x);
        }
        'd' => {
            let x = l.read_double(1.5);
            w.d(x);
        }
        'h' => {
            let x = l.read_hex(0x99);
            w.u(x as u64);
        }
        'D' => {
            let mut x = 3.25;
            let r = l.read_checked_f64(&mut x);
            bo(w, r);
            w.d(x);
        }
        'L' => {
            let mut x = -9i64;
            let r = l.read_checked_long(&mut x);
            bo(w, r);
            w.u(x as u64);
        }
        'W' => {
            let mut x = 9u64;
            let r = l.read_checked_ulong(&mut x);
            bo(w, r);
            w.u(x);
        }
        'N' => {
            let mut x = 9u32;
            let r = l.read_checked_u32(&mut x);
            bo(w, r);
            w.u(x as u64);
        }
        'H' => {
            let mut x = 9u32;
            let r = l.read_hex_checked(&mut x);
            bo(w, r);
            w.u(x as u64);
        }
        'C' => {
            let mut x = 4.5;
            let r = l.read_checked_compare(&mut x, b"XY");
            bo(w, r);
            w.d(x);
        }
        'e' => {
            let r = l.is_empty();
            bo(w, r);
        }
        'R' => {
            let r = l.rest().to_vec();
            hexs(w, &r);
        }
        _ => return false,
    }
    true
}

fn unit_line(t: &[&str]) -> String {
    let mut w = W(String::new());
    let op = if t.len() > 1 { t[1] } else { "" };
    let arg = |i: usize| if t.len() > i { t[i] } else { "" };
    match op {
        "ck" => {
            let s = if t.len() > 2 { unhex(t[2]) } else { Vec::new() };
            w.u(nmea_checksum(&s) as u64);
            let v = verify_nmea_checksum(&s);
            bo(&mut w, v);
            if !s.contains(&b'*') {
                let mut b = s.clone();
                append_nmea_checksum(&mut b);
                hexs(&mut w, &b);
            }
        }
        "csv" => {
            let line = if t.len() > 2 { unhex(t[2]) } else { Vec::new() };
            let mut l = CsvLine::new(&line);
            for c in arg(3).chars() {
                w.0.push(c);
                w.0.push(':');
                csv_op(&mut w, &mut l, c);
                let r = l.rest().to_vec();
                hexs(&mut w, &r);
            }
        }
        "inp" => {
            let line = if t.len() > 2 { unhex(t[2]) } else { Vec::new() };
            let mut l = NmeaInputLine::new(&line);
            for c in arg(3).chars() {
                w.0.push(c);
                w.0.push(':');
                if c == 'B' {
                    let mut a = Angle::zero();
                    let r = l.read_bearing(&mut a);
                    bo(&mut w, r);
                    w.a(a);
                } else if c == 'K' || c == 'S' {
                    let mut sv = SpeedVector::new(Angle::zero(), 0.0);
                    let r = if c == 'K' { l.read_speed_vector_kph(&mut sv) } else { l.read_swapped_speed_vector_kph(&mut sv) };
                    bo(&mut w, r);
                    w.sv(&sv);
                } else {
                    csv_op(&mut w, &mut l.0, c);
                }
                let r = l.rest().to_vec();
                hexs(&mut w, &r);
            }
        }
        "info" => {
            let mut n = fresh();
            let mut clk = 1.25;
            for o in splitc(arg(2)) {
                if o.is_empty() {
                    continue;
                }
                let a: Vec<&str> = o.split(':').collect();
                let f = |i: usize| if i < a.len() { a[i].parse::<f64>().unwrap_or(0.0) } else { 0.0 };
                clk += 1.25;
                n.clock = TimeStamp::new(clk);
                match a[0] {
                    "T" => n.provide_time(TimeStamp::new(f(1))),
                    "DA" => n.provide_date(BrokenDate::new(f(1) as u32, f(2) as u32, f(3) as u32)),
                    "BT" => n.provide_baro_altitude_true(f(1)),
                    "WB" => n.provide_weak_baro_altitude(f(1)),
                    "CB" => n.clear_weak_baro_altitude(),
                    "PT" => n.provide_pressure_altitude(f(1)),
                    "WP" => n.provide_weak_pressure_altitude(f(1)),
                    "CP" => n.clear_weak_pressure_altitude(),
                    "SP" => n.provide_static_pressure(AtmosphericPressure::hecto_pascal(f(1))),
                    "DP" => n.provide_dynamic_pressure(AtmosphericPressure::hecto_pascal(f(1))),
                    "PI" => n.provide_pitot_pressure(AtmosphericPressure::hecto_pascal(f(1))),
                    "SC" => n.provide_sensor_calibration(f(1), f(2)),
                    "BA" => n.provide_both_airspeeds(f(1), f(2)),
                    "TW" => n.provide_true_airspeed_with_altitude(f(1), f(2)),
                    "IW" => n.provide_indicated_airspeed_with_altitude(f(1), f(2)),
                    "TA" => n.provide_true_airspeed(f(1)),
                    "IA" => n.provide_indicated_airspeed(f(1)),
                    "NV" => n.provide_noncomp_vario(f(1)),
                    "TE" => n.provide_total_energy_vario(f(1)),
                    "NT" => n.provide_netto_vario(f(1)),
                    "EW" => n.provide_external_wind(SpeedVector::new(Angle::degrees(f(1)), f(2))),
                    "EI" => n.provide_external_instantaneous_wind(SpeedVector::new(Angle::degrees(f(1)), f(2))),
                    "FL" => n.set_fake_location(GeoPoint::new(Angle::degrees(f(1)), Angle::degrees(f(2))), f(3)),
                    "GS" => {
                        n.ground_speed = f(1);
                        n.ground_speed_available.update(n.clock);
                    }
                    "LA" => {
                        n.location = GeoPoint::new(Angle::degrees(f(1)), Angle::degrees(f(2)));
                        n.location_available.update(n.clock);
                    }
                    "GA" => {
                        n.gps_altitude = f(1);
                        n.gps_altitude_available.update(n.clock);
                    }
                    _ => {}
                }
                bo(&mut w, n.movement_detected());
                let g = n.get_location_or_invalid();
                w.g(&g);
                bo(&mut w, g.is_valid());
                let al = n.get_any_altitude();
                bo(&mut w, al.is_some());
                w.d(al.unwrap_or(0.0));
            }
            dump(&mut w, &n);
        }
        "val" => {
            let mut a = Validity::default();
            let mut b = Validity::default();
            a.clear();
            b.clear();
            for o in splitc(arg(2)) {
                if o.is_empty() {
                    continue;
                }
                let x: Vec<&str> = o.split(':').collect();
                let f = |i: usize| if i < x.len() { x[i].parse::<f64>().unwrap_or(0.0) } else { 0.0 };
                let ms = |i: usize| (f(i) as i64) * 1_000_000;
                w.0.push_str(x[0]);
                w.0.push(':');
                match x[0] {
                    "ua" => a.update(TimeStamp::new(f(1))),
                    "ub" => b.update(TimeStamp::new(f(1))),
                    "ca" => a.clear(),
                    "cb" => b.clear(),
                    "xa" => {
                        let r = a.expire(TimeStamp::new(f(1)), ms(2));
                        bo(&mut w, r);
                    }
                    "oa" => {
                        let r = a.is_older_than(TimeStamp::new(f(1)), ms(2));
                        bo(&mut w, r);
                    }
                    "m" => {
                        let r = a.modified(&b);
                        bo(&mut w, r);
                    }
                    "p" => {
                        let r = a.complement(&b);
                        bo(&mut w, r);
                    }
                    "fa" => {
                        let r = a.fix_time_warp(&b, ms(1));
                        bo(&mut w, r);
                    }
                    "fd" => {
                        let r = a.fix_time_warp(&b, nmea::validity::MINUTE * 5);
                        bo(&mut w, r);
                    }
                    "ia" => {
                        let r = a.is_valid();
                        bo(&mut w, r);
                    }
                    _ => {}
                }
                w.u(a.to_integer() as u64);
                w.u(b.to_integer() as u64);
            }
        }
        "cmp" => {
            let mut bits: Vec<u8> = if t.len() > 2 { t[2].bytes().collect() } else { Vec::new() };
            bits.resize(2 * 32, b'0');
            let mut a = fresh();
            let mut b = fresh();
            a.clock = TimeStamp::new(10.0);
            b.clock = TimeStamp::new(20.0);
            a.gps.satellites_used = 3;
            b.gps.satellites_used = 7;
            if bits[0] == b'1' { a.alive.update(a.clock); }
            if bits[32] == b'1' { b.alive.update(b.clock); }
            {
                let n = &mut a;
if bits[1] == b'1' { let v = 1.25 + 0.0; n.time = TimeStamp::new(v); n.time_available.update(n.clock); }
if bits[2] == b'1' { let v = 1.25 + 1.0; n.location = GeoPoint::new(Angle::degrees(v), Angle::degrees(v + 1.0)); n.location_available.update(n.clock); }
if bits[3] == b'1' { let v = 1.25 + 2.0; n.track = Angle::degrees(v); n.track_available.update(n.clock); }
if bits[4] == b'1' { let v = 1.25 + 3.0; n.ground_speed = v; n.ground_speed_available.update(n.clock); }
if bits[5] == b'1' { let _v = 1.25 + 4.0; n.airspeed_real = true; }
if bits[6] == b'1' { let v = 1.25 + 5.0; n.true_airspeed = v; n.indicated_airspeed = v; n.airspeed_available.update(n.clock); }
if bits[7] == b'1' { let v = 1.25 + 6.0; n.gps_altitude = v; n.gps_altitude_available.update(n.clock); }
if bits[8] == b'1' { let v = 1.25 + 7.0; n.static_pressure = AtmosphericPressure::hecto_pascal(v); n.static_pressure_available.update(n.clock); }
if bits[9] == b'1' { let v = 1.25 + 8.0; n.dyn_pressure = AtmosphericPressure::hecto_pascal(v); n.dyn_pressure_available.update(n.clock); }
if bits[10] == b'1' { let v = 1.25 + 9.0; n.pitot_pressure = AtmosphericPressure::hecto_pascal(v); n.pitot_pressure_available.update(n.clock); }
if bits[11] == b'1' { let v = 1.25 + 10.0; n.sensor_calibration_factor = v; n.sensor_calibration_offset = v; n.sensor_calibration_available.update(n.clock); }
if bits[12] == b'1' { let v = 1.25 + 11.0; n.baro_altitude = v; n.baro_altitude_available.update(n.clock); }
if bits[13] == b'1' { let v = 1.25 + 12.0; n.pressure_altitude = v; n.pressure_altitude_available.update(n.clock); }
if bits[14] == b'1' { let v = 1.25 + 13.0; n.noncomp_vario = v; n.noncomp_vario_available.update(n.clock); }
if bits[15] == b'1' { let v = 1.25 + 14.0; n.total_energy_vario = v; n.total_energy_vario_available.update(n.clock); }
if bits[16] == b'1' { let v = 1.25 + 15.0; n.netto_vario = v; n.netto_vario_available.update(n.clock); }
if bits[17] == b'1' { let v = 1.25 + 16.0; n.external_wind = SpeedVector::new(Angle::degrees(v), v); n.external_wind_available.update(n.clock); }
if bits[18] == b'1' { let v = 1.25 + 17.0; n.external_instantaneous_wind = SpeedVector::new(Angle::degrees(v), v); n.external_instantaneous_wind_available.update(n.clock); }
if bits[19] == b'1' { let v = 1.25 + 18.0; n.variation = Angle::degrees(v); n.variation_available.update(n.clock); }
if bits[20] == b'1' { let v = 1.25 + 19.0; n.heart_rate = v as _; n.heart_rate_available.update(n.clock); }
if bits[27] == b'1' { let v = 1.25 + 26.0; n.engine_noise_level = v as _; n.engine_noise_level_available.update(n.clock); }
if bits[28] == b'1' { let v = 1.25 + 27.0; n.voltage = v; n.voltage_available.update(n.clock); }
if bits[29] == b'1' { let v = 1.25 + 28.0; n.battery_level = v; n.battery_level_available.update(n.clock); }
if bits[30] == b'1' { let v = 1.25 + 29.0; n.stall_ratio = v; n.stall_ratio_available.update(n.clock); }
if bits[31] == b'1' { let _v = 1.25 + 30.0; n.flarm.hardware.device_type.set(b"FW30"); n.flarm.hardware.capabilities.set(b"FW30"); n.flarm.hardware.available.update(n.clock); }
            }
            {
                let n = &mut b;
if bits[33] == b'1' { let v = 2.25 + 0.0; n.time = TimeStamp::new(v); n.time_available.update(n.clock); }
if bits[34] == b'1' { let v = 2.25 + 1.0; n.location = GeoPoint::new(Angle::degrees(v), Angle::degrees(v + 1.0)); n.location_available.update(n.clock); }
if bits[35] == b'1' { let v = 2.25 + 2.0; n.track = Angle::degrees(v); n.track_available.update(n.clock); }
if bits[36] == b'1' { let v = 2.25 + 3.0; n.ground_speed = v; n.ground_speed_available.update(n.clock); }
if bits[37] == b'1' { let _v = 2.25 + 4.0; n.airspeed_real = true; }
if bits[38] == b'1' { let v = 2.25 + 5.0; n.true_airspeed = v; n.indicated_airspeed = v; n.airspeed_available.update(n.clock); }
if bits[39] == b'1' { let v = 2.25 + 6.0; n.gps_altitude = v; n.gps_altitude_available.update(n.clock); }
if bits[40] == b'1' { let v = 2.25 + 7.0; n.static_pressure = AtmosphericPressure::hecto_pascal(v); n.static_pressure_available.update(n.clock); }
if bits[41] == b'1' { let v = 2.25 + 8.0; n.dyn_pressure = AtmosphericPressure::hecto_pascal(v); n.dyn_pressure_available.update(n.clock); }
if bits[42] == b'1' { let v = 2.25 + 9.0; n.pitot_pressure = AtmosphericPressure::hecto_pascal(v); n.pitot_pressure_available.update(n.clock); }
if bits[43] == b'1' { let v = 2.25 + 10.0; n.sensor_calibration_factor = v; n.sensor_calibration_offset = v; n.sensor_calibration_available.update(n.clock); }
if bits[44] == b'1' { let v = 2.25 + 11.0; n.baro_altitude = v; n.baro_altitude_available.update(n.clock); }
if bits[45] == b'1' { let v = 2.25 + 12.0; n.pressure_altitude = v; n.pressure_altitude_available.update(n.clock); }
if bits[46] == b'1' { let v = 2.25 + 13.0; n.noncomp_vario = v; n.noncomp_vario_available.update(n.clock); }
if bits[47] == b'1' { let v = 2.25 + 14.0; n.total_energy_vario = v; n.total_energy_vario_available.update(n.clock); }
if bits[48] == b'1' { let v = 2.25 + 15.0; n.netto_vario = v; n.netto_vario_available.update(n.clock); }
if bits[49] == b'1' { let v = 2.25 + 16.0; n.external_wind = SpeedVector::new(Angle::degrees(v), v); n.external_wind_available.update(n.clock); }
if bits[50] == b'1' { let v = 2.25 + 17.0; n.external_instantaneous_wind = SpeedVector::new(Angle::degrees(v), v); n.external_instantaneous_wind_available.update(n.clock); }
if bits[51] == b'1' { let v = 2.25 + 18.0; n.variation = Angle::degrees(v); n.variation_available.update(n.clock); }
if bits[52] == b'1' { let v = 2.25 + 19.0; n.heart_rate = v as _; n.heart_rate_available.update(n.clock); }
if bits[59] == b'1' { let v = 2.25 + 26.0; n.engine_noise_level = v as _; n.engine_noise_level_available.update(n.clock); }
if bits[60] == b'1' { let v = 2.25 + 27.0; n.voltage = v; n.voltage_available.update(n.clock); }
if bits[61] == b'1' { let v = 2.25 + 28.0; n.battery_level = v; n.battery_level_available.update(n.clock); }
if bits[62] == b'1' { let v = 2.25 + 29.0; n.stall_ratio = v; n.stall_ratio_available.update(n.clock); }
if bits[63] == b'1' { let _v = 2.25 + 30.0; n.flarm.hardware.device_type.set(b"FW30"); n.flarm.hardware.capabilities.set(b"FW30"); n.flarm.hardware.available.update(n.clock); }
            }
            a.complement(&b);
            dump(&mut w, &a);
        }
        "cmp2" => {
            // 10 Bits: a (ign,rev,cht,egt,swap) b (ign,rev,cht,egt,swap), danach Ballastanteil zweimal geliefert
            let mut bits: Vec<u8> = if t.len() > 2 { t[2].bytes().collect() } else { Vec::new() };
            bits.resize(12, b'0');
            let mut a = fresh();
            let mut b = fresh();
            a.clock = TimeStamp::new(10.0);
            b.clock = TimeStamp::new(20.0);
            for (n, o, base) in [(&mut a, 0usize, 1.5f64), (&mut b, 5usize, 2.5f64)] {
                if bits[o] == b'1' { n.engine.ignitions_per_second = base as f32; n.engine.ignitions_per_second_available.update(n.clock); }
                if bits[o + 1] == b'1' { n.engine.revolutions_per_second = (base + 1.0) as f32; n.engine.revolutions_per_second_available.update(n.clock); }
                if bits[o + 2] == b'1' { n.engine.cht_temperature = Temperature::from_kelvin(base + 2.0); n.engine.cht_temperature_available.update(n.clock); }
                if bits[o + 3] == b'1' { n.engine.egt_temperature = Temperature::from_kelvin(base + 3.0); n.engine.egt_temperature_available.update(n.clock); }
                if bits[o + 4] == b'1' { n.settings.swap_frequencies.update(n.clock); }
            }
            b.alive.update(b.clock);
            a.alive.update(a.clock);
            let r1 = b.settings.provide_ballast_fraction(0.5, TimeStamp::new(20.0));
            let r2 = b.settings.provide_ballast_fraction(if bits[10] == b'1' { 0.5 } else { 0.505 }, TimeStamp::new(21.0));
            let r3 = b.settings.provide_ballast_fraction(if bits[11] == b'1' { 1.5 } else { 0.9 }, TimeStamp::new(22.0));
            w.u(r1 as u64); w.u(r2 as u64); w.u(r3 as u64);
            a.complement(&b);
            for k in 0..2 {
                w.f32(a.engine.ignitions_per_second); w.v(&a.engine.ignitions_per_second_available);
                w.f32(a.engine.revolutions_per_second); w.v(&a.engine.revolutions_per_second_available);
                w.d(a.engine.cht_temperature.value); w.v(&a.engine.cht_temperature_available);
                w.d(a.engine.egt_temperature.value); w.v(&a.engine.egt_temperature_available);
                w.v(&a.settings.swap_frequencies);
                w.d(a.settings.ballast_fraction); w.v(&a.settings.ballast_fraction_available);
                if k == 0 { a.engine.expire(TimeStamp::new(40.0)); }
            }
        }
        "att" => {
            let bits: Vec<u8> = if t.len() > 2 { t[2].bytes().collect() } else { b"000000".to_vec() };
            let mut x = AttitudeState::default();
            let mut y = AttitudeState::default();
            x.reset();
            y.reset();
            x.bank_angle = Angle::degrees(1.0);
            x.pitch_angle = Angle::degrees(2.0);
            x.heading = Angle::degrees(3.0);
            y.bank_angle = Angle::degrees(10.0);
            y.pitch_angle = Angle::degrees(20.0);
            y.heading = Angle::degrees(30.0);
            let ts = TimeStamp::new(5.0);
            if bits[0] == b'1' { x.bank_angle_available.update(ts); }
            if bits[1] == b'1' { x.pitch_angle_available.update(ts); }
            if bits[2] == b'1' { x.heading_available.update(ts); }
            if bits[3] == b'1' { y.bank_angle_available.update(ts); }
            if bits[4] == b'1' { y.pitch_angle_available.update(ts); }
            if bits[5] == b'1' { y.heading_available.update(ts); }
            x.complement(&y);
            w.a(x.bank_angle);
            w.a(x.pitch_angle);
            w.a(x.heading);
            w.v(&x.bank_angle_available);
            w.v(&x.pitch_angle_available);
            w.v(&x.heading_available);
            x.expire(TimeStamp::new(20.0));
            w.v(&x.bank_angle_available);
            w.v(&x.pitch_angle_available);
            w.v(&x.heading_available);
        }
        _ => {}
    }
    w.0
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut so = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let _kat = it.next().unwrap_or("");
        if _kat == "U" {
            let t: Vec<&str> = line.split_whitespace().collect();
            writeln!(so, "{}", unit_line(&t)).unwrap();
            continue;
        }
        let l1 = it.next().unwrap_or("");
        let l2 = it.next().unwrap_or("");
        let mut w = W(String::new());
        let mut info = fresh();
        let mut parser = NmeaParser::new();
        let s1 = split_list(l1);
        let last = run_list(&mut parser, &mut info, &s1, 0.0, Some(&mut w));
        for age in [0.5, 1.5, 3.2, 7.0, 40.0, 400.0, 4000.0] {
            let mut e = info.clone();
            e.clock = TimeStamp::new(last + age);
            e.expire();
            w.0.push_str("E ");
            dump(&mut w, &e);
        }
        let s2 = split_list(l2);
        if !s2.is_empty() {
            let mut i2 = fresh();
            let mut p2 = NmeaParser::default();
            let last2 = run_list(&mut p2, &mut i2, &s2, 100.0, None);
            info.alive.update(TimeStamp::new(last));
            i2.alive.update(TimeStamp::new(last2));
            let mut c = info.clone();
            c.complement(&i2);
            w.0.push_str("C ");
            dump(&mut w, &c);
        }
        writeln!(so, "{}", w.0).unwrap();
    }
}
