// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch Polarendatei, Flugzeugdatei und Profil, danach wird mit der Polare gerechnet.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use basis_core::polar::{glue_get_default, load_from_lines, save_to_string};
use computer::plane::{self, Plane};
use engine_contest::settings::ContestSettings;
use engine_glide::glide_solvers::glide_polar::GlidePolar;
use engine_glide::glide_solvers::glide_settings::GlideSettings;
use engine_glide::glide_solvers::glide_state::GlideState;
use engine_glide::glide_solvers::mac_cready::MacCready;
use geo_core::{GeoVector, SpeedVector};
use math_core::Angle;
use profile_core::key_value_file::{kv_write, KeyValueFileReader};
use profile_core::line_reader::BufferedReader;
use profile_core::profile_map::ProfileMap;

fn rechne(gp: &mut GlidePolar) {
    for mc in [0.0, 1.0, 5.0] {
        gp.set_mc(mc);
        let _ = gp.speed_to_fly(-1.0, 3.0);
        let _ = gp.get_best_glide_ratio_speed(5.0);
        let _ = gp.get_risk_mc(0.5, 0.3);
        let _ = gp.sink_rate(40.0);
        for (entfernung, hoehe) in [(0.0, 100.0), (30000.0, 2000.0), (30000.0, -500.0)] {
            let t = GlideState::new(
                GeoVector::new(entfernung, Angle::degrees(45.0)),
                300.0,
                hoehe,
                SpeedVector::new(Angle::degrees(270.0), 8.0),
            );
            let _ = MacCready::new_with_settings(&GlideSettings::new(), gp).solve(&t);
        }
    }
}

fn polare(d: &[u8]) -> bool {
    let text = String::from_utf8_lossy(d);
    let zeilen: Vec<&str> = text.lines().collect();
    let mut p = glue_get_default();
    if !load_from_lines(&mut p, &zeilen) {
        return false;
    }
    let _ = save_to_string(&p);
    let k = p.calculate_coefficients();
    if k.is_valid() {
        let mut gp = GlidePolar::new(1.0, 1.0, 1.0);
        gp.set_coefficients(k, true);
        rechne(&mut gp);
    }
    true
}

fn benutze_flugzeug(p: &Plane) {
    let mut contest = ContestSettings::default();
    let mut gp = GlidePolar::new(1.0, 1.0, 1.0);
    let mut ziel = Plane::zeroed();
    plane::synchronize(p, &mut contest, &mut ziel, &mut gp);
    let _ = plane::write(p);
    if gp.is_valid() {
        gp.set_ballast(0.5);
        gp.set_bugs(0.9);
        rechne(&mut gp);
    }
}

fn flugzeug(d: &[u8]) -> bool {
    let mut p = Plane::zeroed();
    let mut br = BufferedReader::new(d);
    if !plane::read(&mut p, &mut KeyValueFileReader::new(&mut br)) {
        return false;
    }
    benutze_flugzeug(&p);
    true
}

fn profil(d: &[u8]) -> bool {
    let mut map = ProfileMap::new();
    let mut br = BufferedReader::new(d);
    let mut kv = KeyValueFileReader::new(&mut br);
    while let Some(paar) = kv.read(b'=') {
        map.set(&paar.key, &paar.value);
    }
    let schluessel: Vec<Vec<u8>> = map.iter().map(|(k, _)| k.clone()).collect();
    let mut aus = Vec::new();
    for k in &schluessel {
        let _ = (map.get_int(k), map.get_short(k), map.get_bool(k), map.get_unsigned(k));
        let _ = (map.get_u16(k), map.get_u8(k), map.get_double(k), map.get_geo_point(k));
        let _ = (map.get_path(k), map.get_path_base(k), map.get_path_is_equal(k, Some(b"a")));
        let mut kurz = [0u8; 8];
        let _ = map.get_buf(k, &mut kurz);
        if let Some(v) = map.get(k) {
            kv_write(&mut aus, k, v);
        }
    }
    let mut p = Plane::zeroed();
    plane::from_profile(&mut p, &map, &|| {});
    benutze_flugzeug(&p);
    !schluessel.is_empty()
}

const POLARE: &[u8] = b"*LS4\r\n361, 121, 70, -0.55, 110, -0.87, 175, -2.23, 10.5, 270\r\n";
const FLUGZEUG: &[u8] = b"Registration=\"D-1234\"\r\nCompetitionID=\"AB\"\r\nType=\"LS4\"\r\nHandicap=\"102\"\r\n\
PolarName=\"LS4\"\r\nPolarInformation=\"70.000,-0.550,110.000,-0.870,175.000,-2.230\"\r\nPolarReferenceMass=\"361\"\r\n\
PolarDryMass=\"361\"\r\nPolarMaxBallast=\"121\"\r\nPlaneEmptyMass=\"250\"\r\nPolarDumpTime=\"180\"\r\nPolarMaxSpeed=\"55\"\r\nWingArea=\"10.5\"\r\n";
const PROFIL: &[u8] = b"PolarInformation=\"70.000,-0.550,110.000,-0.870,175.000,-2.230\"\r\nPolarReferenceMass=\"361\"\r\n\
PolarMaxBallast=\"121\"\r\nPlaneEmptyMass=\"250\"\r\nPolarDumpTime=\"180\"\r\nPolarMaxSpeed=\"55\"\r\nWingArea=\"10.5\"\r\n\
HomeLocation=\"10.5 50.25\"\r\nMapFile=\"%LOCAL_PATH%\\\\a.xcm\"\r\nSoundVolume=\"80\"\r\n";

const WOERTER: &[&str] = &[
    ",", "=", "\"", "\r\n", " ", "*", "0", "-0", "1e999", "nan", "-inf", "70", "PolarInformation=", "PlaneEmptyMass=",
    "PolarReferenceMass=", "PolarMaxBallast=", "WingArea=", "PolarDumpTime=", "Handicap=", "%LOCAL_PATH%",
];

#[test]
fn w31_polare() {
    mutator::fuzz("polare", polare, &[POLARE], WOERTER, 1500, 10);
}

#[test]
fn w31_flugzeug() {
    mutator::fuzz("flugzeug", flugzeug, &[FLUGZEUG], WOERTER, 1500, 10);
}

#[test]
fn w31_profil() {
    mutator::fuzz("profil", profil, &[PROFIL], WOERTER, 1500, 10);
}
