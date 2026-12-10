// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Rust-Treiber zu vergleich/drv_k27_devbb.cpp (gleiches Zeilenprotokoll).
use basis_core::{BrokenDate, BrokenDateTime, BrokenTime, TimeStamp};
use blackboard::device_blackboard::{DeviceBlackboard, NUMDEV};
use computer::settings::ComputerSettings;
use computer::state::DerivedInfo;
use geo_core::GeoPoint;
use math_core::Angle;
use nmea::info::NmeaInfo;
use nmea::validity::Validity;
use std::io::{self, BufRead, Write};
use std::time::Instant;

fn db(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn hx(d: f64) -> String {
    format!("{:016x}", d.to_bits())
}
fn v(x: &Validity) -> &'static str {
    if x.is_valid() { "1" } else { "0" }
}

struct Clk(Instant);
impl Clk {
    fn nowc(&self) -> f64 {
        100000.0 + self.0.elapsed().as_secs_f64()
    }
    fn now(&self) -> TimeStamp {
        TimeStamp::new(self.nowc())
    }
}

fn setv(c: &Clk, x: &mut Validity, t: &str) {
    if t == "-" {
        x.clear();
    } else {
        x.update(TimeStamp::new(c.nowc() - db(t)));
    }
}

fn fixtime(b: &mut NmeaInfo, ymd: (u32, u32, u32), hh: u32, mm: u32, ss: u32) {
    b.date_time_utc = BrokenDateTime { date: BrokenDate::new(ymd.0, ymd.1, ymd.2), time: BrokenTime::new(hh, mm, ss) };
    b.time = TimeStamp::new((hh * 3600 + mm * 60 + ss) as f64);
}

fn frisch(c: &Clk, b: &NmeaInfo) -> &'static str {
    if c.nowc() - b.clock.to_duration() < 5.0 { " k1" } else { " k0" }
}

