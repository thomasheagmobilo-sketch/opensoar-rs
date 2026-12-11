// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Eingaben, bei denen der Winkel-Normalisierer endlos lief (Original: haengt ebenfalls, mit drv_k2b_wp belegt).
use engine_trace_wp::waypoint::{WaypointOrigin, Waypoints};
use std::sync::mpsc;
use std::time::Duration;
use wegpunkte::buffered_reader::{BufferedReader, SliceSource};
use wegpunkte::factory::WaypointFactory;
use wegpunkte::reader::{read_waypoint_file, WaypointFileType};

fn in_zeit(typ: WaypointFileType, d: &'static [u8]) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut w = Waypoints::new();
        let f = WaypointFactory::new(WaypointOrigin::None, None);
        let _ = read_waypoint_file(&mut BufferedReader::new(&mut SliceSource::new(d)), typ, &mut w, f);
        let _ = tx.send(());
    });
    rx.recv_timeout(Duration::from_secs(5)).expect("Leser haengt oder ist abgebrochen");
}

#[test]
fn compegps_riesige_utm_koordinate() {
    in_zeit(
        WaypointFileType::CompeGps,
        b"G  WGS 84\r\nU  0\r\nW  Aa 32U 99999999999999999999 5500000 27-MAR-62 00:00:00 100.000000 Beschreibung\r\n",
    );
}

#[test]
fn compegps_riesige_laenge() {
    in_zeit(
        WaypointFileType::CompeGps,
        b"G  WGS 84\r\nU  1\r\nW  Aa A 50.0000000000\xbaN 1000000000000000.0000000000\xbaE 27-MAR-62 00:00:00 100.000000 Beschreibung\r\n",
    );
}

#[test]
fn fs_utm_verrutschte_spalten() {
    in_zeit(WaypointFileType::Fs, b"$FormatUTM\r\nAa       32 5500000   100  Beschreibung\r\n");
}

/// Original: std::terminate (noexcept ParseString); hier nur ein Lesefehler.
#[test]
fn zander_nur_hochbytes_im_namen_oder_kommentar() {
    in_zeit(WaypointFileType::Zander, b"Aa            500000N0100000E E10  \x85");
}
