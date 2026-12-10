// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutanten durch den NMEA-Leser (inkl. FLARM-Saetze).
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;
#[path = "../../fuzz_w31/zeilen.rs"]
mod zeilen;

use basis_core::TimeStamp;
use nmea::info::NmeaInfo;
use nmea::parser::NmeaParser;

fn saetze(d: &[u8]) -> bool {
    let mut leser = NmeaParser::new();
    let mut info = NmeaInfo::zeroed();
    info.reset();
    let mut an = false;
    for (i, z) in d.split(|&c| c == b'\n').enumerate() {
        info.clock = TimeStamp { value: 1.0 + i as f64 };
        let mut neu = info.clone();
        an |= leser.parse_line(&zeilen::mit_pruefsumme(z), &mut neu);
        neu.expire();
        info.complement(&neu);
    }
    an
}

const SAAT: &[u8] = b"$GPRMC,120000,A,5000.000,N,01000.000,E,45.0,090.0,010126,2.0,E,A*00\n\
$GPGGA,120001,5000.000,N,01000.000,E,1,08,0.9,545.4,M,46.9,M,,*00\n$GPGSA,A,3,04,05,,09,12,,,24,,,,,2.5,1.3,2.1*00\n\
$PGRMZ,1500,f,3*00\n$PTAS1,200,200,2500,100*00\n$WIMWV,214.8,R,0.1,K,A*00\n$HCHDM,238.5,M*00\n\
$PFLAU,3,1,2,1,2,-30,2,-32,755,DD8F12*00\n$PFLAA,0,-1234,1234,220,2,DD8F12,180,,30,-1.4,1*00\n\
$PFLAV,A,2.00,6.00,db*00\n$PFLAE,A,0,0*00\n";

const WOERTER: &[&str] = &[
    ",", "*", "$", "!", "\n", "-", ".", "A", "V", "N", "S", "E", "W", "M", "99999999999999999999", "-2147483648",
    "1e999", "nan", "240000", "320000", "$GPRMC,", "$GPGGA,", "$PFLAA,", "$PFLAU,", "$PGRMZ,", "$PFLAV,", "$PFLAE,", "$PTAS1,",
];

#[test]
fn w31_nmea() {
    mutator::fuzz("nmea", saetze, &[SAAT], WOERTER, 3000, 50);
}
