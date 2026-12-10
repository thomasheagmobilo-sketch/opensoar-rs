// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch IGC-Zeilenleser und die Wiedergabe von IGC- und NMEA-Dateien.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;
#[path = "../../fuzz_w31/zeilen.rs"]
mod zeilen;

use basis_core::time::{BrokenDate, BrokenDateTime};
use igc::igc_declaration::StaticString256;
use nmea::info::NmeaInfo;
use wiedergabe::abstract_replay::AbstractReplay;
use wiedergabe::igc_replay::IgcReplay;
use wiedergabe::line_reader::LineReader;
use wiedergabe::nmea_replay::NmeaReplay;

struct Zeilen(std::vec::IntoIter<Vec<u8>>);

impl LineReader for Zeilen {
    fn read_line(&mut self) -> Option<Vec<u8>> {
        self.0.next()
    }
}

fn teile(d: &[u8]) -> Vec<Vec<u8>> {
    d.split(|&c| c == b'\n').map(|z| z.strip_suffix(b"\r").unwrap_or(z).to_vec()).collect()
}

fn spiele(w: &mut dyn AbstractReplay) -> bool {
    let mut info = NmeaInfo::zeroed();
    info.reset();
    let mut an = false;
    for _ in 0..2000 {
        if !w.update(&mut info) {
            break;
        }
        an = true;
        info.expire();
    }
    an
}

fn igc_datei(d: &[u8]) -> bool {
    use igc::igc_parser::*;
    let mut erweiterungen = igc::IgcExtensions::new();
    erweiterungen.clear();
    for z in teile(d) {
        let z = wiedergabe::line_reader::cstr(&z);
        let mut kopf = igc::IgcHeader::zeroed();
        let _ = igc_parse_header(z, &mut kopf);
        let mut aufgabe = igc::IgcDeclarationHeader {
            datetime: BrokenDateTime::invalid(),
            flight_date: BrokenDate::invalid(),
            task_id: [0; 4],
            num_turnpoints: 0,
            task_name: StaticString256::default(),
        };
        let _ = igc_parse_declaration_header(z, &mut aufgabe);
        let ort = geo_core::GeoPoint::new(math_core::Angle::native(0.0), math_core::Angle::native(0.0));
        let mut punkt = igc::IgcDeclarationTurnpoint { location: ort, name: StaticString256::default() };
        let _ = igc_parse_declaration_turnpoint(z, &mut punkt);
    }
    spiele(&mut IgcReplay::new(Box::new(Zeilen(teile(d).into_iter()))))
}

fn nmea_datei(d: &[u8]) -> bool {
    let z: Vec<Vec<u8>> = teile(d).iter().map(|z| zeilen::mit_pruefsumme(z)).collect();
    let geraet = device_drivers::registry::create("generic");
    spiele(&mut NmeaReplay::new(Box::new(Zeilen(z.into_iter())), geraet))
}

const IGC: &[u8] = b"AXXXABC\r\nHFDTE010126\r\nHFPLTPILOT:A\r\nHFGTYGLIDERTYPE:LS4\r\nI053638FXA3940SIU4143ENL4446TAS4749HDT\r\n\
C010126120000010126000101\r\nC5000000N01000000EStart\r\nB1200005000000N01000000EA0050000550005080010120270\r\n\
B1200045000100N01000100EA0050100551005080010120270\r\nB1200085000200N01000200EA0050200552005080010120270\r\n\
B1200125000300N01000300EA0050300553005080010120270\r\nHFDTE020126\r\nB0000045000400S01000400WA0050400554\r\n";
const NMEA: &[u8] = b"$GPRMC,120000,A,5000.000,N,01000.000,E,45.0,090.0,010126,2.0,E,A*00\n\
$GPGGA,120001,5000.000,N,01000.000,E,1,08,0.9,545.4,M,46.9,M,,*00\n$GPRMC,120002,A,5000.100,N,01000.100,E,45.0,090.0,010126,2.0,E,A*00\n\
$PGRMZ,1500,f,3*00\n$GPRMC,120004,A,5000.200,N,01000.200,E,45.0,090.0,010126,2.0,E,A*00\n";

const WOERTER: &[&str] = &[
    "\n", ",", ":", "A", "V", "N", "S", "E", "W", "-", "B", "C", "I", "HFDTE", "HFDTEDATE:", "I01", "I99", "0000", "9999",
    "FXA", "ENL", "TAS", "GSP", "99999999999999999999", "240000", "320000", "$GPRMC,", "$GPGGA,", "*",
];

#[test]
fn w31_igc_wiedergabe() {
    mutator::fuzz("igc_wiedergabe", igc_datei, &[IGC], WOERTER, 3000, 30);
}

#[test]
fn w31_nmea_wiedergabe() {
    mutator::fuzz("nmea_wiedergabe", nmea_datei, &[NMEA], WOERTER, 3000, 30);
}
