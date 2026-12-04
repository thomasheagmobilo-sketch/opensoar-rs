// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Engine/Route/AStar.hpp, util/ReservablePriorityQueue.hpp
//
// Die Warteschlange ist std::priority_queue (libc++): push_heap = __sift_up, pop_heap = __floyd_sift_down + __sift_up,
// damit Gleichstände (gleiches f) in genau derselben Reihenfolge aufgelöst werden wie im Original.
// In Engine/Route wird über node_values/node_parents nie iteriert (nur try_emplace/find/clear), die Iterator-Verweise
// des Originals (node_value_iterator) werden durch den Schlüssel ersetzt; daher genügt HashMap.
use std::collections::HashMap;
use std::hash::Hash;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AStarPriorityValue {
    /// Actual edge value
    pub g: u32,
    /// Heuristic cost to goal
    pub h: u32,
}

impl AStarPriorityValue {
    pub const MINMAX_OFFSET: u32 = 134217727;

    pub const fn new(g: u32) -> Self {
        Self { g, h: 0 }
    }

    pub const fn new_gh(g: u32, h: u32) -> Self {
        Self { g, h }
    }

    pub fn adjust<const IS_MIN: bool>(&self) -> Self {
        if IS_MIN {
            *self
        } else {
            Self::new_gh(Self::MINMAX_OFFSET.wrapping_sub(self.g), Self::MINMAX_OFFSET.wrapping_sub(self.h))
        }
    }

    pub fn f(&self) -> u32 {
        self.g.wrapping_add(self.h)
    }

    /// operator+
    pub fn plus(&self, other: &Self) -> Self {
        Self::new_gh(self.g.wrapping_add(other.g), other.h)
    }

    /// operator> (vergleicht nur g)
    pub fn gt(&self, other: &Self) -> bool {
        self.g > other.g
    }
}

#[derive(Clone, Copy, Debug)]
struct NodeValue<Node> {
    priority: AStarPriorityValue,
    key: Node,
}

/// std::priority_queue<NodeValue, vector, Rank> mit libc++-Heap; Rank: x.f() > y.f()
struct CppHeap<Node> {
    v: Vec<NodeValue<Node>>,
}

impl<Node: Copy> CppHeap<Node> {
    fn new() -> Self {
        Self { v: Vec::new() }
    }

    fn comp(x: &NodeValue<Node>, y: &NodeValue<Node>) -> bool {
        x.priority.f() > y.priority.f()
    }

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

    fn push(&mut self, e: NodeValue<Node>) {
        self.v.push(e);
        let n = self.v.len();
        self.sift_up(n);
    }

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

pub struct AStar<Node: Copy + Eq + Hash, const M_MIN: bool = true> {
    node_values: HashMap<Node, AStarPriorityValue>,
    node_parents: HashMap<Node, Node>,
    q: CppHeap<Node>,
    cur: Option<Node>,
}

impl<Node: Copy + Eq + Hash, const M_MIN: bool> AStar<Node, M_MIN> {
    pub const DEFAULT_QUEUE_SIZE: u32 = 1024;

    pub fn new() -> Self {
        Self { node_values: HashMap::new(), node_parents: HashMap::new(), q: CppHeap::new(), cur: None }
    }

    pub fn with_node(node: Node) -> Self {
        let mut a = Self::new();
        a.push(node, node, AStarPriorityValue::new(0));
        a
    }

    pub fn restart(&mut self, node: Node) {
        self.clear();
        self.push(node, node, AStarPriorityValue::new(0));
    }

    pub fn clear(&mut self) {
        self.q.v.clear();
        self.node_parents.clear();
        self.node_values.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.q.v.is_empty()
    }

    pub fn get_node_count(&self) -> u32 {
        self.node_values.len() as u32
    }

    pub fn pop(&mut self) -> Node {
        let cur = self.q.v[0].key;
        self.cur = Some(cur);
        loop {
            self.q.pop();
            if self.q.v.is_empty() {
                break;
            }
            let t = self.q.v[0];
            if !t.priority.gt(&self.node_values[&t.key]) {
                break;
            }
        }
        cur
    }

    pub fn link(&mut self, node: Node, parent: Node, edge_value: &AStarPriorityValue) {
        let v = self.get_node_value(&parent).plus(&edge_value.adjust::<M_MIN>());
        self.push(node, parent, v);
    }

    pub fn get_predecessor(&self, node: &Node) -> Node {
        match self.node_parents.get(node) {
            None => *node,
            Some(p) => *p,
        }
    }

    pub fn reserve(&mut self, _size: u32) {}

    pub fn get_node_value(&self, node: &Node) -> AStarPriorityValue {
        match self.node_values.get(node) {
            None => AStarPriorityValue::new(0),
            Some(v) => *v,
        }
    }

    fn push(&mut self, node: Node, parent: Node, edge_value: AStarPriorityValue) {
        match self.node_values.get_mut(&node) {
            None => {
                self.node_values.insert(node, edge_value);
                self.set_predecessor(node, parent);
            }
            Some(existing) => {
                if existing.gt(&edge_value) {
                    *existing = edge_value;
                    self.set_predecessor(node, parent);
                } else {
                    return;
                }
            }
        }
        self.q.push(NodeValue { priority: edge_value, key: node });
    }

    fn set_predecessor(&mut self, node: Node, parent: Node) {
        self.node_parents.insert(node, parent);
    }
}

impl<Node: Copy + Eq + Hash, const M_MIN: bool> Default for AStar<Node, M_MIN> {
    fn default() -> Self {
        Self::new()
    }
}
