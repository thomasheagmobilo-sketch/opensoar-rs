// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch den Luftraumleser (OpenAir, TNP), danach Abfragen und Warnungen.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use basis_core::TimeStamp;
use engine_airspace::airspaces::Airspaces;
use engine_airspace::warning_config::AirspaceWarningConfig;
use engine_airspace::warning_manager::AirspaceWarningManager;
use engine_airspace::AirspaceActivity;
use engine_glide::{AircraftState, GlidePolar};
use engine_task::TaskStats;
use geo_core::GeoPoint;
use luftraumleser::airspace_parser::{parse_airspace_file_collect, ParsedAirspace};
use math_core::Angle;
use profile_core::line_reader::BufferedReader;

fn zustand(ort: GeoPoint, zeit: f64, hoehe: f64) -> AircraftState {
    let mut s = AircraftState::blank();
    s.location = ort;
    s.time = TimeStamp { value: zeit };
    s.altitude = hoehe;
    s.altitude_agl = hoehe - 100.0;
    s.ground_speed = 30.0;
    s.true_airspeed = 30.0;
    s.track = Angle::degrees(90.0);
    s.flying = true;
    s
}

fn luft(d: &[u8]) -> bool {
    let mut raeume = Airspaces::new();
    let mut gesammelt: Vec<ParsedAirspace> = Vec::new();
    let _ = parse_airspace_file_collect(&mut raeume, &mut BufferedReader::new(d), &mut gesammelt);
    raeume.optimise();
    if raeume.is_empty() {
        return false;
    }
    raeume.set_activity(AirspaceActivity::default());
    raeume.set_flight_levels(basis_core::atmosphere::pressure::AtmosphericPressure::standard());
    let mut config = AirspaceWarningConfig::default();
    config.set_defaults();
    let polare = GlidePolar::new(1.0, 1.0, 1.0);
    let stats = TaskStats::default();
    let mut orte: Vec<GeoPoint> = raeume.query_all().iter().take(8).map(|a| a.get_airspace().borrow().get_reference_location()).collect();
    orte.push(GeoPoint::new(Angle::degrees(10.0), Angle::degrees(50.0)));
    orte.retain(GeoPoint::is_valid);
    let mut wm = AirspaceWarningManager::new(&config, &raeume);
    let mut zeit = 100.0;
    for (i, o) in orte.iter().enumerate() {
        let mut b = *o;
        b.longitude += Angle::degrees(0.05);
        let _ = raeume.query_within_range(o, 20000.0);
        let _ = raeume.query_intersecting(o, &b);
        let _ = raeume.query_inside(o);
        for h in [200.0, 1500.0, 6000.0] {
            zeit += 1.0;
            let s = zustand(*o, zeit, h);
            let _ = raeume.query_inside_aircraft(&s);
            if i == 0 && h < 1000.0 {
                wm.reset(&s);
            }
            wm.update(&s, &polare, &stats, i % 2 == 0, 1);
        }
        for a in raeume.query_all().iter().take(4) {
            let p = *raeume.get_projection();
            let a = a.get_airspace();
            let mut a = a.borrow_mut();
            let _ = a.closest_point(&b, &p);
            let _ = a.intersects(o, &b, &p);
            let _ = a.get_center();
            let _ = a.get_geo_bounds();
            let _ = a.get_clearance(&p);
        }
        wm.acknowledge_all();
    }
    true
}

const OPENAIR: &[u8] = b"* Kommentar\r\n\
AC D\r\nAN CTR A 123.500\r\nAL GND\r\nAH 2500ft AGL\r\nDP 50:00:00 N 010:00:00 E\r\nDP 50:10:00 N 010:00:00 E\r\n\
DP 50:10:00 N 010:10:00 E\r\nDP 50:00:00 N 010:00:00 E\r\n\r\n\
AC R\r\nAY TMZ\r\nAI x1\r\nAF 118.005\r\nAG Info\r\nAX 7000\r\nAA NOTAM\r\nAN R1\r\nAL 3500 MSL\r\nAH FL95\r\nV X=50:20:00 N 010:20:00 E\r\nDC 5\r\n\r\n\
AC C\r\nAN BOGEN\r\nAL 1000m\r\nAH UNL\r\nV D=+\r\nV X=50:30:00 N 010:30:00 E\r\nDA 10,10,180\r\nV D=-\r\nDB 50:35:00 N 010:30:00 E, 50:30:00 N 010:37:46 E\r\nV W=5\r\nV Z=2\r\nSP 0,1,0,0,0\r\n";

const TNP: &[u8] = b"INCLUDE=YES\r\nTITLE=CTA\r\nTYPE=CTA/CTR\r\nTOPS=FL65\r\nBASE=2000ALT\r\nCLASS=D\r\n\
POINT=N500000 E0100000\r\nCLOCKWISE RADIUS=5.0 CENTRE=N500500 E0100500 TO=N501000 E0101000\r\n\
POINT=N501000 E0100000\r\nANTI-CLOCKWISE RADIUS=5.0 CENTRE=N500500 E0100000 TO=N500000 E0100000\r\n\
TITLE=KREIS\r\nBASE=SFC\r\nTOPS=3000AGL\r\nCIRCLE RADIUS=3.5 CENTRE=N502000 E0102000\r\nRADIO=123.500\r\nTYPE=OTHER\r\nCLASS=E\r\nACTIVE=WEEKEND\r\n#\r\nEND\r\n";

#[test]
fn w31_openair() {
    let w = [
        "AC ", "AN ", "AL ", "AH ", "AY ", "AF ", "AI ", "AX ", "DP ", "DC ", "DA ", "DB ", "V X=", "V D=-", "V W=",
        "SP ", "SB ", "AT ", "FL", "GND", "SFC", "UNL", "ft", "m", "AGL", "MSL", "NOTAM", " N ", " S ", " W ", " E ",
        ":", ".", ",", "\r\n", "\r\n\r\n", "50:00:00 N 010:00:00 E",
    ];
    mutator::fuzz("openair", luft, &[OPENAIR], &w, 2500, 30);
}

#[test]
fn w31_tnp() {
    let w = [
        "INCLUDE=NO", "EXCLUDE", "TITLE=", "TYPE=", "CLASS=", "TOPS=", "BASE=", "POINT=", "CIRCLE ", "CLOCKWISE ",
        "ANTI-CLOCKWISE ", "RADIUS=", "CENTRE=", "TO=", "RADIO=", "ACTIVE=", "N500000 E0100000", "FL", "ALT", "AGL",
        "SFC", "UNL", "#", "END", "\r\n",
    ];
    mutator::fuzz("tnp", luft, &[TNP], &w, 2500, 30);
}

/// Minimalfaelle: der Nullstellensucher der Luftraumwarnung bekam einen leeren Suchbereich (Assert, im Original-Release aus).
#[test]
fn w31_leerer_suchbereich() {
    luft(b"AC R\nAL 3\nAH FL1616\nVX=0N0E\nDC5");
    luft(b"TYPE=C\nTOPS=FL3276\nBASE=\nPOINT=N500000E100000\nANTI-CLOCKWISE  CENTRE=N500500E100000 TO=N5E1");
}
