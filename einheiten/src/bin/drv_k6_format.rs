// k6: Rust-Treiber zu vergleich/drv_k6_format.cpp (src/Formatter vollstaendig). Protokoll siehe C++-Treiber.
use basis_core::time::{BrokenDate, BrokenDateTime, BrokenTime, RoughTimeDelta, TimeStamp};
use basis_core::units::units as un;
use basis_core::{AltitudeReference, AtmosphericPressure, Unit, UnitSetting};
use einheiten::{airspace_fmt as af, angle_fmt as an, byte_size, geo_point as gp, glide_ratio, hex_color, igc_filename as igc, local_time as lt};
use einheiten::{nmea_fmt as nf, time_fmt as tf, units_fmt as uf, user_units as uu};
use engine_airspace::{AbstractAirspace, AirspaceAltitude, AirspaceClass};
use geo_core::{CoordinateFormat, GeoPoint};
use math_core::Angle;
use nmea::info::NmeaInfo;
use std::io::{BufRead, Write};

fn d(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn hx(s: &[u8]) -> String {
    let n = s.iter().position(|&b| b == 0).unwrap_or(s.len());
    if n == 0 {
        "-".to_string()
    } else {
        s[..n].iter().map(|b| format!("{:02x}", b)).collect()
    }
}
fn hxo(s: Option<&str>) -> String {
    match s {
        Some(s) => hx(s.as_bytes()),
        None => "-".to_string(),
    }
}
fn un_h(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}
fn cf(i: i64) -> CoordinateFormat {
    match i {
        0 => CoordinateFormat::DDMMSS,
        1 => CoordinateFormat::DDMMSS_S,
        2 => CoordinateFormat::DDMM_MMM,
        3 => CoordinateFormat::DD_DDDDD,
        _ => CoordinateFormat::UTM,
    }
}
struct T<'a> {
    it: std::str::SplitWhitespace<'a>,
}
impl<'a> T<'a> {
    fn s(&mut self) -> &'a str {
        self.it.next().unwrap()
    }
    fn l(&mut self) -> i64 {
        self.s().parse::<i64>().unwrap()
    }
    fn d(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(self.s(), 16).unwrap())
    }
    fn b(&mut self) -> bool {
        self.l() != 0
    }
    fn u(&mut self) -> Unit {
        Unit::from_u8(self.l() as u8)
    }
    fn bytes(&mut self) -> Vec<u8> {
        un_h(self.s())
    }
    fn alt(&mut self) -> AirspaceAltitude {
        let altitude = self.d();
        let flight_level = self.d();
        let altitude_above_terrain = self.d();
        let reference = match self.l() {
            0 => AltitudeReference::AGL,
            1 => AltitudeReference::MSL,
            _ => AltitudeReference::STD,
        };
        AirspaceAltitude { altitude, flight_level, altitude_above_terrain, reference }
    }
    fn bdt(&mut self) -> BrokenDateTime {
        let (y, mo, da, h, mi, s) = (self.l() as u32, self.l() as u32, self.l() as u32, self.l() as u32, self.l() as u32, self.l() as u32);
        BrokenDateTime::from_date_time(BrokenDate::new(y, mo, da), BrokenTime::new(h, mi, s))
    }
}
fn mk(c: u8, t: u8, b: AirspaceAltitude, tp: AirspaceAltitude) -> AbstractAirspace {
    let mut a = AbstractAirspace::new_circle(GeoPoint::new(Angle::degrees(0.0), Angle::degrees(0.0)), 1000.0);
    a.set_properties(String::new(), AirspaceClass::from_u8(c).unwrap(), AirspaceClass::from_u8(t).unwrap(), b, tp);
    a
}
fn pu(v: (Vec<u8>, Unit)) -> String {
    format!("{} {}", hx(&v.0), v.1 as u8)
}
fn geo(ok: bool, buf: &[u8]) -> String {
    format!("{} {}", ok as i32, hx(buf))
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut t = T { it: line.split_whitespace() };
        let c = match t.it.next() {
            Some(c) => c,
            None => continue,
        };
        let mut buf = vec![0u8; 2048];
        let r: String = match c {
            "fa" => { let (u, v, i) = (t.u(), t.d(), t.b()); hx(&uf::format_altitude(v, u, i)) }
            "fm" => { let (u, v, i) = (t.u(), t.d(), t.b()); hx(&uf::format_mass(v, u, i)) }
            "fw" => { let (u, v, i) = (t.u(), t.d(), t.b()); hx(&uf::format_wing_loading(v, u, i)) }
            "fra" => { let (u, v, i) = (t.u(), t.d(), t.b()); hx(&uf::format_relative_altitude(v, u, i)) }
            "fd" => { let (u, v, i, p) = (t.u(), t.d(), t.b(), t.l() as i32); hx(&uf::format_distance(v, u, i, p)) }
            "fsd" => { let (u, v, i, p) = (t.u(), t.d(), t.b(), t.l() as i32); pu(uf::format_small_distance(v, u, i, p)) }
            "fds" => { let (u, v, i, s, p) = (t.u(), t.d(), t.b(), t.d(), t.d()); pu(uf::format_distance_smart(v, u, i, s, p)) }
            "fs" => { let (u, v, i, p) = (t.u(), t.d(), t.b(), t.b()); hx(&uf::format_speed(v, u, i, p)) }
            "gvf" => { let (u, i, s) = (t.u(), t.b(), t.b()); hxo(Some(uf::get_vertical_speed_format(u, i, s))) }
            "gvs" => { let u = t.u(); d(uf::get_vertical_speed_step(u)) }
            "fv" => { let (u, v, i, s) = (t.u(), t.d(), t.b(), t.b()); hx(&uf::format_vertical_speed(v, u, i, s)) }
            "ft" => { let (u, v, i) = (t.u(), t.d(), t.b()); hx(&uf::format_temperature(v, u, i)) }
            "fp" => { let (u, v, i) = (t.u(), t.d(), t.b()); hx(&uf::format_pressure(AtmosphericPressure::hecto_pascal(v), u, i)) }
            "gpf" => { let (u, i) = (t.u(), t.b()); hxo(Some(uf::get_pressure_format(u, i))) }
            "gps" => { let u = t.u(); d(uf::get_pressure_step(u)) }
            "ucfg" => {
                let a: Vec<Unit> = (0..11).map(|_| t.u()).collect();
                un::set_config(UnitSetting::new(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10]));
                "ok".to_string()
            }
            "ufa" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_user_altitude(v, i)) }
            "ufaa" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_alternate_user_altitude(v, i)) }
            "ufra" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_relative_user_altitude(v, i)) }
            "ufw" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_user_wing_loading(v, i)) }
            "ufm" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_user_mass(v, i)) }
            "ufd" => { let (v, i, p) = (t.d(), t.b(), t.l() as i32); hx(&uu::format_user_distance(v, i, p)) }
            "ufsd" => { let (v, i, p) = (t.d(), t.b(), t.l() as i32); pu(uu::format_small_user_distance(v, i, p)) }
            "ufds" => { let (v, i, s, p) = (t.d(), t.b(), t.d(), t.d()); let r = uu::format_user_distance_smart_unit(v, i, s, p); assert_eq!(r.0, uu::format_user_distance_smart(v, i, s, p)); pu(r) }
            "ufms" => { let (v, i) = (t.d(), t.b()); pu(uu::format_user_map_scale(v, i)) }
            "ufs" => { let (v, i, p) = (t.d(), t.b(), t.b()); hx(&uu::format_user_speed(v, i, p)) }
            "ufws" => { let (v, i, p) = (t.d(), t.b(), t.b()); hx(&uu::format_user_wind_speed(v, i, p)) }
            "ufts" => { let (v, i, p) = (t.d(), t.b(), t.b()); hx(&uu::format_user_task_speed(v, i, p)) }
            "ugvf" => { let (i, s) = (t.b(), t.b()); hxo(Some(uu::get_user_vertical_speed_format(i, s))) }
            "ugvs" => d(uu::get_user_vertical_speed_step()),
            "ufv" => { let (v, i, s) = (t.d(), t.b(), t.b()); hx(&uu::format_user_vertical_speed(v, i, s)) }
            "uft" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_user_temperature(v, i)) }
            "ufp" => { let (v, i) = (t.d(), t.b()); hx(&uu::format_user_pressure(AtmosphericPressure::hecto_pascal(v), i)) }
            "ugpf" => { let i = t.b(); hxo(Some(uu::get_user_pressure_format(i))) }
            "ugps" => d(uu::get_user_pressure_step()),
            "bd" => { let (sz, v, s, nul) = (t.l() as usize, t.l() as u32, t.bytes(), t.b()); hx(&an::format_bearing_degrees(sz, v, if nul { None } else { Some(&s) })) }
            "bg" => { let (sz, a, s, nul) = (t.l() as usize, Angle::degrees(t.d()), t.bytes(), t.b()); hx(&an::format_bearing(sz, a, if nul { None } else { Some(&s) })) }
            "ad" => { let (sz, a) = (t.l() as usize, Angle::degrees(t.d())); hx(&an::format_angle_delta(sz, a)) }
            "vad" => { let (sz, a) = (t.l() as usize, Angle::degrees(t.d())); hx(&an::format_vertical_angle_delta(sz, a)) }
            "bs" => {
                let sz = t.l() as usize;
                let n: u64 = String::from_utf8(t.bytes()).unwrap().parse().unwrap_or(u64::MAX);
                let simple = t.b();
                hx(&byte_size::format_byte_size(sz, n, simple))
            }
            "gr" => { let (sz, v) = (t.l() as usize, t.d()); hx(&glide_ratio::format_glide_ratio(sz, v)) }
            "hc" => { let (sz, r, g, b) = (t.l() as usize, t.l() as u8, t.l() as u8, t.l() as u8); hx(&hex_color::format_hex_color(sz, (r, g, b))) }
            "ph" => {
                let s = t.bytes();
                match hex_color::parse_hex_color(&s) {
                    Some((r, g, b)) => format!("1 {} {} {}", r, g, b),
                    None => "0".to_string(),
                }
            }
            "igc" => {
                let (y, m, da, man, id, f) = (t.l() as u32, t.l() as u32, t.l() as u32, t.l() as u8, t.bytes(), t.l() as u32);
                hx(&igc::format_igc_filename(&BrokenDate::new(y, m, da), man, &id, f))
            }
            "igcl" => {
                let (y, m, da, man, id, f) = (t.l() as u32, t.l() as u32, t.l() as u32, t.bytes(), t.bytes(), t.l() as u32);
                hx(&igc::format_igc_filename_long(&BrokenDate::new(y, m, da), &man, &id, f))
            }
            "lt" => { let (v, off) = (t.d(), t.l() as i32); hx(&lt::format_local_time_hhmm(TimeStamp::new(v), RoughTimeDelta::from_minutes(off))) }
            "isod" => { let (y, m, da) = (t.l() as u32, t.l() as u32, t.l() as u32); hx(&tf::format_iso8601_date(&BrokenDate::new(y, m, da))) }
            "isodt" => { let v = t.bdt(); hx(&tf::format_iso8601_date_time(&v)) }
            "isot" => { let v = t.l(); hx(&tf::format_iso8601_time_t(v)) }
            "ftm" => { let v = t.d(); hx(&tf::format_time(v)) }
            "ftl" => { let v = t.d(); hx(&tf::format_time_long(v)) }
            "fsh" => { let v = t.l(); hx(&tf::format_signed_time_hhmm(v)) }
            "ft2" => { let v = t.l(); let (a, b) = tf::format_time_two_lines(v); format!("{} {}", hx(&a), hx(&b)) }
            "fts" => { let (v, mt, sep) = (t.l(), t.l() as u32, t.bytes()); hx(&tf::format_timespan_smart(v, mt, &sep)) }
            "lon" => { let (sz, f, a) = (t.l() as usize, t.l(), Angle::degrees(t.d())); let ok = gp::format_longitude(a, &mut buf, sz, cf(f)); geo(ok, &buf) }
            "lat" => { let (sz, f, a) = (t.l() as usize, t.l(), Angle::degrees(t.d())); let ok = gp::format_latitude(a, &mut buf, sz, cf(f)); geo(ok, &buf) }
            "gp" => {
                let (sz, f, sep, lo, la) = (t.l() as usize, t.l(), t.l() as u8, t.d(), t.d());
                let ok = gp::format_geo_point(GeoPoint::new(Angle::degrees(lo), Angle::degrees(la)), &mut buf, sz, cf(f), sep);
                geo(ok, &buf)
            }
            "ucf" => { gp::set_user_coordinate_format(cf(t.l())); "ok".to_string() }
            "ulon" => { let (sz, a) = (t.l() as usize, Angle::degrees(t.d())); let ok = gp::format_user_longitude(a, &mut buf, sz); geo(ok, &buf) }
            "ulat" => { let (sz, a) = (t.l() as usize, Angle::degrees(t.d())); let ok = gp::format_user_latitude(a, &mut buf, sz); geo(ok, &buf) }
            "ugp" => {
                let (sz, sep, lo, la) = (t.l() as usize, t.l() as u8, t.d(), t.d());
                let ok = gp::format_user_geo_point(GeoPoint::new(Angle::degrees(lo), Angle::degrees(la)), &mut buf, sz, sep);
                geo(ok, &buf)
            }
            "nl" => hx(&nf::format_latitude(Angle::degrees(t.d()))),
            "nlo" => hx(&nf::format_longitude(Angle::degrees(t.d()))),
            "nv" => hx(&nf::format_variation(Angle::degrees(t.d()))),
            "nt" => { let v = t.bdt(); hx(&nf::format_time(&v)) }
            "nd" => { let v = t.bdt(); hx(&nf::format_date(&v)) }
            "nmea" => {
                let mut info = NmeaInfo::zeroed();
                info.reset();
                info.clock = TimeStamp::new(1.25);
                let (ta, la) = (t.b(), t.b());
                let (lo, lt_, gs, tr, var) = (t.d(), t.d(), t.d(), t.d(), t.d());
                let va = t.b();
                info.date_time_utc = t.bdt();
                let fq = t.l();
                let su = t.l();
                let sua = t.b();
                let ids: Vec<i64> = (0..12).map(|_| t.l()).collect();
                let ida = t.b();
                let (hd, pd, vd, ga) = (t.d(), t.d(), t.d(), t.d());
                let gaa = t.b();
                let ba = t.d();
                let baa = t.b();
                let sz = t.l() as usize;
                let now = info.clock;
                if ta { info.time_available.update(now); }
                if la { info.location_available.update(now); }
                info.location = GeoPoint::new(Angle::degrees(lo), Angle::degrees(lt_));
                info.ground_speed = gs;
                info.track = Angle::degrees(tr);
                info.variation = Angle::degrees(var);
                if va { info.variation_available.update(now); }
                info.gps.fix_quality = fq as u8;
                info.gps.satellites_used = su as i32;
                if sua { info.gps.satellites_used_available.update(now); }
                for (d, s) in info.gps.satellite_ids.iter_mut().zip(ids.iter()) { *d = *s as i32; }
                if ida { info.gps.satellite_ids_available.update(now); }
                info.gps.hdop = hd;
                info.gps.pdop = pd;
                info.gps.vdop = vd;
                info.gps_altitude = ga;
                if gaa { info.gps_altitude_available.update(now); }
                info.baro_altitude = ba;
                if baa { info.baro_altitude_available.update(now); }
                format!("{} {} {} {}", hx(&nf::format_gprmc(sz, &info)), hx(&nf::format_gpgga(sz, &info)), hx(&nf::format_gpgsa(sz, &info)), hx(&nf::format_pgrmz(sz, &info)))
            }
            "ac" => {
                let k = t.l() as u8;
                match AirspaceClass::from_u8(k) {
                    Some(cl) => format!("{} {}", hxo(af::get_class(cl)), hxo(af::get_class_short(cl))),
                    None => "- -".to_string(),
                }
            }
            "aco" => {
                let (cl, ty) = (t.l() as u8, t.l() as u8);
                let z = AirspaceAltitude { altitude: 0.0, flight_level: 0.0, altitude_above_terrain: 0.0, reference: AltitudeReference::MSL };
                let a = mk(cl, ty, z, z);
                format!("{} {} {} {}", hxo(af::get_class_of(&a)), hxo(af::get_class_short_of(&a)), hxo(af::get_type_of(&a)), hxo(af::get_class_or_type_of(&a)))
            }
            "aal" => { let a = t.alt(); hx(&af::format_altitude(&a)) }
            "aas" => { let a = t.alt(); let i = t.b(); hx(&af::format_altitude_short(&a, i)) }
            _ => "?".to_string(),
        };
        writeln!(out, "{}", r).unwrap();
    }
}
