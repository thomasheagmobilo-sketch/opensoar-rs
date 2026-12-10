// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! `src/Menu/MenuData.cpp` und `.hpp`: Menü mit 64 Plätzen (Beschriftung, Ereignis).

/// Ein Eintrag des Modusmenüs (`MenuItem`). Die Beschriftung bleibt als Bytefolge ohne NUL (`None` = nullptr).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuItem {
    pub label: Option<Vec<u8>>,
    pub event: u32,
}

impl MenuItem {
    pub fn clear(&mut self) {
        self.label = None;
        self.event = 0;
    }

    /// `IsDefined`: Ereignis größer 0.
    pub fn is_defined(&self) -> bool {
        self.event > 0
    }

    /// `IsDynamic`: Beschriftung enthält "$(" (`strstr`; endet an einem NUL).
    pub fn is_dynamic(&self) -> bool {
        match &self.label {
            None => false,
            Some(l) => {
                let end = l.iter().position(|&b| b == 0).unwrap_or(l.len());
                l[..end].windows(2).any(|w| w == b"$(")
            }
        }
    }
}

/// `Menu::MAX_ITEMS`
pub const MAX_ITEMS: usize = 64;

/// `Menu`: feste Tabelle aus 64 Einträgen.
#[derive(Clone, Debug)]
pub struct Menu {
    items: Vec<MenuItem>,
}

impl Default for Menu {
    fn default() -> Self {
        Self { items: vec![MenuItem::default(); MAX_ITEMS] }
    }
}

impl Menu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        for i in &mut self.items {
            i.clear();
        }
    }

    /// `operator[](i)`: Index außerhalb der 64 Plätze ist im Original undefiniert (hier Panik).
    pub fn get(&self, i: u32) -> &MenuItem {
        &self.items[i as usize]
    }

    /// `Add(label, location, event_id)`: Plätze ab 64 werden stillschweigend ignoriert.
    pub fn add(&mut self, label: Option<&[u8]>, location: u32, event_id: u32) {
        if location as usize >= self.items.len() {
            return;
        }
        let item = &mut self.items[location as usize];
        item.label = label.map(|l| l.to_vec());
        item.event = event_id;
    }

    /// `FindByEvent(event)`: erster Platz mit diesem Ereignis, sonst -1 (auch für Ereignis 0 trifft ein leerer Platz).
    pub fn find_by_event(&self, event: u32) -> i32 {
        for (i, it) in self.items.iter().enumerate() {
            if it.event == event {
                return i as i32;
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_ignoriert_platz_64_und_darueber() {
        let mut m = Menu::new();
        m.add(Some(b"x"), 64, 7);
        m.add(Some(b"y"), u32::MAX, 8);
        assert_eq!(m.find_by_event(7), -1);
        assert_eq!(m.find_by_event(8), -1);
        m.add(Some(b"z"), 63, 9);
        assert_eq!(m.find_by_event(9), 63);
    }

    #[test]
    fn find_by_event_null_trifft_ersten_leeren_platz() {
        let mut m = Menu::new();
        assert_eq!(m.find_by_event(0), 0);
        m.add(Some(b"a"), 0, 5);
        assert_eq!(m.find_by_event(0), 1);
    }

    #[test]
    fn find_by_event_liefert_den_ersten_treffer() {
        let mut m = Menu::new();
        m.add(Some(b"a"), 9, 5);
        m.add(Some(b"b"), 3, 5);
        assert_eq!(m.find_by_event(5), 3);
    }

    #[test]
    fn clear_leert_beschriftung_und_ereignis() {
        let mut m = Menu::new();
        m.add(Some(b"a"), 2, 5);
        m.clear();
        assert!(m.get(2).label.is_none());
        assert!(!m.get(2).is_defined());
    }

    #[test]
    fn dynamisch_nur_mit_dollar_klammer() {
        let mut it = MenuItem::default();
        assert!(!it.is_dynamic());
        it.label = Some(b"a$b(".to_vec());
        assert!(!it.is_dynamic());
        it.label = Some(b"a$(".to_vec());
        assert!(it.is_dynamic());
        it.label = Some(b"ab$\0$(".to_vec());
        assert!(!it.is_dynamic());
    }

    #[test]
    fn ereignis_null_ist_nicht_definiert() {
        let mut m = Menu::new();
        m.add(Some(b"a"), 1, 0);
        assert!(!m.get(1).is_defined());
        m.add(Some(b"a"), 1, 1);
        assert!(m.get(1).is_defined());
    }
}
