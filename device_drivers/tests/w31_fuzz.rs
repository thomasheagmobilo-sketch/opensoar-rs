// SPDX-License-Identifier: GPL-2.0-or-later
//! w31: Mutierte Geraetezeilen durch `parse_nmea` der Treiber.
#[path = "../../fuzz_w31/mutator.rs"]
mod mutator;
#[path = "../../fuzz_w31/zeilen.rs"]
mod zeilen;

use basis_core::TimeStamp;
use nmea::info::NmeaInfo;

const TREIBER: &[&str] = &[
    "westerboer", "vaulter", "eye", "b50", "zander", "cprobe", "flymaster", "ilec", "posigraph", "thermalexpress",
    "leonardo", "ew", "altair", "acd", "openvario", "larus", "levil", "condor", "condor3", "flynet", "xcvario", "flytec",
    "xctracer", "vega", "bluefly", "flarm", "generic", "eos",
];

fn geraete(d: &[u8]) -> bool {
    let zeilen: Vec<Vec<u8>> = d.split(|&c| c == b'\n').map(zeilen::mit_pruefsumme).collect();
    let mut an = false;
    for name in TREIBER {
        let mut geraet = device_drivers::registry::create(name).expect("Treiber");
        let mut info = NmeaInfo::zeroed();
        info.reset();
        for (i, z) in zeilen.iter().enumerate() {
            info.clock = TimeStamp { value: 1.0 + i as f64 };
            an |= geraet.parse_nmea(z, &mut info);
            info.expire();
        }
    }
    an
}

const KENNUNGEN: &[&str] = &[
    "$APENV1", "$BRSF", "$FLYSEN", "$GPWIN", "$HCHDT", "$LXWP0", "$LXWP1", "$LXWP2", "$LXWP3", "$PAAVS,ALT", "$PAAVS,COM",
    "$PAAVS,XPDR", "$PBB50", "$PCAIB", "$PCAID", "$PCPROBE,T", "$PCPROBE,P", "$PDAAV", "$PDGFTL1", "$PDGFTTL", "$PDSWC",
    "$PDTSM", "$PDVDS", "$PDVDV", "$PDVSC", "$PDVSD", "$PDVVT", "$PEYA", "$PEYI", "$PFLAC", "$PFV,N", "$PGCS", "$PGRMZ",
    "$PILC,PDA1", "$PITV3", "$PITV4", "$PITV5", "$PLAR", "$PLAR,V", "$PLAR,A", "$PLAR,W", "$POV,E", "$POV,P", "$PTFRS",
    "$PWES0", "$PWES1", "$PXCV", "$PZAN1", "$PZAN2", "$PZAN3", "$PZAN4", "$PZAN5", "$RPYL", "$TXP", "$VARIO", "$VMVABD",
    "$XCTRC", "$D,", "$c", "!w", "_PRS", "_BAT", "PRS ", "BAT ", "$BFV", "$BFX",
];

const WOERTER: &[&str] = &[
    ",", "*", "$", "!", "\n", " ", "-", ".", "=", ";", "0", "1", "A", "V", "N", "E", "M", "K", "99999999999999999999",
    "-2147483648", "4294967296", "65536", "1e999", "nan", "$LXWP0,", "$PGCS,1,", "$VARIO,", "$POV,E,", "$PFLAC,A,",
    "$XCTRC,", "$LXWP3,", "$PLAR,", "$PBB50,", "SET,", "ANS,",
];

#[test]
fn w31_geraetezeilen() {
    // Je Kennung eine Zeile mit vielen Zahlenfeldern, in Bloecken zu je acht Zeilen als Saat
    let zeilen: Vec<String> = KENNUNGEN
        .iter()
        .map(|k| format!("{k},1,120000,-2.5,3,45.5,N,10.25,E,100,200,1013,25,0.5,-1,7,8,9,10,11,12,13*00"))
        .collect();
    let bloecke: Vec<Vec<u8>> = zeilen.chunks(8).map(|c| format!("$PZAN1,100\n{}", c.join("\n")).into_bytes()).collect();
    let saat: Vec<&[u8]> = bloecke.iter().map(Vec::as_slice).collect();
    mutator::fuzz("geraetezeilen", geraete, &saat, WOERTER, 600, 50);
}