fn dumpinfo(c: &Clk, n: &str, b: &NmeaInfo) -> String {
    let mut s = format!(
        "{} {}{}{}{}{}{}{}{}",
        n,
        v(&b.alive),
        v(&b.location_available),
        v(&b.track_available),
        v(&b.ground_speed_available),
        v(&b.gps_altitude_available),
        v(&b.time_available),
        if b.gps.simulator { "1" } else { "0" },
        if b.gps.real { "1" } else { "0" }
    );
    s += &format!(
        " {} {} {} {} {} {}",
        hx(b.location.latitude.native_value()),
        hx(b.location.longitude.native_value()),
        hx(b.track.native_value()),
        hx(b.ground_speed),
        hx(b.gps_altitude),
        hx(b.time.to_duration())
    );
    let d = &b.date_time_utc;
    s += &format!(" {}-{}-{} {}:{}:{}", d.date.year, d.date.month, d.date.day, d.time.hour, d.time.minute, d.time.second);
    s += frisch(c, b);
    s
}

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    let clk = Clk(Instant::now());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut o = String::new();
        let mut bb: Option<DeviceBlackboard> = None;
        let mut ymd = (0u32, 0u32, 0u32);
        for opl in line.split(';') {
            let t: Vec<&str> = opl.split_whitespace().collect();
            if t.is_empty() {
                continue;
            }
            let geo = |lat: &str, lon: &str| GeoPoint::new(Angle::native(db(lon)), Angle::native(db(lat)));
            if t[0] == "new" {
                ymd = (t[1].parse().unwrap(), t[2].parse().unwrap(), t[3].parse().unwrap());
                let (hh, mm, ss): (u32, u32, u32) = (t[4].parse().unwrap(), t[5].parse().unwrap(), t[6].parse().unwrap());
                let utc = BrokenDateTime { date: BrokenDate::new(ymd.0, ymd.1, ymd.2), time: BrokenTime::new(hh, mm, ss) };
                let mut b = DeviceBlackboard::new(clk.now(), utc);
                b.simulator = t[7] == "1";
                o += &format!(
                    "N{}{} ",
                    u8::from(b.gps_info.time.to_duration() == f64::from(b.gps_info.date_time_utc.time.duration_since_midnight() as u32)),
                    u8::from(b.gps_info.date_time_utc.date.year > 0)
                );
                fixtime(&mut b.gps_info.info, ymd, hh, mm, ss);
                for i in b.per_device_data.iter_mut() {
                    fixtime(i, ymd, hh, mm, ss);
                }
                fixtime(&mut b.real_data, ymd, hh, mm, ss);
                fixtime(&mut b.simulator_data, ymd, hh, mm, ss);
                fixtime(&mut b.replay_data, ymd, hh, mm, ss);
                bb = Some(b);
                // global_simulator_flag wirkt im Original erst beim Konstruktor? -> siehe Treiber: Feld simulator
                let _ = t[7];
            }
            let b = bb.as_mut().unwrap();
            match t[0] {
                "flying" => b.calculated_info.flight.flying = t[1] == "1",
                "startup" => {
                    let now = clk.now();
                    b.set_startup_location(geo(t[1], t[2]), db(t[3]), now)
                }
                "dev" => {
                    let idx: usize = t[1].parse().unwrap();
                    let d = b.set_real_state(idx);
                    d.location = geo(t[2], t[3]);
                    d.track = Angle::native(db(t[4]));
                    d.ground_speed = db(t[5]);
                    d.gps_altitude = db(t[6]);
                    let tm = db(t[7]);
                    d.time = TimeStamp::new(tm);
                    d.date_time_utc =
                        BrokenDateTime { date: BrokenDate::new(ymd.0, ymd.1, ymd.2), time: BrokenTime::from_since_midnight(tm as i64) };
                    setv(&clk, &mut d.alive, t[8]);
                    setv(&clk, &mut d.location_available, t[9]);
                    setv(&clk, &mut d.track_available, t[10]);
                    setv(&clk, &mut d.ground_speed_available, t[10]);
                    setv(&clk, &mut d.gps_altitude_available, t[10]);
                    setv(&clk, &mut d.time_available, t[11]);
                    d.gps.real = true;
                    if t[12] == "1" {
                        let c = d.clock;
                        d.flarm.status.available.update(c);
                    } else {
                        d.flarm.status.available.clear();
                    }
                }
                "replay" => {
                    let now = clk.now();
                    let d = b.set_replay_state();
                    d.location = geo(t[2], t[3]);
                    let tm = db(t[4]);
                    d.time = TimeStamp::new(tm);
                    d.date_time_utc =
                        BrokenDateTime { date: BrokenDate::new(ymd.0, ymd.1, ymd.2), time: BrokenTime::from_since_midnight(tm as i64) };
                    d.update_clock(now);
                    setv(&clk, &mut d.alive, t[1]);
                    setv(&clk, &mut d.time_available, t[5]);
                    setv(&clk, &mut d.location_available, t[6]);
                }
                "simloc" => {
                    let now = clk.now();
                    b.set_simulator_location(geo(t[1], t[2]), now)
                }
                "speed" => {
                    let now = clk.now();
                    b.set_speed(db(t[1]), now)
                }
                "track" => {
                    let now = clk.now();
                    b.set_track(Angle::native(db(t[1])), now)
                }
                "alt" => {
                    let now = clk.now();
                    b.set_altitude(db(t[1]), now)
                }
                "process" => {
                    let now = clk.now();
                    b.process_simulation(now)
                }
                "stopreplay" => {
                    let now = clk.now();
                    b.stop_replay(now)
                }
                "expire" => {
                    let now = clk.now();
                    b.expire_wall_clock(now)
                }
                "merge" => {
                    let now = clk.now();
                    b.merge(now)
                }
                "readbb" => {
                    let mut di = DerivedInfo::zeroed();
                    di.flight.flying = t[1] == "1";
                    b.read_blackboard(&di);
                }
                "lockget" => {
                    let now = clk.now();
                    let c = b.lock_get_device_data_update_clock(t[1].parse().unwrap(), now);
                    o += &format!("G {}{} {}{} | ", v(&c.alive), v(&c.location_available), hx(c.location.latitude.native_value()), frisch(&clk, &c));
                }
                "alt_uhr" => {
                    let i: usize = t[1].parse().unwrap();
                    let alt = TimeStamp::new(clk.nowc() - 40.0);
                    let x = match i {
                        0..=5 => b.set_real_state(i),
                        6 => b.set_simulator_state(),
                        7 => &mut b.real_data,
                        _ => b.set_replay_state(),
                    };
                    x.clock = alt;
                }
                "sim_alt" => {
                    let t0 = TimeStamp::new(clk.nowc() - 40.0);
                    b.set_simulator_state().location_available.update(t0);
                }
                "readset" => {
                    let mut s = ComputerSettings::zeroed();
                    s.average_eff_time = t[1].parse().unwrap();
                    s.wind.circling_wind = t[2] == "1";
                    b.read_computer_settings(&s);
                    o += &format!("CS {}{} | ", b.computer_settings.average_eff_time, u8::from(b.computer_settings.wind.circling_wind));
                }
                "lockset" => {
                    let c = b.real_state_device(t[2].parse().unwrap()).clone();
                    b.lock_set_device_data_schedule_merge(t[1].parse().unwrap(), &c);
                }
                "isflarm" => {
                    o += &format!("F {} | ", if b.is_flarm(t[1].parse().unwrap()) { "1" } else { "0" });
                }
                _ => {}
            }
            o += &format!(
                "m{} c{} {} {} {} {}",
                b.merge_triggers,
                if b.calculated_info.flight.flying { "1" } else { "0" },
                dumpinfo(&clk, "B", &b.gps_info.info),
                dumpinfo(&clk, "R", &b.real_data),
                dumpinfo(&clk, "S", &b.simulator_data),
                dumpinfo(&clk, "P", &b.replay_data)
            );
            o += " D";
            for i in 0..NUMDEV {
                let d = b.real_state_device(i);
                o += &format!(" {}{}", v(&d.alive), v(&d.location_available));
            }
            o += " ;\n";
        }
        let o = o.replace('\n', " ");
        writeln!(out, "{}", o).unwrap();
    }
}
