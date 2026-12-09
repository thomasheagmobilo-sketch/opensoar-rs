// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Plane/Plane.hpp, Plane/PlaneFileGlue.cpp (Profildatei lesen/schreiben) und Plane/PlaneGlue.cpp
//! (Übernahme aus dem Profil, Polar-Übernahme ohne Oberfläche).
//!
//! Platzierung: `computer` hält die Einstellungen, in die PlaneGlue::Synchronize schreibt
//! (ContestSettings, Plane-Kennung), und kennt GlidePolar; `profile_core` (Profildateien) hängt von
//! `computer` nicht ab, daher gibt es keinen Zyklus.

use std::path::Path;

use basis_core::polar::{
    PolarPoint, PolarShape,
    glue::{ProfileAccess, load_from_profile_or_default},
    parser::{format_polar_shape, parse_polar_shape},
};
use engine_contest::settings::ContestSettings;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use profile_core::cstr::c_str;
use profile_core::key_value_file::{KeyValueFileReader, kv_write};
use profile_core::line_reader::BufferedReader;
use profile_core::number_parser::{parse_double, parse_unsigned};
use profile_core::numeric_value::format_f;
use profile_core::profile_map::ProfileMap;
use profile_core::utf8::{crop_incomplete_utf8, validate_utf8_cstr};

/// Profilschlüssel (ProfileKeys; Schreibweise wie im Original, auch "AircraftRego" und "SafteySpeed").
pub mod keys {
    pub const POLAR: &[u8] = b"PolarInformation";
    pub const POLAR_ID: &[u8] = b"Polar";
    pub const AIRCRAFT_REG: &[u8] = b"AircraftReg";
    pub const COMPETITION_ID: &[u8] = b"AircraftRego";
    pub const AIRCRAFT_TYPE: &[u8] = b"AircraftType";
    pub const POLAR_NAME: &[u8] = b"PolarName";
    pub const SAFTEY_SPEED: &[u8] = b"SafteySpeed";
    pub const CREW_WEIGHT_TEMPLATE: &[u8] = b"CrewWeightTemplate";
    pub const BALLAST_SECS_TO_EMPTY: &[u8] = b"BallastSecsToEmpty";
    pub const HANDICAP: &[u8] = b"Handicap";
    pub const WEGLIDE_AIRCRAFT_TYPE: &[u8] = b"WeGlideAircraftType";
    /// PlaneGlue.cpp: Schlüssel als Zeichenkette im Quelltext
    pub const PLANE_PATH: &[u8] = b"PlanePath";
}

/// StaticString<N>::SetUTF8 = CopyUTF8: bei ungültigem UTF-8 unverändert und false; sonst auf N-1 Bytes
/// gekürzt, NUL gesetzt (Rest des Puffers bleibt), angeschnittene Zeichen entfernt.
fn set_utf8(dest: &mut [u8], src: &[u8]) -> bool {
    let src = c_str(src);
    if !validate_utf8_cstr(src) {
        return false;
    }
    let len = src.len().min(dest.len() - 1);
    dest[..len].copy_from_slice(&src[..len]);
    dest[len] = 0;
    crop_incomplete_utf8(dest);
    true
}

/// snprintf in einen Puffer der Größe `cap`: höchstens cap-1 Zeichen.
fn snprintf_cap(mut v: Vec<u8>, cap: usize) -> Vec<u8> {
    v.truncate(cap - 1);
    v
}

/// Plane/Plane.hpp
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub registration: [u8; 32],
    pub competition_id: [u8; 6],
    pub type_: [u8; 32],
    pub polar_name: [u8; 32],
    pub polar_shape: PolarShape,
    pub empty_mass: f64,
    /// unused entry for plane file compatibility
    pub dry_mass_obsolete: f64,
    pub max_ballast: f64,
    pub max_speed: f64,
    pub wing_area: f64,
    /// Time to drain full ballast (s)
    pub dump_time: u32,
    pub handicap: u32,
    pub weglide_glider_type: u32,
}

