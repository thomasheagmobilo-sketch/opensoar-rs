// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Renderer/LabelBlock.cpp: verhindert, dass Text über schon geschriebenen Text gezeichnet wird.

use projection_core::dim::PixelRect;

const SCREEN_HEIGHT: u32 = 4096;
const BUCKET_SIZE: usize = 64;
const BUCKET_SHIFT: u32 = 7;
const BUCKET_HEIGHT: u32 = 1 << BUCKET_SHIFT;
const BUCKET_COUNT: u32 = SCREEN_HEIGHT / BUCKET_HEIGHT;

#[derive(Default)]
struct Bucket {
    blocks: Vec<PixelRect>,
}

impl Bucket {
    fn check(&self, rc: PixelRect) -> bool {
        !self.blocks.iter().any(|b| b.overlaps_with(rc))
    }

    /// nur wenn noch nicht voll (`StaticArray<PixelRect, 64>`)
    fn add(&mut self, rc: PixelRect) {
        if self.blocks.len() < BUCKET_SIZE {
            self.blocks.push(rc);
        }
    }
}

pub struct LabelBlock {
    buckets: Vec<Bucket>,
}

impl Default for LabelBlock {
    fn default() -> Self {
        Self::new()
    }
}

impl LabelBlock {
    pub fn new() -> Self {
        Self { buckets: (0..BUCKET_COUNT).map(|_| Bucket::default()).collect() }
    }

    pub fn reset(&mut self) {
        for b in &mut self.buckets {
            b.blocks.clear();
        }
    }

    pub fn check(&mut self, rc: PixelRect) -> bool {
        let mut top = (rc.top >> BUCKET_SHIFT) as u32;
        let bottom = (rc.bottom >> BUCKET_SHIFT) as u32;

        if top >= BUCKET_COUNT {
            top = BUCKET_COUNT - 1;
        }

        if bottom < BUCKET_COUNT && !self.buckets[bottom as usize].check(rc) {
            return false;
        }

        if top < bottom && !self.buckets[top as usize].check(rc) {
            return false;
        }

        self.buckets[top as usize].add(rc);
        if bottom < BUCKET_COUNT && top != bottom {
            self.buckets[bottom as usize].add(rc);
        }

        true
    }
}
