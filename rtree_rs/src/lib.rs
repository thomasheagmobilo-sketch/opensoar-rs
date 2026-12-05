#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Übersetzung von Boost.Geometry (Boost Software License 1.0): boost/geometry/index/rtree.hpp,
// index/detail/rtree/{rstar/{insert,choose_next_node,redistribute_elements}.hpp,visitors/{insert,remove,spatial_query}.hpp},
// index/detail/algorithms/{content,intersection_content,margin,bounds}.hpp, strategies/cartesian/disjoint_segment_box.hpp
//
// Exakte Nachbildung von boost::geometry::index::rtree<Item, rstar<16>> (Boost 1.87) fuer Items mit
// FlatBoundingBox (int-Koordinaten). max=16, min=4, reinserted=4, overlap_cost_threshold=32.
// Der Baum liegt in einem Arena-Vektor, kein unsafe.

pub mod libcxx_algo;

use libcxx_algo::{insertion_sort, nth_element, partial_sort};

const MAX_ELEMENTS: usize = 16;
const MIN_ELEMENTS: usize = 4;
const REINSERTED: usize = 4;

/// FlatBoundingBox: lower_left (min) und upper_right (max), je [x, y].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlatBox {
    pub min: [i32; 2],
    pub max: [i32; 2],
}

impl FlatBox {
    pub fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        FlatBox { min: [x1, y1], max: [x2, y2] }
    }
}

/// Wert im Baum: Kennung und Box (Item::operator== vergleicht beides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: i32,
    pub bx: FlatBox,
}

#[derive(Clone, Copy)]
enum Elem {
    Val(Item),
    Nd(FlatBox, usize),
}

fn elem_bounds(e: &Elem) -> FlatBox {
    match e {
        Elem::Val(v) => v.bx,
        Elem::Nd(b, _) => *b,
    }
}

// index/detail/algorithms/content.hpp: content_box<Box,2>
fn content(b: &FlatBox) -> f64 {
    let dx = b.max[0].wrapping_sub(b.min[0]);
    let dy = b.max[1].wrapping_sub(b.min[1]);
    (dx as f64) * (dy.wrapping_add(0) as f64)
}

// index/detail/algorithms/margin.hpp: simple_margin_for_each_dimension<Box,2>
fn margin(b: &FlatBox) -> f64 {
    let first = b.max[0].wrapping_sub(b.min[0]) as f64;
    (first + b.max[1] as f64) - b.min[1] as f64
}

// strategy/cartesian/expand_box.hpp: je Dimension min/max erweitern
fn expand(b: &mut FlatBox, o: &FlatBox) {
    for d in 0..2 {
        if o.min[d] < b.min[d] {
            b.min[d] = o.min[d];
        }
        if o.max[d] > b.max[d] {
            b.max[d] = o.max[d];
        }
    }
}

// strategies/cartesian/disjoint_box_box.hpp
fn disjoint_box_box(a: &FlatBox, b: &FlatBox) -> bool {
    for d in 0..2 {
        if a.max[d] < b.min[d] {
            return true;
        }
        if a.min[d] > b.max[d] {
            return true;
        }
    }
    false
}

// index/detail/algorithms/intersection_content.hpp
fn intersection_content(a: &FlatBox, b: &FlatBox) -> f64 {
    if !disjoint_box_box(a, b) {
        let r = FlatBox {
            min: [a.min[0].max(b.min[0]), a.min[1].max(b.min[1])],
            max: [a.max[0].min(b.max[0]), a.max[1].min(b.max[1])],
        };
        return content(&r);
    }
    0.0
}

// box_in_box.hpp covered_by
fn covered_by(inner: &FlatBox, outer: &FlatBox) -> bool {
    for d in 0..2 {
        if !(inner.min[d] >= outer.min[d] && inner.max[d] <= outer.max[d]) {
            return false;
        }
    }
    true
}

