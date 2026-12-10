// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use std::collections::hash_map::{Entry, HashMap};
use std::hash::Hash;
use std::ops::Add;

use super::key_hash::KeyBuildHasher;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge<Node, Value> {
    pub parent: Node,
    pub value: Value,
}

impl<Node, Value> Edge<Node, Value> {
    pub const fn new(parent: Node, value: Value) -> Self {
        Self { parent, value }
    }
}

#[derive(Clone, Copy, Debug)]
struct QueueEntry<Node, Value> {
    value: Value,
    node: Node,
}

/// Prioritaetswarteschlange exakt wie libc++ `std::priority_queue`
/// (`push_heap` = `__sift_up`, `pop_heap` = `__floyd_sift_down` + `__sift_up`),
/// damit Gleichstaende in derselben Reihenfolge aufgeloest werden.
/// Vergleich wie `Rank`: `x.edge_value > y.edge_value`.
struct CppHeap<Node, Value> {
    v: Vec<QueueEntry<Node, Value>>,
}

impl<Node: Copy, Value: Ord + Copy> CppHeap<Node, Value> {
    fn new() -> Self {
        Self { v: Vec::new() }
    }

    fn comp(x: &QueueEntry<Node, Value>, y: &QueueEntry<Node, Value>) -> bool {
        x.value > y.value
    }

    fn clear(&mut self) {
        self.v.clear();
    }

    fn is_empty(&self) -> bool {
        self.v.is_empty()
    }

    fn len(&self) -> usize {
        self.v.len()
    }

    fn reserve(&mut self, n: usize) {
        self.v.reserve(n);
    }

    fn top(&self) -> &QueueEntry<Node, Value> {
        &self.v[0]
    }

    /// `__sift_up(first, first + len, comp, len)`
    fn sift_up(&mut self, len: usize) {
        if len > 1 {
            let mut l = (len - 2) / 2;
            let mut last = len - 1;
            if Self::comp(&self.v[l], &self.v[last]) {
                let t = self.v[last];
                loop {
                    self.v[last] = self.v[l];
                    last = l;
                    if l == 0 {
                        break;
                    }
                    l = (l - 1) / 2;
                    if !Self::comp(&self.v[l], &t) {
                        break;
                    }
                }
                self.v[last] = t;
            }
        }
    }

    fn push(&mut self, e: QueueEntry<Node, Value>) {
        self.v.push(e);
        let n = self.v.len();
        self.sift_up(n);
    }

    /// `__floyd_sift_down`, liefert den Index der Luecke.
    fn floyd_sift_down(&mut self, len: usize) -> usize {
        let mut hole = 0usize;
        let mut child_i = 0usize;
        let mut child = 0usize;
        loop {
            child_i += child + 1;
            child = 2 * child + 1;
            if child + 1 < len && Self::comp(&self.v[child_i], &self.v[child_i + 1]) {
                child_i += 1;
                child += 1;
            }
            self.v[hole] = self.v[child_i];
            hole = child_i;
            if child > (len - 2) / 2 {
                return hole;
            }
        }
    }

    /// `std::priority_queue::pop()`: `pop_heap` + `pop_back`.
    fn pop(&mut self) {
        let len = self.v.len();
        if len > 1 {
            let top = self.v[0];
            let hole = self.floyd_sift_down(len);
            let last = len - 1;
            if hole == last {
                self.v[hole] = top;
            } else {
                self.v[hole] = self.v[last];
                let h = hole + 1;
                self.v[last] = top;
                self.sift_up(h);
            }
        }
        self.v.pop();
    }
}

pub struct Dijkstra<Node, Value = u32>
where
    Node: Copy + Eq + Hash,
    Value: Ord + Copy + Default + Add<Output = Value>,
{
    edges: HashMap<Node, Edge<Node, Value>, KeyBuildHasher>,
    /// Einfuegereihenfolge neuer Knoten (fuer die libc++-`unordered_map`-Simulation)
    insertion_log: Vec<Node>,
    queue: CppHeap<Node, Value>,
    current_value: Value,
}

impl<Node, Value> Dijkstra<Node, Value>
where
    Node: Copy + Eq + Hash,
    Value: Ord + Copy + Default + Add<Output = Value>,
{
    #[allow(clippy::new_without_default)] // API 1:1 zu C++-Konstruktor
    pub fn new() -> Self {
        Self {
            edges: HashMap::with_capacity_and_hasher(4093, KeyBuildHasher::default()),
            insertion_log: Vec::new(),
            queue: CppHeap::new(),
            current_value: Value::default(),
        }
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.edges.clear();
        self.insertion_log.clear();
        self.current_value = Value::default();
    }

    /// Knoten in der Reihenfolge, in der sie neu in die Kantentabelle kamen
    pub fn insertion_log(&self) -> &[Node] {
        &self.insertion_log
    }

    pub fn get_edge_map(&self) -> &HashMap<Node, Edge<Node, Value>, KeyBuildHasher> {
        &self.edges
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn get_queue_size(&self) -> usize {
        self.queue.len()
    }

    pub fn set_current_value(&mut self, value: Value) {
        self.current_value = value;
    }

    pub fn pop(&mut self) -> Node {
        let node = self.queue.top().node;
        let current = self.edges.get(&node).expect("missing dijkstra edge").value;
        self.current_value = current;

        loop {
            self.queue.pop();
            let stale = if self.queue.is_empty() {
                false
            } else {
                let top = self.queue.top();
                self.edges.get(&top.node).expect("missing dijkstra edge").value < top.value
            };
            if !stale {
                break;
            }
        }

        node
    }

    pub fn link(&mut self, node: Node, parent: Node, edge_value: Value) -> bool {
        let value = self.current_value + edge_value;
        self.push(node, parent, value)
    }

    pub fn get_predecessor(&self, node: Node) -> Node {
        match self.edges.get(&node) {
            Some(edge) => edge.parent,
            None => node,
        }
    }

    pub fn reserve(&mut self, size: usize) {
        self.queue.reserve(size);
    }

    fn push(&mut self, node: Node, parent: Node, edge_value: Value) -> bool {
        match self.edges.entry(node) {
            Entry::Occupied(mut slot) => {
                if slot.get().value > edge_value {
                    slot.insert(Edge::new(parent, edge_value));
                } else {
                    return false;
                }
            }
            Entry::Vacant(slot) => {
                self.insertion_log.push(node);
                slot.insert(Edge::new(parent, edge_value));
            }
        }

        self.queue.push(QueueEntry {
            value: edge_value,
            node,
        });
        true
    }
}
