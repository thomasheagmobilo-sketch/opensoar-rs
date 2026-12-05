// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von IGC/IGCExtensions.hpp (`TrivialArray<IGCExtension, 16>`).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IgcExtension {
    pub start: u16,
    pub finish: u16,
    pub code: [u8; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct IgcExtensions {
    items: Vec<IgcExtension>,
}

impl IgcExtensions {
    pub const CAPACITY: usize = 16;

    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn full(&self) -> bool {
        self.items.len() == Self::CAPACITY
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// `append()`; darf nicht aufgerufen werden, wenn `full()`.
    pub fn append(&mut self, x: IgcExtension) {
        assert!(!self.full());
        self.items.push(x);
    }

    pub fn iter(&self) -> std::slice::Iter<'_, IgcExtension> {
        self.items.iter()
    }
}