fn elements_box(es: &[Elem]) -> FlatBox {
    let mut b = elem_bounds(&es[0]);
    for e in &es[1..] {
        expand(&mut b, &elem_bounds(e));
    }
    b
}

fn centroid(b: &FlatBox) -> [i32; 2] {
    [b.min[0].wrapping_add(b.max[0]) / 2, b.min[1].wrapping_add(b.max[1]) / 2]
}

fn comparable_distance(p: [i32; 2], q: [i32; 2]) -> f64 {
    let dx = q[0] as f64 - p[0] as f64;
    let dy = q[1] as f64 - p[1] as f64;
    dy * dy + (dx * dx + 0.0)
}

fn corner_key(e: &Elem, corner: usize, axis: usize) -> i32 {
    let b = elem_bounds(e);
    if corner == 0 { b.min[axis] } else { b.max[axis] }
}

struct Node {
    leaf: bool,
    vals: Vec<Item>,
    kids: Vec<(FlatBox, usize)>,
}

impl Node {
    fn len(&self) -> usize {
        if self.leaf { self.vals.len() } else { self.kids.len() }
    }
    fn elems(&self) -> Vec<Elem> {
        if self.leaf {
            self.vals.iter().map(|v| Elem::Val(*v)).collect()
        } else {
            self.kids.iter().map(|k| Elem::Nd(k.0, k.1)).collect()
        }
    }
    fn set_elems(&mut self, es: &[Elem]) {
        if self.leaf {
            self.vals.clear();
            for e in es {
                if let Elem::Val(v) = e {
                    self.vals.push(*v);
                }
            }
        } else {
            self.kids.clear();
            for e in es {
                if let Elem::Nd(b, n) = e {
                    self.kids.push((*b, *n));
                }
            }
        }
    }
}

/// Zustand eines level_insert-Besuchers (rstar/insert.hpp, visitors/insert.hpp detail::insert).
struct Ins {
    insert_index: usize,
    element: Elem,
    m_level: usize,
    eb: FlatBox,
    parent: Option<usize>,
    child_index: usize,
    level: usize,
    result_relative_level: usize,
    result_elements: Vec<Elem>,
}

pub struct RTree {
    nodes: Vec<Node>,
    root: Option<usize>,
    leafs_level: usize,
    values_count: usize,
}

impl Default for RTree {
    fn default() -> Self {
        Self::new()
    }
}

impl RTree {
    pub fn new() -> Self {
        RTree { nodes: Vec::new(), root: None, leafs_level: 0, values_count: 0 }
    }

    pub fn size(&self) -> usize {
        self.values_count
    }

    pub fn is_empty(&self) -> bool {
        self.values_count == 0
    }