impl Plane {
    /// Wie ein auf 0 gesetzter Speicher (der Typ hat im Original keinen Konstruktor).
    pub fn zeroed() -> Self {
        Self {
            registration: [0; 32],
            competition_id: [0; 6],
            type_: [0; 32],
            polar_name: [0; 32],
            polar_shape: PolarShape::new([PolarPoint { v: 0.0, w: 0.0 }; 3], 0.0),
            empty_mass: 0.0,
            dry_mass_obsolete: 0.0,
            max_ballast: 0.0,
            max_speed: 0.0,
            wing_area: 0.0,
            dump_time: 0,
            handicap: 0,
            weglide_glider_type: 0,
        }
    }
}

impl Default for Plane {
    fn default() -> Self {
        Self::zeroed()
    }
}

fn read_double(string: &[u8], out: &mut f64) -> bool {
    let (tmp, end) = parse_double(c_str(string));
    if end == 0 {
        return false;
    }
    *out = tmp;
    true
}

fn read_unsigned(string: &[u8], out: &mut u32) -> bool {
    let (tmp, end) = parse_unsigned(c_str(string), 0);
    if end == 0 {
        return false;
    }
    *out = tmp;
    true
}

/// ReadPolar: ParsePolarShape; ungültige UTF-8-Folgen enden jede Zahl, daher reicht die verlustbehaftete Umwandlung.
fn read_polar(string: &[u8], plane: &mut Plane) -> bool {
    let s = String::from_utf8_lossy(c_str(string));
    parse_polar_shape(&mut plane.polar_shape, &s)
}

/// PlaneGlue::Read
pub fn read(plane: &mut Plane, reader: &mut KeyValueFileReader) -> bool {
    let mut has_registration = false;
    let mut has_competition_id = false;
    let mut has_type = false;
    let mut has_weglide_type = false;
    let mut has_polar_name = false;
    let mut has_polar = false;
    let mut has_reference_mass = false;
    let mut has_dry_mass = false;
    let mut has_empty_mass = false;
    let mut has_handicap = false;
    let mut has_max_ballast = false;
    let mut has_dump_time = false;
    let mut has_max_speed = false;
    let mut has_wing_area = false;

    while let Some(pair) = reader.read(b'=') {
        let key = c_str(&pair.key);
        let value = &pair.value;
        if !has_registration && key == b"Registration" {
            set_utf8(&mut plane.registration, value);
            has_registration = true;
        } else if !has_competition_id && key == b"CompetitionID" {
            set_utf8(&mut plane.competition_id, value);
            has_competition_id = true;
        } else if !has_type && key == b"Type" {
            set_utf8(&mut plane.type_, value);
            has_type = true;
        } else if !has_weglide_type && key == b"WeGlideAircraftType" {
            has_weglide_type = read_unsigned(value, &mut plane.weglide_glider_type);
        } else if !has_handicap && key == b"Handicap" {
            has_handicap = read_unsigned(value, &mut plane.handicap);
        } else if !has_polar_name && key == b"PolarName" {
            set_utf8(&mut plane.polar_name, value);
            has_polar_name = true;
        } else if !has_polar && key == b"PolarInformation" {
            has_polar = read_polar(value, plane);
        } else if !has_reference_mass && key == b"PolarReferenceMass" {
            has_reference_mass = read_double(value, &mut plane.polar_shape.reference_mass);
        } else if !has_dry_mass && key == b"PolarDryMass" {
            has_dry_mass = read_double(value, &mut plane.dry_mass_obsolete);
        } else if !has_empty_mass && key == b"PlaneEmptyMass" {
            has_empty_mass = read_double(value, &mut plane.empty_mass);
        } else if !has_max_ballast && key == b"MaxBallast" {
            has_max_ballast = read_double(value, &mut plane.max_ballast);
        } else if !has_dump_time && key == b"DumpTime" {
            has_dump_time = read_unsigned(value, &mut plane.dump_time);
        } else if !has_max_speed && key == b"MaxSpeed" {
            has_max_speed = read_double(value, &mut plane.max_speed);
        } else if !has_wing_area && key == b"WingArea" {
            has_wing_area = read_double(value, &mut plane.wing_area);
        }
    }

    if !has_polar || !has_reference_mass {
        return false;
    }

    if !has_registration {
        plane.registration[0] = 0;
    }
    if !has_competition_id {
        plane.competition_id[0] = 0;
    }
    if !has_type {
        plane.type_[0] = 0;
    }
    if !has_weglide_type {
        plane.weglide_glider_type = 0;
    }
    if !has_polar_name {
        plane.polar_name[0] = 0;
    }
    if !has_empty_mass && has_dry_mass {
        plane.empty_mass = plane.dry_mass_obsolete - 90.;
        has_empty_mass = true;
    }
    if !has_empty_mass {
        plane.empty_mass = plane.polar_shape.reference_mass;
    }
    if !has_handicap {
        plane.handicap = 100;
    }
    if !has_max_ballast {
        plane.max_ballast = 0.0;
    }
    if !has_dump_time {
        plane.dump_time = 0;
    }
    if !has_max_speed {
        plane.max_speed = 55.555;
    }
    if !has_wing_area {
        plane.wing_area = 0.0;
    }

    true
}

