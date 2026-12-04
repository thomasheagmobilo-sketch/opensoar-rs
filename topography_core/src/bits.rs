// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// mapbits.c: Bit-Felder aus 32-Bit-Wörtern (ms_bitarray).

pub const MS_ARRAY_BIT: i32 = 32;

#[derive(Clone, Debug, Default)]
pub struct BitArray {
    pub words: Vec<u32>,
}

/// msGetBitArraySize
pub fn ms_get_bit_array_size(numbits: i32) -> usize {
    ((numbits + MS_ARRAY_BIT - 1) / MS_ARRAY_BIT) as usize
}

/// msAllocBitArray (calloc, alles 0)
pub fn ms_alloc_bit_array(numbits: i32) -> BitArray {
    BitArray { words: vec![0u32; ms_get_bit_array_size(numbits)] }
}

/// msGetBit
pub fn ms_get_bit(array: &BitArray, index: i32) -> bool {
    (array.words[(index / MS_ARRAY_BIT) as usize] & (1u32 << (index % MS_ARRAY_BIT))) != 0
}

/// msGetNextBit: nächstes gesetztes Bit ab i (i < size), sonst -1
pub fn ms_get_next_bit(array: &BitArray, mut i: i32, size: i32) -> i32 {
    while i < size {
        let b = array.words[(i / MS_ARRAY_BIT) as usize];
        if b != 0 && (b >> (i % MS_ARRAY_BIT)) != 0 {
            if b & (1u32 << (i % MS_ARRAY_BIT)) != 0 {
                return i;
            } else {
                i += 1;
            }
        } else {
            i += 32 - (i % 32);
        }
    }
    -1
}

/// msSetBit
pub fn ms_set_bit(array: &mut BitArray, index: i32, value: bool) {
    let w = &mut array.words[(index / MS_ARRAY_BIT) as usize];
    if value {
        *w |= 1u32 << (index % MS_ARRAY_BIT);
    } else {
        *w &= !(1u32 << (index % MS_ARRAY_BIT));
    }
}

/// msSetAllBits: memset über (numbits+7)/8 Bytes (Little-Endian-Speicherbild)
pub fn ms_set_all_bits(array: &mut BitArray, numbits: i32, value: bool) {
    let nbytes = ((numbits + 7) / 8) as usize;
    for b in 0..nbytes {
        let w = &mut array.words[b / 4];
        let sh = (b % 4) * 8;
        if value {
            *w |= 0xffu32 << sh;
        } else {
            *w &= !(0xffu32 << sh);
        }
    }
}

/// msFlipBit
pub fn ms_flip_bit(array: &mut BitArray, index: i32) {
    array.words[(index / MS_ARRAY_BIT) as usize] ^= 1u32 << (index % MS_ARRAY_BIT);
}