    /// rtree::clear = raw_destroy
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.root = None;
        self.leafs_level = 0;
        self.values_count = 0;
    }

    /// utilities::statistics: Zahl der Ebenen (Blatt-Wurzel = 1), leerer Baum: 1 wie boost.
    pub fn height(&self) -> usize {
        // boost view::depth() + 1: auch beim leeren Baum (leafs_level 0) ergibt das 1
        self.leafs_level + 1
    }

    fn new_node(&mut self, leaf: bool) -> usize {
        self.nodes.push(Node { leaf, vals: Vec::new(), kids: Vec::new() });
        self.nodes.len() - 1
    }

    // ---------------------------------------------------------------- Einfuegen

    /// rtree::insert
    pub fn insert(&mut self, item: Item) {
        if self.root.is_none() {
            let r = self.new_node(true);
            self.root = Some(r);
            self.leafs_level = 0;
            self.values_count = 0;
        }
        self.insert_top(Elem::Val(item), 0);
        self.values_count += 1;
    }

    /// rstar::insert (insert_reinsert_tag), operator() fuer die Wurzel.
    fn insert_top(&mut self, el: Elem, relative_level: usize) {
        let root = self.root.expect("Wurzel");
        let root_is_leaf = self.nodes[root].leaf;
        let mut st = Ins {
            insert_index: 0,
            element: el,
            m_level: self.leafs_level.wrapping_sub(relative_level),
            eb: elem_bounds(&el),
            parent: None,
            child_index: 0,
            level: 0,
            result_relative_level: 0,
            result_elements: Vec::new(),
        };
        self.visit(root, &mut st);
        if !root_is_leaf && !st.result_elements.is_empty() {
            let res = std::mem::take(&mut st.result_elements);
            self.recursive_reinsert(res, st.result_relative_level);
        }
    }

    fn recursive_reinsert(&mut self, elements: Vec<Elem>, relative_level: usize) {
        for el in elements.iter().rev() {
            let root = self.root.expect("Wurzel");
            let mut st = Ins {
                insert_index: 1,
                element: *el,
                m_level: self.leafs_level.wrapping_sub(relative_level),
                eb: elem_bounds(el),
                parent: None,
                child_index: 0,
                level: 0,
                result_relative_level: 0,
                result_elements: Vec::new(),
            };
            self.visit(root, &mut st);
            if st.result_relative_level < self.leafs_level && !st.result_elements.is_empty() {
                let res = std::mem::take(&mut st.result_elements);
                self.recursive_reinsert(res, st.result_relative_level);
            }
        }
    }

    /// rstar::level_insert::operator() (internal_node und leaf, Wert- und Knoten-Elemente)
    #[allow(clippy::if_same_then_else)] // bitgleich zu C++: Zweige wie Original
    fn visit(&mut self, node: usize, st: &mut Ins) {
        let is_value = matches!(st.element, Elem::Val(_));
        if self.nodes[node].leaf {
            // level_insert<..., Value>::operator()(leaf&)
            if let Elem::Val(v) = st.element {
                self.nodes[node].vals.push(v);
            }
            if st.insert_index == 0 {
                self.handle_possible_reinsert_or_split_of_root(node, st);
                self.recalculate_aabb_if_necessary(node, st);
            } else {
                self.handle_possible_split(node, st);
            }
            return;
        }
        if is_value {
            self.traverse(node, st);
            if st.insert_index > 0 && st.level + 1 == st.m_level {
                self.handle_possible_reinsert_or_split_of_root(node, st);
            }
            self.recalculate_aabb_if_necessary(node, st);
        } else if st.level < st.m_level {
            self.traverse(node, st);
            if st.insert_index > 0 && st.level + 1 == st.m_level {
                self.handle_possible_reinsert_or_split_of_root(node, st);
            }
            self.recalculate_aabb_if_necessary(node, st);
        } else {
            if let Elem::Nd(b, n) = st.element {
                self.nodes[node].kids.push((b, n));
            }
            if st.insert_index == 0 {
                self.handle_possible_reinsert_or_split_of_root(node, st);
            } else {
                self.handle_possible_split(node, st);
            }
            self.recalculate_aabb_if_necessary(node, st);
        }
    }

    /// detail::insert::traverse
    fn traverse(&mut self, node: usize, st: &mut Ins) {
        let rel = self.leafs_level - st.level;
        let idx = self.choose_next_node(node, &st.eb, rel);
        let eb = st.eb;
        expand(&mut self.nodes[node].kids[idx].0, &eb);
        let (pb, cb, lb) = (st.parent, st.child_index, st.level);
        st.parent = Some(node);
        st.child_index = idx;
        st.level += 1;
        let child = self.nodes[node].kids[idx].1;
        self.visit(child, st);
        st.parent = pb;
        st.child_index = cb;
        st.level = lb;
    }

    fn handle_possible_reinsert_or_split_of_root(&mut self, node: usize, st: &mut Ins) {
        st.result_relative_level = self.leafs_level - st.level;
        if MAX_ELEMENTS < self.nodes[node].len() {
            if st.parent.is_some() {
                self.remove_elements_to_reinsert(node, st);
            } else {
                self.split(node, st);
            }
        }
    }

    fn handle_possible_split(&mut self, node: usize, st: &mut Ins) {
        if MAX_ELEMENTS < self.nodes[node].len() {
            self.split(node, st);
        }
    }

    fn recalculate_aabb_if_necessary(&mut self, node: usize, st: &mut Ins) {
        if !st.result_elements.is_empty()
            && let Some(p) = st.parent {
                let es = self.nodes[node].elems();
                let b = elements_box(&es);
                self.nodes[p].kids[st.child_index].0 = b;
            }
    }

    /// detail::insert::split
    fn split(&mut self, node: usize, st: &mut Ins) {
        let leaf = self.nodes[node].leaf;
        let n2 = self.new_node(leaf);
        let elems = self.nodes[node].elems();
        let (e1, e2, box1, box2) = redistribute_elements(&elems);
        self.nodes[node].set_elems(&e1);
        self.nodes[n2].set_elems(&e2);
        if let Some(p) = st.parent {
            self.nodes[p].kids[st.child_index].0 = box1;
            self.nodes[p].kids.push((box2, n2));
        } else {
            let new_root = self.new_node(false);
            self.nodes[new_root].kids.push((box1, node));
            self.nodes[new_root].kids.push((box2, n2));
            self.root = Some(new_root);
            self.leafs_level += 1;
        }
    }

    /// rstar::remove_elements_to_reinsert
    fn remove_elements_to_reinsert(&mut self, node: usize, st: &mut Ins) {
        let elems = self.nodes[node].elems();
        let count = MAX_ELEMENTS + 1;
        let reinserted = REINSERTED.min(count - MIN_ELEMENTS);
        let p = st.parent.expect("Elternknoten");
        let node_center = centroid(&self.nodes[p].kids[st.child_index].0);
        let mut sorted: Vec<(f64, Elem)> = Vec::with_capacity(count);
        for e in &elems {
            let c = centroid(&elem_bounds(e));
            sorted.push((comparable_distance(node_center, c), *e));
        }
        partial_sort(&mut sorted, reinserted, |a, b| a.0 > b.0);
        st.result_elements.clear();
        for it in &sorted[..reinserted] {
            st.result_elements.push(it.1);
        }
        let rest: Vec<Elem> = sorted[reinserted..].iter().map(|x| x.1).collect();
        self.nodes[node].set_elems(&rest);
    }

    /// rstar::choose_next_node
    fn choose_next_node(&self, node: usize, indexable: &FlatBox, node_relative_level: usize) -> usize {
        let children = &self.nodes[node].kids;
        if node_relative_level <= 1 {
            choose_by_minimum_overlap_cost(children, indexable)
        } else {
            choose_by_minimum_content_cost(children, indexable)
        }
    }

    // ------------------------------------------------------------------ Entfernen

    /// rtree::remove: liefert die Zahl entfernter Werte (0 oder 1).
    pub fn remove(&mut self, item: &Item) -> usize {
        let root = match self.root {
            None => return 0,
            Some(r) => r,
        };
        let mut rs = Rem {
            value: *item,
            is_value_removed: false,
            underflowed: Vec::new(),
            parent: None,
            child_index: 0,
            level: 0,
            is_underflow: false,
        };
        self.remove_visit(root, &mut rs);
        if rs.is_value_removed {
            self.values_count -= 1;
            1
        } else {
            0
        }
    }

    fn remove_visit(&mut self, node: usize, rs: &mut Rem) {
        if self.nodes[node].leaf {
            let pos = self.nodes[node].vals.iter().position(|v| *v == rs.value);
            if let Some(i) = pos {
                let last = self.nodes[node].vals.pop().expect("Wert");
                if i < self.nodes[node].vals.len() {
                    self.nodes[node].vals[i] = last;
                }
                rs.is_value_removed = true;
            }
            if rs.is_value_removed {
                rs.is_underflow = self.nodes[node].vals.len() < MIN_ELEMENTS;
                if let Some(p) = rs.parent {
                    let mut b = self.nodes[node].vals[0].bx;
                    for v in &self.nodes[node].vals[1..] {
                        expand(&mut b, &v.bx);
                    }
                    self.nodes[p].kids[rs.child_index].0 = b;
                }
            }
            return;
        }
        let mut ci = 0usize;
        while ci < self.nodes[node].kids.len() {
            if covered_by(&rs.value.bx, &self.nodes[node].kids[ci].0) {
                // traverse_apply_visitor
                let (pb, cb, lb) = (rs.parent, rs.child_index, rs.level);
                rs.parent = Some(node);
                rs.child_index = ci;
                rs.level += 1;
                let child = self.nodes[node].kids[ci].1;
                self.remove_visit(child, rs);
                rs.parent = pb;
                rs.child_index = cb;
                rs.level = lb;
                if rs.is_value_removed {
                    break;
                }
            }
            ci += 1;
        }
        if rs.is_value_removed {
            if rs.is_underflow {
                let relative_level = self.leafs_level - rs.level;
                // store_underflowed_node
                let (_, child) = self.nodes[node].kids[ci];
                rs.underflowed.push((relative_level, child));
                let last = self.nodes[node].kids.pop().expect("Kind");
                if ci < self.nodes[node].kids.len() {
                    self.nodes[node].kids[ci] = last;
                }
                rs.is_underflow = self.nodes[node].kids.len() < MIN_ELEMENTS;
            }
            if let Some(p) = rs.parent {
                let es = self.nodes[node].elems();
                let b = elements_box(&es);
                self.nodes[p].kids[rs.child_index].0 = b;
            } else {
                self.reinsert_removed_nodes_elements(rs);
                if self.nodes[node].kids.len() <= 1 {
                    if self.nodes[node].kids.is_empty() {
                        self.root = None;
                    } else {
                        self.root = Some(self.nodes[node].kids[0].1);
                    }
                    self.leafs_level -= 1;
                }
            }
        }
    }

    fn reinsert_removed_nodes_elements(&mut self, rs: &mut Rem) {
        let list = rs.underflowed.clone();
        for &(rel, nd) in list.iter().rev() {
            let elems = self.nodes[nd].elems();
            for e in elems {
                self.insert_top(e, rel - 1);
            }
        }
    }

    // --------------------------------------------------------------------- Abfrage

    /// spatial_query / spatial_query_incremental: Tiefensuche in Kindreihenfolge.
    /// `node_pred` prueft Kind-Boxen innerer Knoten, `value_pred` die Werte in den Blaettern.
    pub fn query<N, V>(&self, mut node_pred: N, mut value_pred: V) -> Vec<Item>
    where
        N: FnMut(&FlatBox) -> bool,
        V: FnMut(&Item) -> bool,
    {
        let mut out = Vec::new();
        if let Some(r) = self.root {
            self.query_rec(r, &mut node_pred, &mut value_pred, &mut out);
        }
        out
    }

    fn query_rec<N, V>(&self, node: usize, np: &mut N, vp: &mut V, out: &mut Vec<Item>)
    where
        N: FnMut(&FlatBox) -> bool,
        V: FnMut(&Item) -> bool,
    {
        let n = &self.nodes[node];
        if n.leaf {
            for v in &n.vals {
                if vp(v) {
                    out.push(*v);
                }
            }
        } else {
            for k in &n.kids {
                if np(&k.0) {
                    self.query_rec(k.1, np, vp, out);
                }
            }
        }
    }

    /// bgi::intersects(Box)
    pub fn query_intersects_box(&self, q: &FlatBox) -> Vec<Item> {
        self.query(|b| !disjoint_box_box(b, q), |v| !disjoint_box_box(&v.bx, q))
    }

    /// bgi::intersects(Segment)
    pub fn query_intersects_segment(&self, p0: [i32; 2], p1: [i32; 2]) -> Vec<Item> {
        self.query(
            |b| !disjoint_segment_box(p0, p1, b),
            |v| !disjoint_segment_box(p0, p1, &v.bx),
        )
    }
}