/// PlaneGlue::ReadFile: jeder Fehler (auch beim Öffnen) ergibt false.
pub fn read_file(plane: &mut Plane, path: &Path) -> bool {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(_) => return false,
    };
    let mut buffered = BufferedReader::new(&data);
    let mut kv = KeyValueFileReader::new(&mut buffered);
    read(plane, &mut kv)
}

/// PlaneGlue::Write: der Inhalt der Profildatei.
pub fn write(plane: &Plane) -> Vec<u8> {
    let mut out = Vec::new();
    kv_write(&mut out, b"Registration", &plane.registration);
    kv_write(&mut out, b"CompetitionID", &plane.competition_id);
    kv_write(&mut out, b"Type", &plane.type_);

    // StaticString<255> tmp: snprintf schneidet bei 254 Zeichen ab
    let tmp = snprintf_cap(format!("{}", plane.handicap).into_bytes(), 255);
    kv_write(&mut out, b"Handicap", &tmp);

    kv_write(&mut out, b"PolarName", &plane.polar_name);

    let tmp = snprintf_cap(format_polar_shape(&plane.polar_shape).into_bytes(), 255);
    kv_write(&mut out, b"PolarInformation", &tmp);

    let f = |v: f64| snprintf_cap(format_f(v), 255);
    kv_write(&mut out, b"PolarReferenceMass", &f(plane.polar_shape.reference_mass));
    // dry mass split into empty and crew masses; entry kept for backward compatibility
    kv_write(&mut out, b"PolarDryMass", &f(plane.dry_mass_obsolete));
    kv_write(&mut out, b"PlaneEmptyMass", &f(plane.empty_mass));
    kv_write(&mut out, b"MaxBallast", &f(plane.max_ballast));
    kv_write(&mut out, b"DumpTime", &f(plane.dump_time as f64));
    kv_write(&mut out, b"MaxSpeed", &f(plane.max_speed));
    kv_write(&mut out, b"WingArea", &f(plane.wing_area));
    let tmp = snprintf_cap(format!("{}", plane.weglide_glider_type).into_bytes(), 255);
    kv_write(&mut out, b"WeGlideAircraftType", &tmp);
    out
}

/// PlaneGlue::WriteFile: Fehler beim Schreiben werden zurückgegeben (im Original eine Ausnahme).
pub fn write_file(plane: &Plane, path: &Path) -> std::io::Result<()> {
    std::fs::write(path, write(plane))
}

/// ProfileAccess auf einer ProfileMap (Profile::Get/Exists mit den Schlüsseln der Polar).
struct MapAccess<'a, F: Fn()> {
    map: &'a ProfileMap,
    on_message: &'a F,
}

impl<F: Fn()> ProfileAccess for MapAccess<'_, F> {
    fn get_polar(&self) -> Option<String> {
        self.map.get(keys::POLAR).map(|s| String::from_utf8_lossy(c_str(s)).into_owned())
    }
    fn exists_polar(&self) -> bool {
        self.map.exists(keys::POLAR)
    }
    fn exists_polar_id(&self) -> bool {
        self.map.exists(keys::POLAR_ID)
    }
    fn show_message(&self, _text: &str, _caption: &str) {
        (self.on_message)();
    }
}

