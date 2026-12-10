// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch die FLARMnet-Datei und die FLARM-Namensdatei.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;

use flarm::flarmnet::{load_file_bytes, FlarmNetDatabase};
use flarm::name_database::FlarmNameDatabase;
use flarm::name_file::{load_flarm_name_file, save_flarm_name_file};

fn flarmnet(d: &[u8]) -> bool {
    let mut db = FlarmNetDatabase::default();
    let n = load_file_bytes(d, &mut db);
    let ids: Vec<u32> = db.iter().map(|(&i, _)| i).take(5).collect();
    for i in ids {
        let _ = db.find_record_by_id(i).map(|r| r.get_id());
    }
    let _ = db.find_first_record_by_call_sign(b"AB");
    let _ = db.find_records_by_call_sign(b"AB", 4);
    let _ = db.find_ids_by_call_sign(b"", 4);
    n > 0
}

fn namen(d: &[u8]) -> bool {
    let mut db = FlarmNameDatabase::default();
    let ok = load_flarm_name_file(d, &mut db).is_ok();
    let _ = save_flarm_name_file(&db);
    let _ = db.get_by_name(b"AB");
    let _ = db.get_ids(b"AB", 4);
    ok && !db.is_empty()
}

fn hex(s: &str, n: usize) -> String {
    format!("{s:<n$}").bytes().map(|b| format!("{b:02x}")).collect()
}

const WOERTER: &[&str] = &["\n", "\r\n", "=", ",", " ", "00", "20", "ff", "e4", "zz", "DD8F12", "FFFFFFFFFF", "0", "-1"];

#[test]
fn w31_flarmnet() {
    let satz = [("DD8F12", 6), ("Pilot", 21), ("Platz", 21), ("LS4", 21), ("D-1234", 7), ("AB", 3), ("123.500", 7)]
        .iter()
        .map(|&(s, n)| hex(s, n))
        .collect::<String>();
    let datei = format!("00a1b2\n{satz}\n{satz}\n").into_bytes();
    mutator::fuzz("flarmnet", flarmnet, &[&datei], WOERTER, 2000, 30);
}

#[test]
fn w31_flarm_namen() {
    mutator::fuzz("flarm_namen", namen, &[b"DD8F12=AB\r\n123456=Cd Ef\r\n"], WOERTER, 2000, 30);
}
