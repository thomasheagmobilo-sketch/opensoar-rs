// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! FLARM/NameDatabase.cpp/.hpp: StaticArray<Record, 200>, Einfügereihenfolge bleibt, remove() verschiebt nach vorn.
use nmea::flarm::StaticString;
use profile_core::cstr::{c_str, string_is_equal};

pub const CAPACITY: usize = 200;

#[derive(Clone, Debug)]
pub struct Record {
    pub id: u32,
    pub name: StaticString<21>,
}

#[derive(Clone, Debug, Default)]
pub struct FlarmNameDatabase {
    data: Vec<Record>,
}

impl FlarmNameDatabase {
    pub fn iter(&self) -> impl Iterator<Item = &Record> {
        self.data.iter()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn find_id(&self, id: u32) -> Option<usize> {
        self.data.iter().position(|r| r.id == id)
    }

    fn find_name(&self, name: &[u8]) -> Option<usize> {
        let name = c_str(name);
        self.data.iter().position(|r| string_is_equal(r.name.as_bytes(), name))
    }

    pub fn get_by_id(&self, id: u32) -> Option<&[u8]> {
        self.find_id(id).map(|i| self.data[i].name.as_bytes())
    }

    /// Get(const char *name): erste passende Id, sonst undefiniert (0)
    pub fn get_by_name(&self, name: &[u8]) -> u32 {
        self.find_name(name).map_or(0, |i| self.data[i].id)
    }

    pub fn get_ids(&self, name: &[u8], max: u32) -> Vec<u32> {
        let name = c_str(name);
        let mut out = Vec::new();
        for r in self.data.iter() {
            if out.len() as u32 == max {
                break;
            }
            if string_is_equal(r.name.as_bytes(), name) {
                out.push(r.id);
            }
        }
        out
    }

    pub fn set(&mut self, id: u32, name: &[u8]) -> bool {
        let name = c_str(name);
        if let Some(i) = self.find_id(id) {
            if !string_is_equal(name, b"") {
                self.data[i].name.set(name);
            } else {
                self.remove(id);
            }
            true
        } else if self.data.len() < CAPACITY {
            let mut n = StaticString::<21>::default();
            n.set(name);
            self.data.push(Record { id, name: n });
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, id: u32) -> bool {
        match self.find_id(id) {
            Some(i) => {
                self.data.remove(i);
                true
            }
            None => false,
        }
    }
}
