// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// mapxbase.c: dBASE-Datei (.dbf), nur lesend (Teil außerhalb von SHAPELIB_DISABLED).
use crate::zipdir::{ZFile, ZipDir, zzip_open_rb};

pub struct DbfHandle {
    fp: ZFile,
    pub n_records: i32,
    pub n_record_length: i32,
    pub n_header_length: i32,
    pub n_fields: i32,
    pub pan_field_offset: Vec<i32>,
    pub pan_field_size: Vec<i32>,
    pub pan_field_decimals: Vec<i32>,
    pub pach_field_type: Vec<u8>,
    pub n_current_record: i32,
    /// pszCurrentRecord (nRecLen Bytes; beim Erzeugen nicht initialisiert, hier 0)
    psz_current_record: Vec<u8>,
}

/// msDBFOpenVirtualFile
pub fn ms_dbf_open_virtual_file(mut fp: ZFile) -> Option<DbfHandle> {
    let mut hdr = [0u8; 32];
    if fp.fread(&mut hdr, 32, 1) != 1 {
        return None;
    }
    let n_records: i32 = if hdr[7] < 128 {
        hdr[4] as i32 + hdr[5] as i32 * 256 + hdr[6] as i32 * 65536 + hdr[7] as i32 * 16777216
    } else {
        0
    };
    let n_head_len = hdr[8] as i32 + hdr[9] as i32 * 256;
    let n_rec_len = hdr[10] as i32 + hdr[11] as i32 * 256;
    if n_head_len <= 32 {
        return None;
    }
    let n_fields = (n_head_len - 32) / 32;
    let psz_current_record = vec![0u8; n_rec_len as usize];
    fp.seek(32, 0);
    let mut buf = vec![0u8; (n_head_len - 32) as usize];
    let want = (n_head_len - 32) as usize;
    if fp.fread(&mut buf, want, 1) != 1 {
        return None;
    }
    let mut off = Vec::new();
    let mut size = Vec::new();
    let mut dec = Vec::new();
    let mut typ = Vec::new();
    for i_field in 0..n_fields as usize {
        let f = &buf[i_field * 32..i_field * 32 + 32];
        if f[11] == b'N' || f[11] == b'F' {
            size.push(f[16] as i32);
            dec.push(f[17] as i32);
        } else {
            size.push(f[16] as i32 + f[17] as i32 * 256);
            dec.push(0);
        }
        typ.push(f[11]);
        if i_field == 0 {
            off.push(1);
        } else {
            let v = off[i_field - 1] + size[i_field - 1];
            off.push(v);
        }
    }
    if n_rec_len < 1
        || (n_fields > 0
            && off[n_fields as usize - 1] + size[n_fields as usize - 1] > n_rec_len)
    {
        return None;
    }
    Some(DbfHandle {
        fp,
        n_records,
        n_record_length: n_rec_len,
        n_header_length: n_head_len,
        n_fields,
        pan_field_offset: off,
        pan_field_size: size,
        pan_field_decimals: dec,
        pach_field_type: typ,
        n_current_record: -1,
        psz_current_record,
    })
}

/// msDBFOpen(zdir, name, "rb")
pub fn ms_dbf_open(zdir: Option<&ZipDir>, filename: &[u8]) -> Option<DbfHandle> {
    let mut name = filename.to_vec();
    let n = name.len();
    // strcmp(pszFilename+strlen-4, ".shp") (bei Namen < 4 Zeichen wird nicht verglichen)
    if n >= 4 {
        let tail = &filename[n - 4..];
        if tail == b".shp" || tail == b".shx" {
            name.truncate(n - 4);
            name.extend_from_slice(b".dbf");
        } else if tail == b".SHP" || tail == b".SHX" {
            name.truncate(n - 4);
            name.extend_from_slice(b".DBF");
        }
    }
    let mut fp = zzip_open_rb(zdir, &name);
    if fp.is_none() {
        let l = name.len();
        if l >= 4 && &name[l - 4..] == b".dbf" {
            name.truncate(l - 4);
            name.extend_from_slice(b".DBF");
            fp = zzip_open_rb(zdir, &name);
        }
    }
    ms_dbf_open_virtual_file(fp?)
}

/// DBFIsValueNULL (value = C-String ohne NUL)
#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
fn dbf_is_value_null(value: &[u8], typ: u8) -> bool {
    match typ {
        b'N' | b'F' => value.first() == Some(&b'*'),
        b'D' => {
            // strncmp(value, "00000000", 8) == 0 (Ende des Strings gilt als NUL)
            let z = b"00000000";
            for i in 0..8 {
                let a = *value.get(i).unwrap_or(&0);
                if a != z[i] {
                    return false;
                }
                // a == z[i] und z[i] != 0 => a != 0: der NUL-Fall (Stringende) endet schon oben mit a != z[i]
            }
            true
        }
        b'L' => value.first() == Some(&b'?'),
        _ => value.is_empty(),
    }
}

impl DbfHandle {
    /// msDBFReadAttribute / msDBFReadStringAttribute: None = NULL, sonst die Bytes des C-Strings
    pub fn read_string_attribute(&mut self, h_entity: i32, i_field: i32) -> Option<Vec<u8>> {
        if i_field < 0 || i_field >= self.n_fields {
            return None;
        }
        if h_entity < 0 || h_entity >= self.n_records {
            return None;
        }
        if self.n_current_record != h_entity {
            let off_u: u32 = (self.n_record_length.wrapping_mul(h_entity) as u32)
                .wrapping_add(self.n_header_length as u32);
            let want = self.n_record_length as usize;
            let got = self.fp.pread(&mut self.psz_current_record, want, off_u as i64);
            if got != want {
                return None;
            }
            self.n_current_record = h_entity;
        }
        let fo = self.pan_field_offset[i_field as usize] as usize;
        let fs = self.pan_field_size[i_field as usize] as usize;
        // strncpy(...,size) und [size] = 0 -> C-String aus den Bytes bis zum ersten NUL
        let mut s: Vec<u8> = Vec::new();
        for k in 0..fs {
            let c = self.psz_current_record[fo + k];
            if c == 0 {
                break;
            }
            s.push(c);
        }
        // Trailing Blanks entfernen
        while let Some(&l) = s.last() {
            if l == b' ' {
                s.pop();
            } else {
                break;
            }
        }
        let typ = self.pach_field_type[i_field as usize];
        let mut start = 0usize;
        if typ == b'N' || typ == b'F' || typ == b'D' {
            while start < s.len() && s[start] == b' ' {
                start += 1;
            }
        }
        let ret = &s[start..];
        if dbf_is_value_null(ret, typ) && (typ == b'N' || typ == b'F' || typ == b'D') {
            return Some(b"0".to_vec());
        }
        Some(ret.to_vec())
    }
}
