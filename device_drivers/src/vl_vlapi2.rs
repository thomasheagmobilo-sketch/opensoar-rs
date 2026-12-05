// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/Volkslogger/vlapi2.h/.cpp (VLAPI_DATA). Zeichenfelder sind Byte-Felder fester Größe.

use crate::vl_database::{get_location, set_location};
use crate::vl_dbbconv::Dbb;
use crate::vl_util::{copy_padded_upper, copy_terminated_upper, to_upper_ascii};
use crate::vl_vlconv::*;
use geo_core::GeoPoint;

pub const OZTYP_CYLSKT: u8 = 0;
pub const OZTYP_LINE: u8 = 1;

#[derive(Clone, Copy, Debug)]
pub struct Wpt {
    pub name: [u8; 7],
    pub location: GeoPoint,
    pub typ: u8,
}

impl Wpt {
    pub fn zeroed() -> Self {
        Self { name: [0; 7], location: GeoPoint::zero(), typ: 0 }
    }

    /// WPT::get (`p` = 13 Byte Waypoint)
    pub fn get(&mut self, p: &[u8]) {
        copy_terminated_upper(&mut self.name, &p[0..6], 6);
        self.typ = p[6] & 0x7f;
        self.location = get_location(p);
    }

    pub fn put(&self, p: &mut [u8]) {
        copy_padded_upper(&mut p[0..6], 6, &self.name);
        p[6] = self.typ & 0x7f;
        set_location(p, self.location);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DclWpt {
    pub wpt: Wpt,
    pub lw: u32,
    pub rz: u32,
    pub rs: u32,
    pub ws: u32,
    pub oztyp: u8,
}

impl DclWpt {
    pub fn zeroed() -> Self {
        Self { wpt: Wpt::zeroed(), lw: 0, rz: 0, rs: 0, ws: 0, oztyp: 0 }
    }

    /// DCLWPT::get (`p` = 16 Byte DeclarationWaypoint)
    pub fn get(&mut self, p: &[u8]) {
        self.wpt.get(p);
        self.oztyp = p[15];
        self.ws = (p[13] as u32) * 2;
        if self.oztyp == OZTYP_LINE {
            self.lw = ((p[14] & 0x0f) as u32) * (((p[14] & 0xf0) >> 4) as u32);
        } else {
            self.rz = ((p[14] & 0x0f) as u32) * 100;
            self.rs = (((p[14] & 0xf0) >> 4) as u32) * 1000;
        }
    }

    #[allow(clippy::manual_is_multiple_of)] // bitgleich zu C++: Ganzzahlausdruck wie Original
    pub fn put(&self, p: &mut [u8]) {
        self.wpt.put(p);
        p[15] = self.oztyp;
        p[13] = (self.ws / 2) as u8;
        if self.oztyp == OZTYP_LINE {
            let mut w1: u32 = 0;
            let mut w2: u32 = 0;
            for i in 1..=15u32 {
                if self.lw % i == 0 && self.lw / i <= 15 {
                    w1 = i;
                    w2 = self.lw / i;
                    break;
                }
            }
            p[14] = ((w1 << 4) + w2) as u8;
        } else {
            p[14] = ((self.rz / 100) + ((self.rs / 1000) << 4)) as u8;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Route {
    pub name: [u8; 15],
    pub wpt: [Wpt; 10],
}

impl Route {
    pub fn zeroed() -> Self {
        Self { name: [0; 15], wpt: [Wpt::zeroed(); 10] }
    }
    pub fn get(&mut self, p: &[u8]) {
        copy_terminated_upper(&mut self.name, &p[0..14], 14);
        for i in 0..10 {
            self.wpt[i].get(&p[14 + 13 * i..14 + 13 * (i + 1)]);
        }
    }
    pub fn put(&self, p: &mut [u8]) {
        copy_padded_upper(&mut p[0..14], 14, &self.name);
        for i in 0..10 {
            self.wpt[i].put(&mut p[14 + 13 * i..14 + 13 * (i + 1)]);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pilot {
    pub name: [u8; 17],
}

impl Pilot {
    pub fn zeroed() -> Self {
        Self { name: [0; 17] }
    }
    pub fn get(&mut self, p: &[u8]) {
        copy_terminated_upper(&mut self.name, &p[0..16], 16);
    }
    pub fn put(&self, p: &mut [u8]) {
        copy_padded_upper(&mut p[0..16], 16, &self.name);
    }
}

#[derive(Clone, Debug, Default)]
pub struct Database {
    pub wpts: Vec<Wpt>,
    pub routes: Vec<Route>,
    pub pilots: Vec<Pilot>,
}

impl Database {
    pub fn copy_from(&mut self, dbb: &Dbb) {
        let h = &dbb.header;
        if h[0].dsfirst != 0xffff {
            let n = 1 + (h[0].dslast.wrapping_sub(h[0].dsfirst)) / h[0].dslaenge;
            self.wpts = vec![Wpt::zeroed(); n as usize];
            for i in 0..n as usize {
                let o = h[0].dsfirst as usize + i * h[0].dslaenge as usize;
                self.wpts[i].get(&dbb.buffer[o..o + 13]);
            }
        }
        if h[3].dsfirst != 0xffff {
            let n = 1 + (h[3].dslast.wrapping_sub(h[3].dsfirst)) / h[3].dslaenge;
            self.routes = vec![Route::zeroed(); n as usize];
            for i in 0..n as usize {
                let o = h[3].dsfirst as usize + i * h[3].dslaenge as usize;
                self.routes[i].get(&dbb.buffer[o..o + 144]);
            }
        }
        if h[1].dsfirst != 0xffff {
            let n = 1 + (h[1].dslast.wrapping_sub(h[1].dsfirst)) / h[1].dslaenge;
            self.pilots = vec![Pilot::zeroed(); n as usize];
            for i in 0..n as usize {
                let o = h[1].dsfirst as usize + i * h[1].dslaenge as usize;
                self.pilots[i].get(&dbb.buffer[o..o + 16]);
            }
        }
    }

    pub fn copy_to(&self, dbb: &mut Dbb) {
        dbb.open_dbb();
        for w in &self.wpts {
            let mut bwpt = [0u8; 13];
            w.put(&mut bwpt);
            dbb.add_ds(0, &bwpt);
        }
        dbb.close_db(0);
        for p in &self.pilots {
            let mut bpilot = [0u8; 17];
            p.put(&mut bpilot);
            dbb.add_ds(1, &bpilot);
        }
        dbb.close_db(1);
        for r in &self.routes {
            let mut broute = [0u8; 144];
            r.put(&mut broute);
            dbb.add_ds(3, &broute);
        }
        dbb.close_db(3);
    }
}

#[derive(Clone, Debug)]
pub struct FlightInfo {
    pub pilot: [u8; 65],
    pub gliderid: [u8; 8],
    pub glidertype: [u8; 13],
    pub competitionclass: [u8; 13],
    pub competitionid: [u8; 4],
    pub homepoint: Wpt,
}

#[derive(Clone, Debug)]
pub struct Task {
    pub startpoint: DclWpt,
    pub finishpoint: DclWpt,
    pub nturnpoints: u32,
    pub turnpoints: [DclWpt; 12],
}

#[derive(Clone, Debug)]
pub struct Declaration {
    pub flightinfo: FlightInfo,
    pub task: Task,
}

/// strncpy(dest, src, n): kopiert bis NUL, füllt den Rest mit 0.
fn strncpy(dest: &mut [u8], src: &[u8], n: usize) {
    let mut i = 0;
    while i < n && src[i] != 0 {
        dest[i] = src[i];
        i += 1;
    }
    while i < n {
        dest[i] = 0;
        i += 1;
    }
}

fn cstr_len(s: &[u8]) -> usize {
    s.iter().position(|&c| c == 0).unwrap_or(s.len())
}

impl Declaration {
    /// memset(&vl_declaration, 0, sizeof)
    pub fn zeroed() -> Self {
        Self {
            flightinfo: FlightInfo {
                pilot: [0; 65],
                gliderid: [0; 8],
                glidertype: [0; 13],
                competitionclass: [0; 13],
                competitionid: [0; 4],
                homepoint: Wpt::zeroed(),
            },
            task: Task {
                startpoint: DclWpt::zeroed(),
                finishpoint: DclWpt::zeroed(),
                nturnpoints: 0,
                turnpoints: [DclWpt::zeroed(); 12],
            },
        }
    }

    /// DECLARATION::get; liest nur die erreichbaren Felder (siehe `fdf_findfield`).
    #[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
    pub fn get(&mut self, dbb: &Dbb) {
        let fdf = |p: i32, n: usize| -> &[u8] {
            let o = crate::vl_dbbconv::FRM_BEG + p as usize + 2;
            &dbb.buffer[o..o + n]
        };
        let mut plt = [[0u8; 17]; 4];
        for (k, id) in [FLDPLT1, FLDPLT2, FLDPLT3, FLDPLT4].iter().enumerate() {
            let p = dbb.fdf_findfield(*id);
            if p >= 0 {
                strncpy(&mut plt[k], fdf(p, 17), 17);
            }
        }
        self.flightinfo.pilot[0] = 0;
        for k in 0..4 {
            // strcat: Anhängen ab dem ersten NUL
            let at = cstr_len(&self.flightinfo.pilot);
            let n = cstr_len(&plt[k]);
            self.flightinfo.pilot[at..at + n].copy_from_slice(&plt[k][..n]);
            self.flightinfo.pilot[at + n] = 0;
        }
        let p = dbb.fdf_findfield(FLDGTY);
        if p >= 0 {
            strncpy(&mut self.flightinfo.glidertype, fdf(p, 13), 13);
        }
        let p = dbb.fdf_findfield(FLDGID);
        if p >= 0 {
            strncpy(&mut self.flightinfo.gliderid, fdf(p, 8), 8);
        }
        let p = dbb.fdf_findfield(FLDCCL);
        if p >= 0 {
            strncpy(&mut self.flightinfo.competitionclass, fdf(p, 13), 13);
        }
        let p = dbb.fdf_findfield(FLDCID);
        if p >= 0 {
            strncpy(&mut self.flightinfo.competitionid, fdf(p, 4), 4);
        }
        let p = dbb.fdf_findfield(FLDTKF);
        if p >= 0 {
            self.flightinfo.homepoint.get(fdf(p, 16));
        }
        let p = dbb.fdf_findfield(FLDSTA);
        if p >= 0 {
            self.task.startpoint.get(fdf(p, 16));
        }
        let p = dbb.fdf_findfield(FLDFIN);
        if p >= 0 {
            self.task.finishpoint.get(fdf(p, 16));
        }
        let p = dbb.fdf_findfield(FLDNTP);
        if p >= 0 {
            self.task.nturnpoints = fdf(p, 1)[0] as u32;
        }
        for i in 0..self.task.nturnpoints {
            let p = dbb.fdf_findfield(FLDTP1.wrapping_add(i as u8));
            if p >= 0 {
                self.task.turnpoints[i as usize].get(fdf(p, 16));
            }
        }
    }

    pub fn put(&self, dbb: &mut Dbb) {
        let mut src = 0usize;
        for i in 0..4u8 {
            let d = match dbb.add_fdf_ptr(FLDPLT1 + i, 17) {
                Some(d) => d,
                None => break,
            };
            for j in 0..16 {
                dbb.buffer[d + j] = to_upper_ascii(self.flightinfo.pilot[src]);
                src += 1;
            }
            dbb.buffer[d + 16] = 0;
        }
        dbb.add_fdf_string_upper(FLDGTY, &self.flightinfo.glidertype);
        dbb.add_fdf_string_upper(FLDGID, &self.flightinfo.gliderid);
        dbb.add_fdf_string_upper(FLDCCL, &self.flightinfo.competitionclass);
        dbb.add_fdf_string_upper(FLDCID, &self.flightinfo.competitionid);
        let mut fdfwpt = [0u8; 16];
        self.flightinfo.homepoint.put(&mut fdfwpt);
        dbb.add_fdf(FLDTKF, 16, &fdfwpt);
        let ntp = self.task.nturnpoints as u8;
        dbb.add_fdf(FLDNTP, 1, &[ntp]);
        self.task.startpoint.put(&mut fdfwpt);
        dbb.add_fdf(FLDSTA, 16, &fdfwpt);
        self.task.finishpoint.put(&mut fdfwpt);
        dbb.add_fdf(FLDFIN, 16, &fdfwpt);
        for i in 0..self.task.nturnpoints {
            self.task.turnpoints[i as usize].put(&mut fdfwpt);
            dbb.add_fdf(FLDTP1.wrapping_add(i as u8), 16, &fdfwpt);
        }
    }
}
