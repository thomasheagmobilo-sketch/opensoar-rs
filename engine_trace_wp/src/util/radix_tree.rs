// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von util/RadixTree.hpp (Knoten in einer Arena, Indizes statt Zeiger).
//! Schlüssel sind Byte-Folgen ohne NUL; die Knotenbeschriftung fasst wie
//! StaticString<8> höchstens 7 Zeichen.

const LABEL_CAPACITY: usize = 8;

struct Node<T> {
    label: Vec<u8>,
    next_sibling: Option<usize>,
    children: Option<usize>,
    /// Kopf der Liste = Index 0 (LeafList::Add fügt vorne ein)
    leaves: Vec<T>,
}

impl<T> Node<T> {
    fn new(label: &[u8]) -> Self {
        let n = label.len().min(LABEL_CAPACITY - 1);
        Self { label: label[..n].to_vec(), next_sibling: None, children: None, leaves: Vec::new() }
    }
}

/// Ergebnis von FindChild: Knoten (oder None) und verbrauchte Zeichen von key.
#[derive(Clone, Copy)]
struct Match {
    node: Option<usize>,
    /// Versatz in key (entspricht m.key - key)
    consumed: usize,
}

pub struct RadixTree<T: Clone + PartialEq> {
    nodes: Vec<Node<T>>,
}

impl<T: Clone + PartialEq> Default for RadixTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + PartialEq> RadixTree<T> {
    pub fn new() -> Self {
        Self { nodes: vec![Node::new(b"")] }
    }

    fn is_empty_str(s: &[u8]) -> bool {
        s.is_empty()
    }

    fn create_leaf(&mut self, label: &[u8], value: &T) -> usize {
        let top = self.nodes.len();
        self.nodes.push(Node::new(label));
        let mut bottom = top;
        let mut rest = label;
        while rest.len() >= LABEL_CAPACITY {
            rest = &rest[LABEL_CAPACITY - 1..];
            let node = self.nodes.len();
            self.nodes.push(Node::new(rest));
            self.nodes[bottom].children = Some(node);
            bottom = node;
        }
        self.nodes[bottom].leaves.insert(0, value.clone());
        top
    }

    /// Node::MatchKey: Anzahl übereinstimmender Zeichen
    fn match_key(&self, n: usize, key: &[u8]) -> usize {
        let l = &self.nodes[n].label;
        let mut i = 0;
        while i < key.len() && i < l.len() && key[i] == l[i] {
            i += 1;
        }
        i
    }

    /// Node::MatchPrefix: None bei Abweichung, sonst verbrauchte Zeichen
    fn match_prefix(&self, n: usize, prefix: &[u8]) -> Option<usize> {
        let l = &self.nodes[n].label;
        let mut i = 0;
        while i < prefix.len() && i < l.len() {
            if l[i] != prefix[i] {
                return None;
            }
            i += 1;
        }
        Some(i)
    }

    fn find_child(&self, n: usize, key: &[u8]) -> Match {
        let mut node = self.nodes[n].children;
        let mut prev: Option<usize> = None;
        // key[0] ist das erste Zeichen (key nicht leer); label[0] mit NUL-Ende
        let k0 = key[0];
        while let Some(c) = node {
            let l0 = self.nodes[c].label.first().copied().unwrap_or(0);
            if k0 < l0 {
                return Match { node: prev, consumed: 0 };
            } else if k0 == l0 {
                return Match { node: Some(c), consumed: self.match_key(c, key) };
            }
            prev = Some(c);
            node = self.nodes[c].next_sibling;
        }
        Match { node: prev, consumed: 0 }
    }

    fn is_full_match(&self, m: &Match) -> bool {
        m.consumed != 0 && m.consumed >= self.nodes[m.node.expect("Knoten")].label.len()
    }

    fn node_get(&self, n: usize, key: &[u8]) -> Option<&T> {
        if Self::is_empty_str(key) {
            return self.nodes[n].leaves.first();
        }
        let m = self.find_child(n, key);
        if self.is_full_match(&m) {
            self.node_get(m.node.unwrap(), &key[m.consumed..])
        } else {
            None
        }
    }

