// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Device/Driver/IMI/Protocol/Types.hpp. Gepackte Strukturen werden NICHT per transmute abgebildet,
//! sondern als Byte-Felder mit ausdrücklichen Offsets (Little-Endian) und LSB-zuerst-Bitfeldern gelesen/geschrieben
//! (gcc_packed, Android arm64 und Mac arm64 sind beide Little-Endian).

pub const MSG_ACK_SUCCESS: u8 = 0x00;
pub const MSG_ACK_FAILURE: u8 = 0x01;
pub const MSG_ACK_LOGGING: u8 = 0x02;
pub const MSG_ACK_NOTCONFIG: u8 = 0x03;
pub const MSG_ACK_INVSTATE: u8 = 0x04;
pub const MSG_CFG_HELLO: u8 = 0x10;
pub const MSG_CFG_BYE: u8 = 0x11;
pub const MSG_CFG_FORCESTOP: u8 = 0x12;
pub const MSG_CFG_STARTCONFIG: u8 = 0x13;
pub const MSG_CFG_DEVICEINFO: u8 = 0x14;
pub const MSG_CFG_KEEPCONFIG: u8 = 0x15;
pub const MSG_CFG_CONFIG_ID: u8 = 0x16;
pub const MSG_CFG_DEFAULTOZ: u8 = 0x17;
pub const MSG_DECLARATION: u8 = 0x20;
pub const MSG_FLASH: u8 = 0x30;
pub const MSG_FLASH_BULK: u8 = 0x31;
pub const MSG_FLIGHT_INFO: u8 = 0x40;
pub const MSG_FLIGHT_DELETEALL: u8 = 0x42;

pub const IMICOMM_SYNC_CHAR1: u8 = b'E';
pub const IMICOMM_SYNC_CHAR2: u8 = b'X';
pub const IMICOMM_SYNC_LEN: usize = 2;
pub const IMICOMM_CRC_LEN: usize = 2;
pub const COMM_MAX_PAYLOAD_SIZE: usize = 2048;
pub const COMM_MAX_BULK_SIZE: usize = 0xFFFF + 1;

pub const IMIDECL_PLT_LENGTH: usize = 30;
pub const IMIDECL_CM2_LENGTH: usize = 30;
pub const IMIDECL_GTY_LENGTH: usize = 20;
pub const IMIDECL_GID_LENGTH: usize = 12;
pub const IMIDECL_CID_LENGTH: usize = 4;
pub const IMIDECL_CCL_LENGTH: usize = 20;
pub const IMIDECL_CLB_LENGTH: usize = 20;
pub const IMIDECL_SIT_LENGTH: usize = 20;
pub const IMIDECL_TASK_NAME_LENGTH: usize = 30;
pub const IMIDECL_WP_NAME_LENGTH: usize = 12;
pub const IMIDECL_MAX_WAYPOINTS: usize = 15;
pub const IMIRSA_MAX_BITS: usize = 1024;
pub const IMINO_ENL_MASK: u32 = 0x80;

// Größen und Offsets (mit clang gemessen, sizeof/offsetof)
pub const SIZEOF_DEVICE_INFO: usize = 64;
pub const SIZEOF_DECL_HEADER: usize = 256;
pub const SIZEOF_OZ: usize = 12;
pub const SIZEOF_WAYPOINT: usize = 32;
pub const SIZEOF_DECLARATION: usize = 768;
pub const SIZEOF_TMSG: usize = 2062;
pub const SIZEOF_FLIGHT_INFO: usize = 96;
pub const SIZEOF_FLIGHT_FINISH: usize = 96;
pub const SIZEOF_SIGNATURE: usize = 160;
pub const SIZEOF_FLIGHT: usize = 1024;
pub const SIZEOF_FIX: usize = 16;

/// `sizeof(Sync) + sizeof(Header)` = 2 + 10
pub const IMICOMM_MSG_HEADER_SIZE: usize = 12;

