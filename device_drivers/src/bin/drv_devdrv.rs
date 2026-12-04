// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Treiber für device_drivers (Rust-Seite, w8a); Format siehe vergleich/drv_devdrv.cpp.
use basis_core::TimeStamp;
use geo_core::{GeoPoint, SpeedVector};
use math_core::Angle;
use nmea::flarm::StaticString;
use nmea::info::NmeaInfo;
use device_drivers::{registry, Device};
use nmea::validity::Validity;
use std::io::{BufRead, Write};

struct W(String);

impl W {
    fn u(&mut self, x: u64) {
        self.0.push_str(&format!("{:x} ", x));
    }
    fn i(&mut self, x: i32) {
        self.u(x as u32 as u64);
    }
    fn d(&mut self, x: f64) {
        // NaN-Vorzeichen/Nutzlast sind plattformabhaengig (libm): auf kanonisches NaN normiert, wie in drv_devdrv.cpp
        self.u(if x.is_nan() { f64::NAN.to_bits() } else { x.to_bits() });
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
    // w8a: in w7a nicht verglichene Felder
    w.u(n.acceleration.available as u64);
    w.u(n.acceleration.real as u64);
    w.d(n.acceleration.g_load);
    {
        let e = &n.settings;
        w.v(&e.mac_cready_available);
        w.d(e.mac_cready);
        w.v(&e.ballast_fraction_available);
        w.d(e.ballast_fraction);
        w.v(&e.ballast_overload_available);
        w.d(e.ballast_overload);
        w.v(&e.wing_loading_available);
        w.d(e.wing_loading);
        w.d(e.ballast_litres);
        w.v(&e.ballast_litres_available);
        w.v(&e.bugs_available);
        w.d(e.bugs);
        w.v(&e.qnh_available);
        w.d(e.qnh.value);
        w.v(&e.volume_available);
        w.u(e.volume as u64);
        w.v(&e.has_active_frequency);
        w.u(rf_value(&e.active_frequency));
        w.s(&e.active_freq_name);
        w.v(&e.has_standby_frequency);
        w.u(rf_value(&e.standby_frequency));
        w.s(&e.standby_freq_name);
        w.v(&e.swap_frequencies);
        w.v(&e.has_transponder_code);
        w.u(e.transponder_code.value as u64);
        w.v(&e.has_transponder_mode);
        w.u(e.transponder_mode.mode as u8 as u64);
    }
    w.u(n.temperature_available as u64);
    w.d(n.temperature.to_kelvin());
    w.u(n.humidity_available as u64);
    w.d(n.humidity);
    w.u(n.switch_state.flight_mode as u64);
    w.u(n.switch_state.flap_position as u64);
    w.u(n.switch_state.user_switch as u64);
    w.u(n.switch_state.airbrake_state as u64);
    w.u(n.switch_state.vega.inputs as u64);
    w.u(n.switch_state.vega.outputs as u64);
    for d in [&n.device, &n.secondary_device] {
        w.s(&d.product);
        w.s(&d.serial);
        w.s(&d.hardware_version);
        w.s(&d.software_version);
    }
    {
        let g = &n.engine;
        w.v(&g.ignitions_per_second_available);
        w.d(g.ignitions_per_second as f64);
        w.v(&g.revolutions_per_second_available);
        w.d(g.revolutions_per_second as f64);
        w.v(&g.cht_temperature_available);
        w.d(g.cht_temperature.to_kelvin());
        w.v(&g.egt_temperature_available);
        w.d(g.egt_temperature.to_kelvin());
    }
    w.0.push('s');
    for c in device_drivers::util::messages() {
        w.0.push_str(&format!("{:02x}", c));
    }
    w.0.push(' ');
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

fn run_list(parser: &mut dyn Device, info: &mut NmeaInfo, sents: &[Vec<u8>], base: f64, show: Option<&mut W>) -> f64 {
    let mut c = base;
    let mut show = show;
    for (k, s) in sents.iter().enumerate() {
        c = base + (k as f64 + 1.0) * 1.25;
        info.clock = TimeStamp::new(c);
        let r = parser.parse_nmea(s, info);
        if let Some(w) = show.as_deref_mut() {
            w.0.push_str(if r { "R1 " } else { "R0 " });
            dump(w, info);
        }
    }
    c
}

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut so = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let kat = it.next().unwrap_or("");
        let l1 = it.next().unwrap_or("");
        let l2 = it.next().unwrap_or("");
        let mut w = W(String::new());
        device_drivers::util::clear_messages();
        let mut info = fresh();
        let Some(mut parser) = registry::create(kat) else { writeln!(so, "?").unwrap(); continue; };
        let s1 = split_list(l1);
        let last = run_list(parser.as_mut(), &mut info, &s1, 0.0, Some(&mut w));
        for age in [7.0, 40.0, 400.0, 4000.0] {
            let mut e = info.clone();
            e.clock = TimeStamp::new(last + age);
            e.expire();
            w.0.push_str("E ");
            dump(&mut w, &e);
        }
        let s2 = split_list(l2);
        if !s2.is_empty() {
            let mut i2 = fresh();
            let mut p2 = registry::create(kat).unwrap();
            let last2 = run_list(p2.as_mut(), &mut i2, &s2, 100.0, None);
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

/// Rohwert der Funkfrequenz (kHz minus 100 MHz; 0 = nicht definiert), ohne eigenen Zugriffsweg in RadioFrequency.
fn rf_value(f: &engine_airspace::radio_frequency::RadioFrequency) -> u64 {
    if f.is_defined() {
        (f.get_kilo_hertz() - 100000) as u64
    } else {
        0
    }
}