    fn node_get_if<P: Fn(&T) -> bool>(&self, n: usize, key: &[u8], predicate: &P) -> Option<&T> {
        if Self::is_empty_str(key) {
            return self.nodes[n].leaves.iter().find(|v| predicate(v));
        }
        let m = self.find_child(n, key);
        if self.is_full_match(&m) {
            self.node_get_if(m.node.unwrap(), &key[m.consumed..], predicate)
        } else {
            None
        }
    }

    /// Node::Suggest; liefert die vorgeschlagenen Zeichen (max_length-1 beim
    /// Aufzählen der Kinder) oder None bei Abweichung.
    fn node_suggest(&self, n: usize, prefix: &[u8], max_length: usize) -> Option<Vec<u8>> {
        if Self::is_empty_str(prefix) {
            let mut out = Vec::new();
            let end = max_length.wrapping_sub(1);
            let mut node = self.nodes[n].children;
            while let Some(c) = node {
                if out.len() >= end {
                    break;
                }
                out.push(self.nodes[c].label.first().copied().unwrap_or(0));
                node = self.nodes[c].next_sibling;
            }
            return Some(out);
        }
        let m = self.find_child(n, prefix);
        if m.consumed == 0 {
            return None;
        }
        if self.is_full_match(&m) {
            return self.node_suggest(m.node.unwrap(), &prefix[m.consumed..], max_length);
        }
        let node = m.node.unwrap();
        Some(vec![self.nodes[node].label[m.consumed]])
    }

    fn split(&mut self, n: usize, length: usize) {
        assert!(length > 0);
        assert!(length < self.nodes[n].label.len());
        let rest = self.nodes[n].label[length..].to_vec();
        let node = self.nodes.len();
        let mut nn = Node::new(&rest);
        nn.children = self.nodes[n].children;
        self.nodes.push(nn);
        self.nodes[n].children = Some(node);
        let a = std::mem::take(&mut self.nodes[n].leaves);
        let b = std::mem::take(&mut self.nodes[node].leaves);
        self.nodes[n].leaves = b;
        self.nodes[node].leaves = a;
        self.nodes[n].label.truncate(length);
    }

    fn node_remove_value(&mut self, n: usize, key: &[u8], value: &T) -> bool {
        if Self::is_empty_str(key) {
            let leaves = &mut self.nodes[n].leaves;
            if let Some(pos) = leaves.iter().position(|v| v == value) {
                leaves.remove(pos);
                return true;
            }
            return false;
        }
        let m = self.find_child(n, key);
        self.is_full_match(&m) && self.node_remove_value(m.node.unwrap(), &key[m.consumed..], value)
    }

    fn node_remove_values(&mut self, n: usize, key: &[u8]) {
        if Self::is_empty_str(key) {
            self.nodes[n].leaves.clear();
        } else {
            let m = self.find_child(n, key);
            if self.is_full_match(&m) {
                self.node_remove_values(m.node.unwrap(), &key[m.consumed..]);
            }
        }
    }

    fn visit_values<V: FnMut(&T)>(&self, n: usize, visitor: &mut V) {
        for v in &self.nodes[n].leaves {
            visitor(v);
        }
    }

    fn visit_all_children<V: FnMut(&T)>(&self, n: usize, visitor: &mut V) {
        let mut node = self.nodes[n].children;
        while let Some(c) = node {
            self.visit_values(c, visitor);
            self.visit_all_children(c, visitor);
            node = self.nodes[c].next_sibling;
        }
    }

    fn visit_prefix_children<V: FnMut(&T)>(&self, n: usize, prefix: &[u8], visitor: &mut V) {
        if Self::is_empty_str(prefix) {
            self.visit_all_children(n, visitor);
        } else {
            let mut node = self.nodes[n].children;
            while let Some(c) = node {
                self.visit_prefix_node(c, prefix, visitor);
                node = self.nodes[c].next_sibling;
            }
        }
    }

    fn visit_prefix_node<V: FnMut(&T)>(&self, n: usize, prefix: &[u8], visitor: &mut V) {
        let Some(m) = self.match_prefix(n, prefix) else {
            return;
        };
        if m == prefix.len() {
            self.visit_values(n, visitor);
            self.visit_all_children(n, visitor);
        } else {
            self.visit_prefix_children(n, &prefix[m..], visitor);
        }
    }

