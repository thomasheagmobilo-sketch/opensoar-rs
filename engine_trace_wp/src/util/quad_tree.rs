// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Übersetzung von util/QuadTree.hxx (Arena statt Zeiger; Handles sind Indizes).
//! Reihenfolgen (Blattliste: Kopf-Einfügen, Buckets 0..3, Iteration über
//! FindFirstLeafBucket/FindNextLeafBucket) sind wie im Original.

pub type PositionType = i32;
pub type DistanceType = u32;

pub const SPLIT_THRESHOLD: u32 = 16;

pub const fn max_distance() -> DistanceType {
    u32::MAX
}

/// Square(distance_type): unsigned, 32 Bit umlaufend
pub const fn square_u(x: DistanceType) -> DistanceType {
    x.wrapping_mul(x)
}

/// Square(position_type): int-Produkt, in unsigned umgewandelt
pub const fn square_i(x: PositionType) -> DistanceType {
    x.wrapping_mul(x) as u32
}

pub trait QuadAccessor<T> {
    fn get_x(value: &T) -> PositionType;
    fn get_y(value: &T) -> PositionType;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: PositionType,
    pub y: PositionType,
}

impl Point {
    pub const fn new(x: PositionType, y: PositionType) -> Self {
        Self { x, y }
    }

    pub const fn square_distance_to(&self, other: &Point) -> DistanceType {
        square_i(other.x.wrapping_sub(self.x)).wrapping_add(square_i(other.y.wrapping_sub(self.y)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rectangle {
    pub left: PositionType,
    pub top: PositionType,
    pub right: PositionType,
    pub bottom: PositionType,
}

impl Rectangle {
    pub const fn new(left: PositionType, top: PositionType, right: PositionType, bottom: PositionType) -> Self {
        Self { left, top, right, bottom }
    }

    pub const fn is_empty(&self) -> bool {
        self.left == self.right || self.top == self.bottom
    }

    pub fn clear(&mut self) {
        self.left = 0;
        self.top = 0;
        self.right = 0;
        self.bottom = 0;
    }

    pub const fn can_split(&self) -> bool {
        self.left.wrapping_add(2) <= self.right && self.top.wrapping_add(2) <= self.bottom
    }

    pub const fn get_middle(&self) -> Point {
        Point::new(self.left.wrapping_add(self.right) / 2, self.top.wrapping_add(self.bottom) / 2)
    }

    pub const fn is_inside(&self, point: &Point) -> bool {
        point.x >= self.left && point.x <= self.right && point.y >= self.top && point.y <= self.bottom
    }

    pub fn set(&mut self, point: &Point) {
        self.left = point.x;
        self.right = point.x;
        self.top = point.y;
        self.bottom = point.y;
    }

    pub fn scan(&mut self, point: &Point) {
        if point.x < self.left {
            self.left = point.x;
        }
        if point.x > self.right {
            self.right = point.x;
        }
        if point.y < self.top {
            self.top = point.y;
        }
        if point.y > self.bottom {
            self.bottom = point.y;
        }
    }

    pub const fn horizontal_distance_to(&self, other: &Point) -> DistanceType {
        if other.x < self.left {
            self.left.wrapping_sub(other.x) as u32
        } else if other.x > self.right {
            other.x.wrapping_sub(self.right) as u32
        } else {
            0
        }
    }

    pub const fn vertical_distance_to(&self, other: &Point) -> DistanceType {
        if other.y < self.top {
            self.top.wrapping_sub(other.y) as u32
        } else if other.y > self.bottom {
            other.y.wrapping_sub(self.bottom) as u32
        } else {
            0
        }
    }

    pub const fn square_distance_to(&self, other: &Point) -> DistanceType {
        square_u(self.horizontal_distance_to(other)).wrapping_add(square_u(self.vertical_distance_to(other)))
    }

    pub const fn is_within_square_range(&self, other: &Point, square_range: DistanceType) -> bool {
        self.square_distance_to(other) <= square_range
    }

    /// Rectangle::Split: liefert (x, y) und verkleinert das Rechteck.
    pub fn split(&mut self, point: &Point) -> (bool, bool) {
        let middle = self.get_middle();
        let x = point.x >= middle.x;
        let y = point.y >= middle.y;
        if x {
            self.left = middle.x;
        } else {
            self.right = middle.x;
        }
        if y {
            self.top = middle.y;
        } else {
            self.bottom = middle.y;
        }
        (x, y)
    }
}

fn top_left(r: &Rectangle, m: &Point) -> Rectangle {
    Rectangle::new(r.left, r.top, m.x, m.y)
}
fn top_right(r: &Rectangle, m: &Point) -> Rectangle {
    Rectangle::new(m.x, r.top, r.right, m.y)
}
fn bottom_left(r: &Rectangle, m: &Point) -> Rectangle {
    Rectangle::new(r.left, m.y, m.x, r.bottom)
}
fn bottom_right(r: &Rectangle, m: &Point) -> Rectangle {
    Rectangle::new(m.x, m.y, r.right, r.bottom)
}

/// Handle eines Blattes (entspricht dem Zeiger auf Leaf/T im Original).
pub type LeafId = usize;

/// Entspricht QuadTree::const_iterator (bucket + leaf; beide None = end()).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QtIter {
    pub bucket: Option<usize>,
    pub leaf: Option<LeafId>,
}

impl QtIter {
    pub const fn end() -> Self {
        Self { bucket: None, leaf: None }
    }
}

struct Leaf<T> {
    next: Option<LeafId>,
    value: T,
}

#[derive(Clone, Copy, Default)]
struct Bucket {
    parent: Option<usize>,
    /// Index des ersten der 4 aufeinanderfolgenden Kind-Buckets
    children: Option<usize>,
    head: Option<LeafId>,
    size: u32,
}

pub struct QuadTree<T, A: QuadAccessor<T>> {
    leaves: Vec<Option<Leaf<T>>>,
    free_leaves: Vec<LeafId>,
    buckets: Vec<Bucket>,
    free_quads: Vec<usize>,
    bounds: Rectangle,
    _a: std::marker::PhantomData<A>,
}

const ROOT: usize = 0;

impl<T, A: QuadAccessor<T>> Default for QuadTree<T, A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, A: QuadAccessor<T>> QuadTree<T, A> {
    pub fn new() -> Self {
        Self {
            leaves: Vec::new(),
            free_leaves: Vec::new(),
            buckets: vec![Bucket::default()],
            free_quads: Vec::new(),
            bounds: Rectangle::default(),
            _a: std::marker::PhantomData,
        }
    }

    pub fn get_position(value: &T) -> Point {
        Point::new(A::get_x(value), A::get_y(value))
    }

    fn leaf(&self, id: LeafId) -> &Leaf<T> {
        self.leaves[id].as_ref().expect("Leaf existiert")
    }

    fn leaf_mut(&mut self, id: LeafId) -> &mut Leaf<T> {
        self.leaves[id].as_mut().expect("Leaf existiert")
    }

    fn leaf_position(&self, id: LeafId) -> Point {
        Self::get_position(&self.leaf(id).value)
    }

    fn alloc_leaf(&mut self, value: T) -> LeafId {
        let l = Leaf { next: None, value };
        if let Some(id) = self.free_leaves.pop() {
            self.leaves[id] = Some(l);
            id
        } else {
            self.leaves.push(Some(l));
            self.leaves.len() - 1
        }
    }

    fn free_leaf(&mut self, id: LeafId) -> T {
        let l = self.leaves[id].take().expect("Leaf existiert");
        self.free_leaves.push(id);
        l.value
    }

    // ---- LeafList (je Bucket) ----

    fn list_add(&mut self, b: usize, id: LeafId) {
        let head = self.buckets[b].head;
        self.leaf_mut(id).next = head;
        self.buckets[b].head = Some(id);
        self.buckets[b].size += 1;
    }

    fn list_remove(&mut self, b: usize, id: LeafId) {
        assert!(self.buckets[b].size > 0);
        let mut prev: Option<LeafId> = None;
        let mut cur = self.buckets[b].head;
        while cur != Some(id) {
            let c = cur.expect("Leaf in Liste");
            prev = Some(c);
            cur = self.leaf(c).next;
        }
        let next = self.leaf(id).next;
        match prev {
            None => self.buckets[b].head = next,
            Some(p) => self.leaf_mut(p).next = next,
        }
        self.buckets[b].size -= 1;
    }

    fn list_pop(&mut self, b: usize) -> LeafId {
        let id = self.buckets[b].head.expect("nicht leer");
        self.buckets[b].head = self.leaf(id).next;
        self.buckets[b].size -= 1;
        id
    }

    fn list_clear(&mut self, b: usize) {
        let mut cur = self.buckets[b].head;
        while let Some(id) = cur {
            cur = self.leaf(id).next;
            self.free_leaf(id);
        }
        self.buckets[b].head = None;
        self.buckets[b].size = 0;
    }

    fn list_erase_if<P: FnMut(&T) -> bool>(&mut self, b: usize, predicate: &mut P) {
        let mut prev: Option<LeafId> = None;
        let mut cur = self.buckets[b].head;
        while let Some(id) = cur {
            let next = self.leaf(id).next;
            if predicate(&self.leaf(id).value) {
                assert!(self.buckets[b].size > 0);
                self.buckets[b].size -= 1;
                match prev {
                    None => self.buckets[b].head = next,
                    Some(p) => self.leaf_mut(p).next = next,
                }
                self.free_leaf(id);
            } else {
                prev = Some(id);
            }
            cur = next;
        }
    }

    fn list_move_all_from(&mut self, b: usize, other: usize) {
        let Some(other_head) = self.buckets[other].head else {
            return;
        };
        let mut last = other_head;
        while let Some(n) = self.leaf(last).next {
            last = n;
        }
        let head = self.buckets[b].head;
        self.leaf_mut(last).next = head;
        self.buckets[b].head = Some(other_head);
        self.buckets[b].size += self.buckets[other].size;
        self.buckets[other].head = None;
        self.buckets[other].size = 0;
    }

    fn list_find_pointer(&self, b: usize, id: LeafId) -> LeafId {
        let mut i = self.buckets[b].head;
        loop {
            let c = i.expect("Zeiger in Liste");
            if c == id {
                return c;
            }
            i = self.leaf(c).next;
        }
    }

    fn list_find_nearest_if<P: FnMut(&T) -> bool>(
        &self,
        b: usize,
        location: &Point,
        square_range: DistanceType,
        predicate: &mut P,
    ) -> (Option<LeafId>, DistanceType) {
        let mut nearest: Option<LeafId> = None;
        let mut nearest_sq = square_range;
        let mut i = self.buckets[b].head;
        while let Some(id) = i {
            let l = self.leaf(id);
            i = l.next;
            if !predicate(&l.value) {
                continue;
            }
            let sq = Self::get_position(&l.value).square_distance_to(location);
            if sq <= nearest_sq {
                nearest_sq = sq;
                nearest = Some(id);
            }
        }
        (nearest, nearest_sq)
    }

    fn list_visit_within_range<V: FnMut(&T)>(&self, b: usize, location: &Point, square_range: DistanceType, visitor: &mut V) {
        let mut i = self.buckets[b].head;
        while let Some(id) = i {
            let l = self.leaf(id);
            i = l.next;
            if Self::get_position(&l.value).square_distance_to(location) <= square_range {
                visitor(&l.value);
            }
        }
    }

    // ---- Bucket ----

    fn bucket_is_splitted(&self, b: usize) -> bool {
        self.buckets[b].children.is_some()
    }

    fn bucket_is_empty(&self, b: usize) -> bool {
        self.buckets[b].children.is_none() && self.buckets[b].head.is_none()
    }

    fn bucket_get_size(&self, b: usize) -> u32 {
        match self.buckets[b].children {
            Some(c) => (0..4).map(|i| self.bucket_get_size(c + i)).fold(0u32, |a, x| a.wrapping_add(x)),
            None => self.buckets[b].size,
        }
    }

    fn new_quad(&mut self, parent: usize) -> usize {
        let nb = Bucket { parent: Some(parent), children: None, head: None, size: 0 };
        if let Some(base) = self.free_quads.pop() {
            for i in 0..4 {
                self.buckets[base + i] = nb;
            }
            base
        } else {
            let base = self.buckets.len();
            for _ in 0..4 {
                self.buckets.push(nb);
            }
            base
        }
    }

    fn bucket_clear(&mut self, b: usize) {
        if let Some(c) = self.buckets[b].children {
            for i in 0..4 {
                self.bucket_clear(c + i);
            }
            self.free_quads.push(c);
            self.buckets[b].children = None;
        } else {
            self.list_clear(b);
        }
    }

    fn bucket_split(&mut self, b: usize, middle: Point) {
        assert!(!self.bucket_is_splitted(b));
        let c = self.new_quad(b);
        self.buckets[b].children = Some(c);
        while self.buckets[b].head.is_some() {
            let id = self.list_pop(b);
            let pos = self.leaf_position(id);
            let bi = c + ((((pos.y >= middle.y) as usize) << 1) | (pos.x >= middle.x) as usize);
            assert!(!self.bucket_is_splitted(bi));
            self.list_add(bi, id);
        }
    }

    fn bucket_add(&mut self, b: usize, bounds: &mut Rectangle, id: LeafId) {
        if let Some(c) = self.buckets[b].children {
            let pos = self.leaf_position(id);
            assert!(bounds.is_inside(&pos));
            let (x, y) = bounds.split(&pos);
            let child = c + (((y as usize) << 1) | x as usize);
            self.bucket_add(child, bounds, id);
        } else {
            self.list_add(b, id);
            if self.buckets[b].size > SPLIT_THRESHOLD && bounds.can_split() {
                self.bucket_split(b, bounds.get_middle());
            }
        }
    }

    fn bucket_erase_if<P: FnMut(&T) -> bool>(&mut self, b: usize, predicate: &mut P) {
        self.list_erase_if(b, predicate);
        if let Some(c) = self.buckets[b].children {
            for i in 0..4 {
                self.bucket_erase_if(c + i, predicate);
            }
        }
    }

    fn bucket_scan(&mut self, b: usize, bounds: &mut Rectangle) {
        assert!(self.buckets[b].parent.is_none());
        assert!(!self.bucket_is_splitted(b));
        let Some(first) = self.buckets[b].head else {
            bounds.clear();
            return;
        };
        bounds.set(&self.leaf_position(first));
        let mut leaf = self.leaf(first).next;
        while let Some(id) = leaf {
            bounds.scan(&self.leaf_position(id));
            leaf = self.leaf(id).next;
        }
    }

    fn bucket_flatten(&mut self, b: usize) {
        let Some(c) = self.buckets[b].children else {
            return;
        };
        for i in 0..4 {
            self.bucket_flatten(c + i);
            self.list_move_all_from(b, c + i);
        }
        self.free_quads.push(c);
        self.buckets[b].children = None;
    }

    fn bucket_optimise(&mut self, b: usize, bounds: &Rectangle) {
        if self.buckets[b].size < SPLIT_THRESHOLD || !bounds.can_split() {
            return;
        }
        self.bucket_split(b, bounds.get_middle());
        self.quad_optimise(self.buckets[b].children.unwrap(), bounds);
    }

    fn quad_optimise(&mut self, c: usize, bounds: &Rectangle) {
        let middle = bounds.get_middle();
        self.bucket_optimise(c, &top_left(bounds, &middle));
        self.bucket_optimise(c + 1, &top_right(bounds, &middle));
        self.bucket_optimise(c + 2, &bottom_left(bounds, &middle));
        self.bucket_optimise(c + 3, &bottom_right(bounds, &middle));
    }

    fn find_first_leaf_bucket(&self, b: usize) -> Option<usize> {
        if self.buckets[b].head.is_some() {
            return Some(b);
        }
        let c = self.buckets[b].children?;
        for i in 0..4 {
            if let Some(r) = self.find_first_leaf_bucket(c + i) {
                return Some(r);
            }
        }
        None
    }

    fn find_next_leaf_bucket(&self, b: usize) -> Option<usize> {
        assert!(self.buckets[b].children.is_none());
        let mut current = b;
        while let Some(parent) = self.buckets[current].parent {
            let base = self.buckets[parent].children.expect("Eltern gesplittet");
            let mut i = current - base + 1;
            while i < 4 {
                if let Some(r) = self.find_first_leaf_bucket(base + i) {
                    return Some(r);
                }
                i += 1;
            }
            current = parent;
        }
        None
    }

    fn bucket_find_pointer(&self, b: usize, bounds: &mut Rectangle, id: LeafId) -> QtIter {
        let pos = self.leaf_position(id);
        assert!(bounds.is_empty() || bounds.is_inside(&pos));
        assert!(!bounds.is_empty() || self.buckets[b].parent.is_none());
        if let Some(c) = self.buckets[b].children {
            assert!(bounds.is_inside(&pos));
            let (x, y) = bounds.split(&pos);
            self.bucket_find_pointer(c + (((y as usize) << 1) | x as usize), bounds, id)
        } else {
            let l = self.list_find_pointer(b, id);
            QtIter { bucket: Some(b), leaf: Some(l) }
        }
    }

    fn bucket_find_nearest_if<P: FnMut(&T) -> bool>(
        &self,
        b: usize,
        bounds: &Rectangle,
        location: &Point,
        square_range: DistanceType,
        predicate: &mut P,
    ) -> (QtIter, DistanceType) {
        if !bounds.is_within_square_range(location, square_range) {
            return (QtIter::end(), max_distance());
        }
        if let Some(c) = self.buckets[b].children {
            self.quad_find_nearest_if(c, bounds, location, square_range, predicate)
        } else {
            let (l, d) = self.list_find_nearest_if(b, location, square_range, predicate);
            match l {
                None => (QtIter::end(), max_distance()),
                Some(l) => (QtIter { bucket: Some(b), leaf: Some(l) }, d),
            }
        }
    }

    fn quad_find_nearest_if<P: FnMut(&T) -> bool>(
        &self,
        c: usize,
        bounds: &Rectangle,
        location: &Point,
        mut square_range: DistanceType,
        predicate: &mut P,
    ) -> (QtIter, DistanceType) {
        let middle = bounds.get_middle();
        let mut result = self.bucket_find_nearest_if(c, &top_left(bounds, &middle), location, square_range, predicate);
        if result.0 != QtIter::end() {
            assert!(result.1 <= square_range);
            square_range = result.1;
        }
        let mut tmp = self.bucket_find_nearest_if(c + 1, &top_right(bounds, &middle), location, square_range, predicate);
        if tmp.1 < result.1 {
            result = tmp;
        }
        if result.0 != QtIter::end() {
            assert!(result.1 <= square_range);
            square_range = result.1;
        }
        tmp = self.bucket_find_nearest_if(c + 2, &bottom_left(bounds, &middle), location, square_range, predicate);
        if tmp.1 < result.1 {
            result = tmp;
        }
        if result.0 != QtIter::end() {
            assert!(result.1 <= square_range);
            square_range = result.1;
        }
        tmp = self.bucket_find_nearest_if(c + 3, &bottom_right(bounds, &middle), location, square_range, predicate);
        if tmp.1 < result.1 {
            result = tmp;
        }
        result
    }

    fn bucket_visit_within_range<V: FnMut(&T)>(
        &self,
        b: usize,
        bounds: &Rectangle,
        location: &Point,
        square_range: DistanceType,
        visitor: &mut V,
    ) {
        if !bounds.is_within_square_range(location, square_range) {
            return;
        }
        if let Some(c) = self.buckets[b].children {
            let middle = bounds.get_middle();
            self.bucket_visit_within_range(c, &top_left(bounds, &middle), location, square_range, visitor);
            self.bucket_visit_within_range(c + 1, &top_right(bounds, &middle), location, square_range, visitor);
            self.bucket_visit_within_range(c + 2, &bottom_left(bounds, &middle), location, square_range, visitor);
            self.bucket_visit_within_range(c + 3, &bottom_right(bounds, &middle), location, square_range, visitor);
        } else {
            self.list_visit_within_range(b, location, square_range, visitor);
        }
    }

    // ---- QuadTree ----

    pub fn have_bounds(&self) -> bool {
        !self.bounds.is_empty()
    }

    pub fn get_bounds(&self) -> Rectangle {
        self.bounds
    }

    pub fn set_bounds(&mut self, bounds: Rectangle) {
        assert!(self.bounds.is_empty());
        assert!(self.bucket_is_empty(ROOT));
        assert!(!bounds.is_empty());
        self.bounds = bounds;
    }

    pub fn clear_bounds(&mut self) {
        assert!(self.is_flat());
        self.bounds.clear();
    }

    pub fn is_within_bounds_point(&self, position: &Point) -> bool {
        self.bounds.is_inside(position)
    }

    pub fn is_within_bounds(&self, value: &T) -> bool {
        self.bounds.is_inside(&Self::get_position(value))
    }

    pub fn is_within_known_bounds(&self, value: &T) -> bool {
        self.bounds.is_empty() || self.bounds.is_inside(&Self::get_position(value))
    }

    pub fn scan_bounds(&mut self) -> bool {
        self.clear_bounds();
        let mut bounds = self.bounds;
        self.bucket_scan(ROOT, &mut bounds);
        self.bounds = bounds;
        !self.bounds.is_empty()
    }

    pub fn is_flat(&self) -> bool {
        !self.bucket_is_splitted(ROOT)
    }

    pub fn flatten(&mut self) {
        self.bucket_flatten(ROOT);
    }

    pub fn optimise(&mut self) {
        self.flatten();
        if self.scan_bounds() {
            let bounds = self.bounds;
            if self.buckets[ROOT].size >= SPLIT_THRESHOLD && bounds.can_split() {
                self.bucket_split(ROOT, bounds.get_middle());
                self.quad_optimise(self.buckets[ROOT].children.unwrap(), &bounds);
            }
        }
    }

    pub fn clear(&mut self) {
        self.bucket_clear(ROOT);
        self.bounds.clear();
    }

    pub fn add_quick(&mut self, value: T) -> LeafId {
        assert!(self.is_flat());
        assert!(self.bounds.is_empty());
        let id = self.alloc_leaf(value);
        self.list_add(ROOT, id);
        id
    }

    pub fn add_scan(&mut self, value: T) -> LeafId {
        assert!(self.is_flat());
        let id = self.alloc_leaf(value);
        let pos = self.leaf_position(id);
        self.bounds.scan(&pos);
        self.list_add(ROOT, id);
        id
    }

    pub fn add_deep(&mut self, value: T) -> LeafId {
        assert!(self.is_within_bounds(&value));
        let id = self.alloc_leaf(value);
        let mut bounds = self.bounds;
        self.bucket_add(ROOT, &mut bounds, id);
        id
    }

    pub fn add(&mut self, value: T) -> LeafId {
        if self.bounds.is_empty() {
            self.add_quick(value)
        } else if self.is_within_bounds(&value) {
            self.add_deep(value)
        } else {
            self.flatten();
            self.clear_bounds();
            self.add_quick(value)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.bucket_is_empty(ROOT)
    }

    pub fn size(&self) -> u32 {
        self.bucket_get_size(ROOT)
    }

    pub fn insert(&mut self, value: T) {
        self.add(value);
    }

    pub fn value(&self, id: LeafId) -> &T {
        &self.leaf(id).value
    }

    /// Wert hinter einem Iterator (operator*)
    pub fn get(&self, it: &QtIter) -> &T {
        &self.leaf(it.leaf.expect("Iterator gueltig")).value
    }

    pub fn begin(&self) -> QtIter {
        match self.find_first_leaf_bucket(ROOT) {
            Some(b) => QtIter { bucket: Some(b), leaf: self.buckets[b].head },
            None => QtIter::end(),
        }
    }

    pub fn end(&self) -> QtIter {
        QtIter::end()
    }

    /// operator++ des Iterators
    pub fn next(&self, it: &QtIter) -> QtIter {
        let leaf = it.leaf.expect("Iterator gueltig");
        let mut bucket = it.bucket;
        let mut nl = self.leaf(leaf).next;
        if nl.is_none() {
            bucket = self.find_next_leaf_bucket(bucket.expect("Bucket"));
            nl = bucket.and_then(|b| self.buckets[b].head);
        }
        QtIter { bucket, leaf: nl }
    }

    /// Iteration in Original-Reihenfolge
    pub fn iter(&self) -> QtValues<'_, T, A> {
        QtValues { tree: self, it: self.begin() }
    }

    pub fn find_pointer(&self, id: LeafId) -> QtIter {
        assert!(self.is_within_known_bounds(&self.leaf(id).value));
        let mut bounds = self.bounds;
        self.bucket_find_pointer(ROOT, &mut bounds, id)
    }

    pub fn erase(&mut self, it: &QtIter) {
        let b = it.bucket.expect("Bucket");
        let l = it.leaf.expect("Leaf");
        self.list_remove(b, l);
        self.free_leaf(l);
        if self.is_empty() {
            self.clear_bounds();
        }
    }

    pub fn erase_if<P: FnMut(&T) -> bool>(&mut self, mut predicate: P) {
        self.bucket_erase_if(ROOT, &mut predicate);
        if self.is_empty() {
            self.clear_bounds();
        }
    }

    pub fn replace(&mut self, it: &QtIter, value: T) {
        let b = it.bucket.expect("Bucket");
        let l = it.leaf.expect("Leaf");
        if self.bounds.is_empty() {
            self.leaf_mut(l).value = value;
            return;
        }
        let old_position = self.leaf_position(l);
        let new_position = Self::get_position(&value);
        self.leaf_mut(l).value = value;
        if new_position != old_position {
            self.list_remove(b, l);
            let mut bounds = self.bounds;
            self.bucket_add(ROOT, &mut bounds, l);
        }
    }

    pub fn find_nearest_if<P: FnMut(&T) -> bool>(&self, location: &Point, range: DistanceType, mut predicate: P) -> (QtIter, DistanceType) {
        self.bucket_find_nearest_if(ROOT, &self.bounds, location, square_u(range), &mut predicate)
    }

    pub fn find_nearest(&self, location: &Point, range: DistanceType) -> (QtIter, DistanceType) {
        self.bucket_find_nearest_if(ROOT, &self.bounds, location, square_u(range), &mut |_: &T| true)
    }

    pub fn visit_within_range<V: FnMut(&T)>(&self, location: &Point, range: DistanceType, mut visitor: V) {
        self.bucket_visit_within_range(ROOT, &self.bounds, location, square_u(range), &mut visitor);
    }
}

pub struct QtValues<'a, T, A: QuadAccessor<T>> {
    tree: &'a QuadTree<T, A>,
    it: QtIter,
}

impl<'a, T, A: QuadAccessor<T>> Iterator for QtValues<'a, T, A> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.it.leaf?;
        let v = self.tree.get(&self.it);
        self.it = self.tree.next(&self.it);
        Some(v)
    }
}
