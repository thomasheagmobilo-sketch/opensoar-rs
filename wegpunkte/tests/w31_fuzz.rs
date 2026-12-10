// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch die Wegpunktleser und die Wegpunktdetails, danach Abfragen und Zurueckschreiben.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use engine_trace_wp::waypoint::{WaypointOrigin, WaypointPtr, Waypoints};
use geo_core::GeoPoint;
use math_core::Angle;
use wegpunkte::buffered_reader::BufferedReader;
use wegpunkte::factory::WaypointFactory;
use wegpunkte::reader::{determine_waypoint_file_type, read_waypoint_file, WaypointFileType};

fn benutze(w: &mut Waypoints) -> bool {
    w.optimise();
    if w.is_empty() {
        return false;
    }
    let mitte = GeoPoint::new(Angle::degrees(10.0), Angle::degrees(50.0));
    let mut alle: Vec<WaypointPtr> = Vec::new();
    w.visit_name_prefix("", |p| alle.push(p.clone()));
    for p in alle.iter().take(6) {
        let p = p.0.borrow().clone();
        let _ = w.get_nearest(&p.location, 5000.0);
        let _ = w.get_nearest_landable(&p.location, 1.0e7);
        let _ = w.lookup_location(&p.location, 100.0);
        let _ = w.lookup_name(&p.name);
        let _ = w.lookup_id(p.id);
    }
    let _ = w.find_home();
    let _ = w.suggest_name_prefix("A", 20);
    w.visit_within_range(&mitte, 100000.0, |_| {});
    true
}

fn lies(typ: WaypointFileType, d: &[u8]) -> bool {
    let mut w = Waypoints::new();
    let f = WaypointFactory::new(WaypointOrigin::None, None);
    let _ = read_waypoint_file(&mut BufferedReader::new(&mut wegpunkte::buffered_reader::SliceSource::new(d)), typ, &mut w, f);
    benutze(&mut w)
}

fn cup(d: &[u8]) -> bool {
    lies(WaypointFileType::SeeYou, d)
}
fn winpilot(d: &[u8]) -> bool {
    lies(WaypointFileType::WinPilot, d)
}
fn zander(d: &[u8]) -> bool {
    lies(WaypointFileType::Zander, d)
}
fn fs(d: &[u8]) -> bool {
    lies(WaypointFileType::Fs, d)
}
fn ozi(d: &[u8]) -> bool {
    lies(WaypointFileType::OziExplorer, d)
}
fn compegps(d: &[u8]) -> bool {
    lies(WaypointFileType::CompeGps, d)
}
fn wpt(d: &[u8]) -> bool {
    lies(determine_waypoint_file_type(b"a.wpt", || Some(d[..d.len().min(4096)].to_vec())), d)
}

/// Wegpunktdetails auf zwei geladene Wegpunkte anwenden.
fn details(d: &[u8]) -> bool {
    let mut w = Waypoints::new();
    let f = WaypointFactory::new(WaypointOrigin::None, None);
    let _ = read_waypoint_file(
        &mut BufferedReader::new(&mut wegpunkte::buffered_reader::SliceSource::new(CUP)),
        WaypointFileType::SeeYou,
        &mut w,
        f,
    );
    w.optimise();
    let mut quelle = wegpunkte::buffered_reader::SliceSource::new(d);
    let _ = wegpunkte::details::read_file(&mut BufferedReader::new(&mut quelle), &mut w);
    w.optimise();
    let mut belegt = false;
    w.visit_name_prefix("", |p| belegt |= !p.0.borrow().details.is_empty());
    benutze(&mut w) && belegt
}

const DETAILS: &[u8] = b"[Aa]\r\nimage=a.jpg\r\nfile=b.pdf\r\nText zu Aa\r\n\r\n[Bb]\r\nnoch ein Text\r\n";

const CUP: &[u8] = b"name,code,country,lat,lon,elev,style,rwdir,rwlen,rwwidth,freq,desc,userdata,pics\r\n\
\"Aa\",A1,DE,5000.000N,01000.000E,100m,2,090,800m,30m,123.500,\"d \"\"x\"\"\",u,\"p.jpg;q.png\"\r\n\
Bb,B,DE,5012.500S,01030.000W,500ft,5,,0.5nm,,,\r\n\
-----Related Tasks-----\r\n\"T\",\"Aa\",\"Bb\"\r\n";
const DAT: &[u8] = b"1,50:00.000N,010:00.000E,100M,AT,Aa,Kommentar 123.5\r\n2,50:12:30S,010:30:00W,500F,HLWRSF,Bb,x\r\n3,50.5N,10.5E,0,T,Cc\r\n";
const ZANDER: &[u8] = b"Aa           500000N0100000E  100 123500 SG 0827 DE\r\nBb           501230S0103000W 2000        FF      \r\n";
const FS: &[u8] = b"$FormatGEO\r\nAa        N 50 00 00.00    E 010 00 00.00   100  Beschreibung\r\nBb        S 50 12 30.00    W 010 30 00.00   500\r\n";
const FS_UTM: &[u8] = b"$FormatUTM\r\nAa       32U   0500000  5500000   100  Beschreibung\r\n";
const OZI: &[u8] = b"OziExplorer Waypoint File Version 1.1\r\nWGS 84\r\nReserved 2\r\nReserved 3\r\n\
1,Aa,50.000000,10.000000,40000.0,0,1,3,0,65535,Beschreibung,0,0,0,328,6,0,17\r\n";
const COMPE: &[u8] = b"G  WGS 84\r\nU  1\r\nW  Aa A 50.0000000000\xbaN 10.0000000000\xbaE 27-MAR-62 00:00:00 100.000000 Beschreibung\r\n";
const COMPE_UTM: &[u8] = b"G  WGS 84\r\nU  0\r\nW  Aa 32U 500000 5500000 27-MAR-62 00:00:00 100.000000 Beschreibung\r\n";

const WOERTER: &[&str] = &[
    ",", "\"", ":", ".", " ", "\r\n", "N", "S", "E", "W", "m", "ft", "km", "nm", "ml", "-----Related Tasks-----",
    "$FormatGEO", "$FormatUTM", "$FormatSkyline", "32U", "G  WGS 84", "U  0", "U  1", "W  ", "\u{ba}", "\u{b0}",
];

#[test]
fn w31_cup() {
    mutator::fuzz("wp_cup", cup, &[CUP], WOERTER, 2500, 30);
}
#[test]
fn w31_winpilot() {
    mutator::fuzz("winpilot", winpilot, &[DAT], WOERTER, 2500, 30);
}
#[test]
fn w31_zander() {
    mutator::fuzz("zander", zander, &[ZANDER], WOERTER, 2500, 30);
}
#[test]
fn w31_fs() {
    mutator::fuzz("fs", fs, &[FS, FS_UTM], WOERTER, 2500, 30);
}
#[test]
fn w31_ozi() {
    mutator::fuzz("ozi", ozi, &[OZI], WOERTER, 2500, 30);
}
#[test]
fn w31_compegps() {
    mutator::fuzz("compegps", compegps, &[COMPE, COMPE_UTM], WOERTER, 2500, 20);
}
#[test]
fn w31_wpt_erkennung() {
    mutator::fuzz("wpt", wpt, &[FS, OZI, COMPE], WOERTER, 1000, 10);
}
#[test]
fn w31_details() {
    mutator::fuzz("wp_details", details, &[DETAILS], &["[", "]", "image=", "file=", "\r\n", "Aa", "Bb", "\u{ba}"], 2500, 30);
}
