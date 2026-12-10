// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! io/ProgressReader.hpp: meldet den Lesefortschritt (Bereich 1024) an einen Hörer.

use crate::buffered_reader::ByteSource;
use crate::io_error::IoError;

pub trait ProgressListener {
    fn set_progress_range(&mut self, range: u32);
    fn set_progress_position(&mut self, position: u32);
}

pub struct ProgressReader<'a> {
    next: &'a mut dyn ByteSource,
    total: u64,
    position: u64,
    listener: &'a mut dyn ProgressListener,
}

impl<'a> ProgressReader<'a> {
    pub fn new(next: &'a mut dyn ByteSource, total: u64, listener: &'a mut dyn ProgressListener) -> Self {
        listener.set_progress_range(1024);
        Self { next, total, position: 0, listener }
    }
}

impl ByteSource for ProgressReader<'_> {
    fn read(&mut self, dest: &mut [u8]) -> usize {
        let nbytes = self.next.read(dest);
        self.position += nbytes as u64;
        if nbytes > 0 && self.total > 0 {
            let p = 1024u64.wrapping_mul(self.position) / self.total;
            self.listener.set_progress_position(p as u32);
        }
        nbytes
    }

    fn take_error(&mut self) -> Option<IoError> {
        self.next.take_error()
    }
}
