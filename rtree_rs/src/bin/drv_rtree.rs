// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Übersetzung von Boost.Geometry (Boost Software License 1.0): Treiber zu vergleich/drv_rtree.cpp
use std::io::{self, BufRead, Write};

use rtree_rs::{FlatBox, Item, RTree};

type P = (i32, i32);
type Cmp<'a> = &'a mut dyn FnMut(&P, &P) -> bool;

fn nums(it: &mut std::str::SplitWhitespace, n: usize) -> Vec<i32> {
    (0..n).map(|_| it.next().and_then(|s| s.parse().ok()).unwrap_or(0)).collect()
}

fn tail(t: &RTree) -> String {
    format!("size {} height {}", t.size(), t.height())
}

fn hits_line(t: &RTree, hits: &[Item]) -> String {
    let mut s = format!("hits {}", hits.len());
    for h in hits {
        s.push_str(&format!(" {}", h.id));
    }
    s.push(' ');
    s.push_str(&tail(t));
    s
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut t = RTree::default();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let cmd = match it.next() {
            Some(c) => c,
            None => continue,
        };
        match cmd {
            "insert" => {
                let v = nums(&mut it, 5);
                t.insert(Item { id: v[0], bx: FlatBox::new(v[1], v[2], v[3], v[4]) });
                writeln!(out, "size {}", t.size()).unwrap();
            }
            "remove" => {
                let v = nums(&mut it, 5);
                t.remove(&Item { id: v[0], bx: FlatBox::new(v[1], v[2], v[3], v[4]) });
                writeln!(out, "size {}", t.size()).unwrap();
            }
            "lalgo" => {
                use rtree_rs::libcxx_algo as la;
                let kind = it.next().unwrap_or("");
                let n: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                let m: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                let mut v: Vec<P> = (0..n).map(|i| (it.next().and_then(|x| x.parse().ok()).unwrap_or(0), i as i32)).collect();
                // Ein einziger Vergleichertyp (&mut dyn FnMut) und ein einziger Elementtyp: jede libc++-Funktion
                // wird nur einmal erzeugt, damit die Abdeckungsrechnung keine Teilinstanzen zaehlt.
                let mut cmp = |a: &P, b: &P| a.0 < b.0;
                let c: Cmp = &mut cmp;
                match kind {
                    "sort" | "ins" => la::sort(&mut v, c),
                    "partial" => la::partial_sort(&mut v, m, c),
                    "nth" => la::nth_element(&mut v, m, c),
                    "pushheap" => {
                        let mut c = c;
                        la::make_heap(&mut v, n - 1, &mut c);
                        la::push_heap(&mut v, c);
                    }
                    "popheap" => {
                        let mut c = c;
                        la::make_heap(&mut v, n, &mut c);
                        la::pop_heap(&mut v, n, &mut c, n);
                    }
                    "sortheap" => {
                        let mut c = c;
                        la::make_heap(&mut v, n, &mut c);
                        la::sort_heap(&mut v, n, &mut c);
                    }
                    _ => {}
                }
                let mut s = String::from("lalgo");
                for e in &v {
                    s.push_str(&format!(" {}", e.1));
                }
                writeln!(out, "{}", s).unwrap();
            }
            "ladv" => {
                use rtree_rs::libcxx_algo as la;
                let n: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                let gas = n as i32 - 1;
                let mut val = vec![gas; n];
                let mut nsolid = 0i32;
                let mut candidate = 0usize;
                let mut ncmp = 0i64;
                let mut idx: Vec<P> = (0..n).map(|i| (i as i32, 0)).collect();
                let mut adv = |px: &P, py: &P| {
                    let (x, y) = (px.0 as usize, py.0 as usize);
                    ncmp += 1;
                    if val[x] == gas && val[y] == gas {
                        if x == candidate {
                            val[x] = nsolid;
                        } else {
                            val[y] = nsolid;
                        }
                        nsolid += 1;
                    }
                    if val[x] == gas {
                        candidate = x;
                    } else if val[y] == gas {
                        candidate = y;
                    }
                    val[x] < val[y]
                };
                la::sort(&mut idx, &mut adv as Cmp);
                let mut v: Vec<P> = (0..n).map(|i| (val[i], i as i32)).collect();
                let mut cmp = |a: &P, b: &P| a.0 < b.0;
                la::sort(&mut v, &mut cmp as Cmp);
                let mut s = format!("ladv {}", ncmp);
                for e in &v {
                    s.push_str(&format!(" {}", e.1));
                }
                writeln!(out, "{}", s).unwrap();
            }
            "clear" => {
                t.clear();
                writeln!(out, "size {}", t.size()).unwrap();
            }
            "size" => writeln!(out, "size {}", t.size()).unwrap(),
            "empty" => writeln!(out, "empty {}", t.is_empty() as i32).unwrap(),
            "height" => writeln!(out, "height {}", t.height()).unwrap(),
            "intersects" => {
                let v = nums(&mut it, 4);
                let hits = t.query_intersects_box(&FlatBox::new(v[0], v[1], v[2], v[3]));
                writeln!(out, "{}", hits_line(&t, &hits)).unwrap();
            }
            "segment" => {
                let v = nums(&mut it, 4);
                let hits = t.query_intersects_segment([v[0], v[1]], [v[2], v[3]]);
                writeln!(out, "{}", hits_line(&t, &hits)).unwrap();
            }
            "satisfies_box" => {
                let v = nums(&mut it, 5);
                let q = FlatBox::new(v[0], v[1], v[2], v[3]);
                let min_id = v[4];
                let hits = {
                    t.query(
                        |b| !(b.max[0] < q.min[0] || b.min[0] > q.max[0] || b.max[1] < q.min[1] || b.min[1] > q.max[1]),
                        |x| {
                            !(x.bx.max[0] < q.min[0] || x.bx.min[0] > q.max[0] || x.bx.max[1] < q.min[1] || x.bx.min[1] > q.max[1])
                                && x.id >= min_id
                        },
                    )
                };
                writeln!(out, "{}", hits_line(&t, &hits)).unwrap();
            }
            _ => {}
        }
    }
}