pub const IMIFIX_ID_DELETED: u32 = 0b000;
pub const IMIFIX_ID_IMIDECLARATION: u32 = 0b001;
pub const IMIFIX_ID_B_RECORD: u32 = 0b010;
pub const IMIFIX_ID_B2_RECORD: u32 = 0b011;
pub const IMIFIX_ID_E_RECORD: u32 = 0b100;
pub const IMIFIX_ID_K_RECORD: u32 = 0b101;
pub const IMIFIX_ID_X_RECORD: u32 = 0b110;
pub const IMIFIX_ID_FREE: u32 = 0b111;

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
pub fn imiis_fix(id: u32) -> bool {
    id >= IMIFIX_ID_B_RECORD && id <= IMIFIX_ID_X_RECORD
}

pub const IMIFIX_E_TYPE_SATELLITES: u8 = 0;
pub const IMIFIX_E_TYPE_COMMENT: u8 = 1;
pub const IMIFIX_E_TYPE_PEV: u8 = 2;
pub const IMIFIX_E_TYPE_TASK: u8 = 3;

pub fn imicomm_bigparam1(param: u32) -> u8 {
    (param >> 16) as u8
}
pub fn imicomm_bigparam2(param: u32) -> u32 {
    param
}

// ---- Byte-/Bit-Zugriff (Little-Endian, LSB zuerst) ----

pub fn rd16(b: &[u8], off: usize) -> u16 {
    b[off] as u16 | (b[off + 1] as u16) << 8
}
pub fn rd32(b: &[u8], off: usize) -> u32 {
    b[off] as u32 | (b[off + 1] as u32) << 8 | (b[off + 2] as u32) << 16 | (b[off + 3] as u32) << 24
}
pub fn wr16(b: &mut [u8], off: usize, v: u16) {
    b[off] = v as u8;
    b[off + 1] = (v >> 8) as u8;
}

/// Bitfeld ab Bitposition `bitoff` (LSB des Bytes 0 = Bit 0), Breite `n` <= 64, vorzeichenlos.
pub fn get_bits(b: &[u8], bitoff: usize, n: usize) -> u64 {
    let mut v = 0u64;
    for i in 0..n {
        let p = bitoff + i;
        if (b[p / 8] >> (p % 8)) & 1 != 0 {
            v |= 1u64 << i;
        }
    }
    v
}
/// Wie `get_bits`, aber vorzeichenbehaftet (Vorzeichenerweiterung wie bei `IMISDWORD x:n`).
pub fn get_bits_signed(b: &[u8], bitoff: usize, n: usize) -> i64 {
    let v = get_bits(b, bitoff, n);
    if n < 64 && (v >> (n - 1)) & 1 != 0 {
        (v | (!0u64 << n)) as i64
    } else {
        v as i64
    }
}
/// Schreibt die unteren `n` Bits von `val` (Abschneiden wie bei Bitfeld-Zuweisung).
pub fn set_bits(b: &mut [u8], bitoff: usize, n: usize, val: u64) {
    for i in 0..n {
        let p = bitoff + i;
        if (val >> i) & 1 != 0 {
            b[p / 8] |= 1 << (p % 8);
        } else {
            b[p / 8] &= !(1 << (p % 8));
        }
    }
}

/// TMsg (Sync + Header + payload[2048] + crc16). Das Original kopiert den ganzen Puffer;
/// Inhalte hinter `payload_size` sind Reste älterer Nachrichten.
#[derive(Clone)]
pub struct TMsg {
    pub sync_char1: u8,
    pub sync_char2: u8,
    pub sn: u16,
    pub msg_id: u8,
    pub parameter1: u8,
    pub parameter2: u16,
    pub parameter3: u16,
    pub payload_size: u16,
    pub payload: [u8; COMM_MAX_PAYLOAD_SIZE],
    pub crc16: u16,
}

impl TMsg {
    pub fn from_raw(raw: &[u8; SIZEOF_TMSG]) -> TMsg {
        let mut payload = [0u8; COMM_MAX_PAYLOAD_SIZE];
        payload.copy_from_slice(&raw[12..12 + COMM_MAX_PAYLOAD_SIZE]);
        TMsg {
            sync_char1: raw[0],
            sync_char2: raw[1],
            sn: rd16(raw, 2),
            msg_id: raw[4],
            parameter1: raw[5],
            parameter2: rd16(raw, 6),
            parameter3: rd16(raw, 8),
            payload_size: rd16(raw, 10),
            payload,
            crc16: rd16(raw, 2060),
        }
    }
}