    fn node_add(&mut self, n: usize, key: &[u8], value: &T) {
        if Self::is_empty_str(key) {
            self.nodes[n].leaves.insert(0, value.clone());
            return;
        }
        let m = self.find_child(n, key);
        if m.consumed == 0 {
            let node = self.create_leaf(key, value);
            match m.node {
                None => {
                    self.nodes[node].next_sibling = self.nodes[n].children;
                    self.nodes[n].children = Some(node);
                }
                Some(mn) => {
                    self.nodes[node].next_sibling = self.nodes[mn].next_sibling;
                    self.nodes[mn].next_sibling = Some(node);
                }
            }
        } else if self.is_full_match(&m) {
            self.node_add(m.node.unwrap(), &key[m.consumed..], value);
        } else {
            let mn = m.node.unwrap();
            self.split(mn, m.consumed);
            let rest = &key[m.consumed..];
            if Self::is_empty_str(rest) {
                self.nodes[mn].leaves.insert(0, value.clone());
            } else {
                let node = self.create_leaf(rest, value);
                let first_child = self.nodes[mn].children.unwrap();
                let c0 = self.nodes[first_child].label.first().copied().unwrap_or(0);
                if rest[0] < c0 {
                    self.nodes[node].next_sibling = self.nodes[mn].children;
                    self.nodes[mn].children = Some(node);
                } else {
                    assert!(self.nodes[first_child].next_sibling.is_none());
                    self.nodes[first_child].next_sibling = Some(node);
                }
            }
        }
    }

    // ---- öffentliche Schnittstelle (RadixTree) ----

    pub fn get(&self, key: &[u8]) -> Option<&T> {
        self.nodes_get_root(key)
    }

    fn nodes_get_root(&self, key: &[u8]) -> Option<&T> {
        self.node_get(0, key)
    }

    pub fn get_if<P: Fn(&T) -> bool>(&self, key: &[u8], predicate: P) -> Option<&T> {
        self.node_get_if(0, key, &predicate)
    }

    pub fn suggest(&self, prefix: &[u8], max_length: usize) -> Option<Vec<u8>> {
        self.node_suggest(0, prefix, max_length)
    }

    pub fn clear(&mut self) {
        self.nodes.truncate(1);
        self.nodes[0].children = None;
        self.nodes[0].leaves.clear();
    }

    pub fn add(&mut self, key: &[u8], value: &T) {
        self.node_add(0, key, value);
    }

    pub fn remove_key(&mut self, key: &[u8]) {
        self.node_remove_values(0, key);
    }

    pub fn remove(&mut self, key: &[u8], value: &T) -> bool {
        self.node_remove_value(0, key, value)
    }

    pub fn visit_all<V: FnMut(&T)>(&self, mut visitor: V) {
        self.visit_values(0, &mut visitor);
        self.visit_all_children(0, &mut visitor);
    }

    /// Schlüssel/Wert-Paare (VisitAllPairs); Schlüssel = Knotenbeschriftungen aneinandergehängt
    pub fn visit_all_pairs<V: FnMut(&[u8], &T)>(&self, mut visitor: V) {
        fn rec<T: Clone + PartialEq, V: FnMut(&[u8], &T)>(t: &RadixTree<T>, n: usize, prefix: &[u8], visitor: &mut V) {
            let mut key = prefix.to_vec();
            key.extend_from_slice(&t.nodes[n].label);
            let mut node = t.nodes[n].children;
            while let Some(c) = node {
                let mut ck = key.clone();
                ck.extend_from_slice(&t.nodes[c].label);
                for v in &t.nodes[c].leaves {
                    visitor(&ck, v);
                }
                rec(t, c, &key, visitor);
                node = t.nodes[c].next_sibling;
            }
        }
        for v in &self.nodes[0].leaves {
            visitor(b"", v);
        }
        rec(self, 0, b"", &mut visitor);
    }

    pub fn visit_prefix<V: FnMut(&T)>(&self, prefix: &[u8], mut visitor: V) {
        self.visit_prefix_node(0, prefix, &mut visitor);
    }
}