struct Rem {
    value: Item,
    is_value_removed: bool,
    underflowed: Vec<(usize, usize)>,
    parent: Option<usize>,
    child_index: usize,
    level: usize,
    is_underflow: bool,
}

// ---------------------------------------------------------------- choose_next_node

fn choose_by_minimum_content_cost(children: &[(FlatBox, usize)], indexable: &FlatBox) -> usize {
    let mut choosen_index = 0usize;
    let mut smallest_content_diff = f64::MAX;
    let mut smallest_content = f64::MAX;
    for (i, ch) in children.iter().enumerate() {
        let mut box_exp = ch.0;
        expand(&mut box_exp, indexable);
        let c = content(&box_exp);
        let content_diff = c - content(&ch.0);
        if content_diff < smallest_content_diff || (content_diff == smallest_content_diff && c < smallest_content) {
            smallest_content_diff = content_diff;
            smallest_content = c;
            choosen_index = i;
        }
    }
    choosen_index
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
fn choose_by_minimum_overlap_cost(children: &[(FlatBox, usize)], indexable: &FlatBox) -> usize {
    const OVERLAP_COST_THRESHOLD: usize = 32;
    let children_count = children.len();
    let mut min_content_diff = f64::MAX;
    let mut min_content = f64::MAX;
    let mut choosen_index = 0usize;
    let mut contents: Vec<(f64, f64, usize)> = Vec::with_capacity(children_count); // (content_diff, content, i)
    for (i, ch) in children.iter().enumerate() {
        let mut box_exp = ch.0;
        expand(&mut box_exp, indexable);
        let c = content(&box_exp);
        let content_diff = c - content(&ch.0);
        contents.push((content_diff, c, i));
        if content_diff < min_content_diff || (content_diff == min_content_diff && c < min_content) {
            min_content_diff = content_diff;
            min_content = c;
            choosen_index = i;
        }
    }
    if min_content_diff < -f64::EPSILON || f64::EPSILON < min_content_diff {
        let mut first_n = children_count;
        if 0 < OVERLAP_COST_THRESHOLD && OVERLAP_COST_THRESHOLD < children_count {
            first_n = OVERLAP_COST_THRESHOLD;
            nth_element(&mut contents, first_n, |p1, p2| {
                p1.0 < p2.0 || (p1.0 == p2.0 && p1.1 < p2.1)
            });
        }
        choosen_index = choose_by_minimum_overlap_cost_first_n(children, indexable, first_n, &contents);
    }
    choosen_index
}

#[allow(clippy::manual_range_contains)] // bitgleich zu C++: NaN-Verhalten von x<a||x>b
#[allow(clippy::needless_range_loop)] // bitgleich zu C++: Indexschleife wie Original
fn choose_by_minimum_overlap_cost_first_n(
    children: &[(FlatBox, usize)],
    indexable: &FlatBox,
    first_n: usize,
    contents: &[(f64, f64, usize)],
) -> usize {
    let children_count = children.len();
    let mut choosen_index = 0usize;
    let mut smallest_overlap_diff = f64::MAX;
    let mut smallest_content_diff = f64::MAX;
    let mut smallest_content = f64::MAX;
    for first_i in 0..first_n {
        let i = contents[first_i].2;
        let c = contents[first_i].1;
        let content_diff = contents[first_i].0;
        let ch_i = &children[i];
        let mut box_exp = ch_i.0;
        expand(&mut box_exp, indexable);
        let mut overlap_diff = 0.0f64;
        for j in 0..children_count {
            if i != j {
                let ch_j = &children[j];
                let overlap_exp = intersection_content(&box_exp, &ch_j.0);
                if overlap_exp < -f64::EPSILON || f64::EPSILON < overlap_exp {
                    overlap_diff += overlap_exp - intersection_content(&ch_i.0, &ch_j.0);
                }
            }
        }
        if overlap_diff < smallest_overlap_diff
            || (overlap_diff == smallest_overlap_diff
                && (content_diff < smallest_content_diff
                    || (content_diff == smallest_content_diff && c < smallest_content)))
        {
            smallest_overlap_diff = overlap_diff;
            smallest_content_diff = content_diff;
            smallest_content = c;
            choosen_index = i;
        }
    }
    choosen_index
}

// ------------------------------------------------------- rstar::redistribute_elements

/// choose_split_axis_and_index_for_corner: (index, sum_of_margins, smallest_overlap, smallest_content)
fn for_corner(elements: &[Elem], corner: usize, axis: usize) -> (usize, f64, f64, f64) {
    let mut copy: Vec<Elem> = elements.to_vec();
    let index_first = MIN_ELEMENTS;
    let index_last = MAX_ELEMENTS - MIN_ELEMENTS + 2;
    // std::sort bei 17 Elementen: libc++ __insertion_sort (stabil)
    insertion_sort(&mut copy, |a, b| corner_key(a, corner, axis) < corner_key(b, corner, axis));
    let mut choosen_index = index_first;
    let mut sum_of_margins = 0.0f64;
    let mut smallest_overlap = f64::MAX;
    let mut smallest_content = f64::MAX;
    for i in index_first..index_last {
        let box1 = elements_box(&copy[..i]);
        let box2 = elements_box(&copy[i..]);
        sum_of_margins += margin(&box1) + margin(&box2);
        let ovl = intersection_content(&box1, &box2);
        let con = content(&box1) + content(&box2);
        if ovl < smallest_overlap || (ovl == smallest_overlap && con <= smallest_content) {
            choosen_index = i;
            smallest_overlap = ovl;
            smallest_content = con;
        }
    }
    (choosen_index, sum_of_margins, smallest_overlap, smallest_content)
}

/// choose_split_axis_and_index_for_axis: (corner, index, sum_of_margins, overlap, content)
fn for_axis(elements: &[Elem], axis: usize) -> (usize, usize, f64, f64, f64) {
    let (index1, som1, ovl1, con1) = for_corner(elements, 0, axis);
    let (index2, som2, ovl2, con2) = for_corner(elements, 1, axis);
    let sum_of_margins = som1 + som2;
    if ovl1 < ovl2 || (ovl1 == ovl2 && con1 <= con2) {
        (0, index1, sum_of_margins, ovl1, con1)
    } else {
        (1, index2, sum_of_margins, ovl2, con2)
    }
}

fn redistribute_elements(elems: &[Elem]) -> (Vec<Elem>, Vec<Elem>, FlatBox, FlatBox) {
    let mut elements_copy: Vec<Elem> = elems.to_vec();
    // choose_split_axis_and_index<Box,2>: Achse 0 zuerst, Achse 1 nur bei strikt kleinerer Randsumme
    let (corner0, index0, som0, _o0, _c0) = for_axis(&elements_copy, 0);
    let mut split_axis = 0usize;
    let mut split_corner = corner0;
    let mut split_index = index0;
    let mut smallest_sum_of_margins = som0;
    let (corner1, index1, som1, _o1, _c1) = for_axis(&elements_copy, 1);
    if som1 < smallest_sum_of_margins {
        split_axis = 1;
        split_corner = corner1;
        split_index = index1;
        smallest_sum_of_margins = som1;
    }
    let _ = smallest_sum_of_margins;
    // rstar::nth_element auf der unsortierten Kopie
    nth_element(&mut elements_copy, split_index, |a, b| {
        corner_key(a, split_corner, split_axis) < corner_key(b, split_corner, split_axis)
    });
    let e1: Vec<Elem> = elements_copy[..split_index].to_vec();
    let e2: Vec<Elem> = elements_copy[split_index..].to_vec();
    let box1 = elements_box(&e1);
    let box2 = elements_box(&e2);
    (e1, e2, box1, box2)
}

// ----------------------------------------------- strategy::disjoint::segment_box

/// compute_tmin_tmax_per_dim<I>: (ti_min, ti_max, diff), RelativeDistance = long long
fn tmin_tmax_per_dim(p0: [i32; 2], p1: [i32; 2], b: &FlatBox, i: usize) -> (i64, i64, i64) {
    let c_p0 = p0[i] as i64;
    let c_p1 = p1[i] as i64;
    let c_b_min = b.min[i] as i64;
    let c_b_max = b.max[i] as i64;
    if p1[i] >= p0[i] {
        (c_b_min.wrapping_sub(c_p0), c_b_max.wrapping_sub(c_p0), c_p1.wrapping_sub(c_p0))
    } else {
        (c_p0.wrapping_sub(c_b_max), c_p0.wrapping_sub(c_b_min), c_p0.wrapping_sub(c_p1))
    }
}

fn sign(v: i64) -> i64 {
    if v > 0 { 1 } else if v < 0 { -1 } else { 0 }
}

/// strategy::disjoint::segment_box::apply (true = disjunkt). Rechnet wie Boost mit long long.
pub fn disjoint_segment_box(p0: [i32; 2], p1: [i32; 2], b: &FlatBox) -> bool {
    // Dimension 0
    let (mut t_min_first, mut t_max_first, diff) = tmin_tmax_per_dim(p0, p1, b, 0);
    if diff == 0 {
        if t_min_first == 0 {
            t_min_first = -1;
        }
        if t_max_first == 0 {
            t_max_first = 1;
        }
        if sign(t_min_first) * sign(t_max_first) > 0 {
            return true;
        }
    }
    if t_min_first > diff || t_max_first < 0 {
        return true;
    }
    let mut t_min_second = diff;
    let mut t_max_second = diff;
    // Dimension 1
    let (ti_min, ti_max, diff1) = tmin_tmax_per_dim(p0, p1, b, 1);
    if diff1 == 0
        && ((t_min_second == 0 && t_min_first > ti_max)
            || (t_max_second == 0 && t_max_first < ti_min)
            || (sign(ti_min) * sign(ti_max) > 0))
        {
            return true;
        }
    let t_min_x_diff = t_min_first.wrapping_mul(diff1);
    let t_max_x_diff = t_max_first.wrapping_mul(diff1);
    if t_min_x_diff > ti_max.wrapping_mul(t_min_second) || t_max_x_diff < ti_min.wrapping_mul(t_max_second) {
        return true;
    }
    if ti_min.wrapping_mul(t_min_second) > t_min_x_diff {
        t_min_first = ti_min;
        t_min_second = diff1;
    }
    if ti_max.wrapping_mul(t_max_second) < t_max_x_diff {
        t_max_first = ti_max;
        t_max_second = diff1;
    }
    let _ = t_max_second;
    if t_min_first > t_min_second || t_max_first < 0 {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(id: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> Item {
        Item { id, bx: FlatBox::new(x1, y1, x2, y2) }
    }

    #[test]
    fn insert_query_remove() {
        let mut t = RTree::new();
        for i in 0..200 {
            t.insert(it(i, i % 10, i / 10, i % 10 + 1, i / 10 + 1));
        }
        assert_eq!(t.size(), 200);
        assert!(t.height() >= 2);
        let hits = t.query_intersects_box(&FlatBox::new(0, 0, 1, 1));
        assert!(hits.iter().any(|h| h.id == 0));
        for i in 0..200 {
            assert_eq!(t.remove(&it(i, i % 10, i / 10, i % 10 + 1, i / 10 + 1)), 1);
        }
        assert_eq!(t.size(), 0);
        assert_eq!(t.remove(&it(0, 0, 0, 1, 1)), 0);
    }

    #[test]
    fn segment_diagonal() {
        let b = FlatBox::new(2, 2, 4, 4);
        assert!(!disjoint_segment_box([0, 0], [6, 6], &b));
        assert!(disjoint_segment_box([0, 6], [6, 7], &b));
    }
}