/// PlaneGlue::FromProfile. `on_message` wird je angezeigtem Warnfenster ("Polar has invalid coefficients")
/// einmal aufgerufen (die Oberfläche selbst gehört nicht zum Port).
pub fn from_profile<F: Fn()>(plane: &mut Plane, profile: &ProfileMap, on_message: &F) {
    if let Some(plane_path) = profile.get_path(keys::PLANE_PATH) {
        let p = String::from_utf8_lossy(&plane_path).into_owned();
        if read_file(plane, Path::new(&p)) {
            return;
        }
    }

    /* the following is just here to load a pre-6.7 profile */

    set_utf8(&mut plane.registration, profile.get_or(keys::AIRCRAFT_REG, Some(b"")).unwrap_or(b""));
    set_utf8(&mut plane.competition_id, profile.get_or(keys::COMPETITION_ID, Some(b"")).unwrap_or(b""));
    set_utf8(&mut plane.type_, profile.get_or(keys::AIRCRAFT_TYPE, Some(b"")).unwrap_or(b""));
    set_utf8(&mut plane.polar_name, profile.get_or(keys::POLAR_NAME, Some(b"")).unwrap_or(b""));

    let polar = load_from_profile_or_default(&MapAccess { map: profile, on_message });
    plane.polar_shape = polar.shape;
    plane.max_ballast = polar.max_ballast;
    plane.wing_area = polar.wing_area;

    if polar.v_no > 0.0 {
        plane.max_speed = polar.v_no;
    } else if let Some(v) = profile.get_double(keys::SAFTEY_SPEED) {
        plane.max_speed = v;
    } else {
        plane.max_speed = 0.0;
    }

    // for compatibility reasons, to be removed later
    if let Some(crew_mass) = profile.get_double(keys::CREW_WEIGHT_TEMPLATE) {
        plane.dry_mass_obsolete = plane.empty_mass + crew_mass;
    }

    plane.dump_time = profile.get_unsigned(keys::BALLAST_SECS_TO_EMPTY).unwrap_or(120);
    plane.handicap = profile.get_unsigned(keys::HANDICAP).unwrap_or(100);
    plane.weglide_glider_type = profile.get_unsigned(keys::WEGLIDE_AIRCRAFT_TYPE).unwrap_or(0);
}

/// std::clamp(v, lo, hi) wie in libc++/libstdc++ (ohne die assert-Prüfung lo <= hi, die im Release entfällt).
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if hi < v {
        hi
    } else {
        v
    }
}

/// PlaneGlue::Synchronize. `settings_plane` ist `settings.plane` aus ComputerSettings (ein Plane);
/// die übrigen Felder von `contest` und `gp` bleiben wie im Original unberührt.
pub fn synchronize(plane: &Plane, contest: &mut ContestSettings, settings_plane: &mut Plane, gp: &mut GlidePolar) {
    contest.handicap = plane.handicap;

    let pc = plane.polar_shape.calculate_coefficients();
    if !pc.is_valid() {
        return;
    }

    gp.set_coefficients(pc, false);

    // Glider empty weight
    gp.set_reference_mass(plane.polar_shape.reference_mass, false);
    gp.set_empty_mass(plane.empty_mass, false);

    // Ballast weight
    gp.set_ballast_ratio(plane.max_ballast / plane.polar_shape.reference_mass);

    gp.set_wing_area(plane.wing_area);

    // assure the polar is not invalid (because of VMin > VMax)
    gp.set_v_max(75.0, false);

    gp.update();

    // set VMax from settings but assure the range [VMin, VMax] is reasonable
    if plane.max_speed > 0.0 {
        let v_max = clamp(plane.max_speed, gp.get_v_min() + 10.0, 75.0);
        gp.set_v_max(v_max, true);
    }

    settings_plane.competition_id = plane.competition_id;
    settings_plane.registration = plane.registration;
    settings_plane.type_ = plane.type_;
    settings_plane.weglide_glider_type = plane.weglide_glider_type;
}
