// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
// Übersetzung von libc++ (LLVM 19, NDK r28): __algorithm/{sort,nth_element,partial_sort,make_heap,sort_heap,pop_heap,sift_down,sift_up,min_element}.h
// (Apache-2.0 WITH LLVM-exception). Nachgebildet wird die exakte Vertauschungsfolge, weil
// std::nth_element und std::partial_sort nicht stabil sind und die Reihenfolge der Treffer im R-Baum davon abhängt.
// Alle Vergleichsfunktionen sind "kleiner als" (strikt), Indizes beziehen sich auf das ganze Stück.

/// libc++ __sort3: sortiert drei Stellen, liefert die Zahl der Vertauschungen.
pub fn sort3<T, F: FnMut(&T, &T) -> bool>(a: &mut [T], x: usize, y: usize, z: usize, c: &mut F) -> u32 {
    let mut r = 0;
    if !c(&a[y], &a[x]) {
        if !c(&a[z], &a[y]) {
            return r;
        }
        a.swap(y, z);
        r = 1;
        if c(&a[y], &a[x]) {
            a.swap(x, y);
            r = 2;
        }
        return r;
    }
    if c(&a[z], &a[y]) {
        a.swap(x, z);
        r = 1;
        return r;
    }
    a.swap(x, y);
    r = 1;
    if c(&a[z], &a[y]) {
        a.swap(y, z);
        r = 2;
    }
    r
}

/// libc++ __selection_sort (min_element mit strikt kleiner, iter_swap).
fn selection_sort<T, F: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut F) {
    let lm1 = last - 1;
    let mut f = first;
    while f != lm1 {
        // min_element(f, last)
        let mut smallest = f;
        let mut k = f + 1;
        while k != last {
            if c(&a[k], &a[smallest]) {
                smallest = k;
            }
            k += 1;
        }
        if smallest != f {
            a.swap(f, smallest);
        }
        f += 1;
    }
}

/// libc++ __insertion_sort (std::sort bei weniger als 24 Elementen und mehr als 5): stabil.
pub fn insertion_sort<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], mut c: F) {
    let n = a.len();
    if n < 2 {
        return;
    }
    for i in 1..n {
        let j = i - 1;
        if c(&a[i], &a[j]) {
            let t = a[i].clone();
            let mut k = j;
            let mut jj = i;
            loop {
                a[jj] = a[k].clone();
                jj = k;
                if jj == 0 {
                    break;
                }
                k -= 1;
                if !c(&t, &a[k]) {
                    break;
                }
            }
            a[jj] = t;
        }
    }
}

fn nth_element_find_guard<T, F: FnMut(&T, &T) -> bool>(i: usize, j: &mut usize, m: usize, a: &[T], c: &mut F) -> bool {
    loop {
        *j -= 1;
        if i == *j {
            return false;
        }
        if c(&a[*j], &a[m]) {
            return true;
        }
    }
}

/// libc++ std::nth_element (__nth_element, limit 7).
pub fn nth_element<T, F: FnMut(&T, &T) -> bool>(a: &mut [T], nth: usize, mut comp: F) {
    let c = &mut comp;
    let mut first = 0usize;
    let mut last = a.len();
    if nth == last {
        return;
    }
    'outer: loop {
        if nth == last {
            return;
        }
        let len = last - first;
        match len {
            0 | 1 => return,
            2 => {
                last -= 1;
                if c(&a[last], &a[first]) {
                    a.swap(first, last);
                }
                return;
            }
            3 => {
                sort3(a, first, first + 1, last - 1, c);
                return;
            }
            _ => {}
        }
        if len <= 7 {
            selection_sort(a, first, last, c);
            return;
        }
        let mut m = first + len / 2;
        let mut lm1 = last;
        lm1 -= 1;
        let mut n_swaps = sort3(a, first, m, lm1, c);
        let mut i = first;
        let mut j = lm1;
        if !c(&a[i], &a[m]) {
            if nth_element_find_guard(i, &mut j, m, a, c) {
                a.swap(i, j);
                n_swaps += 1;
            } else {
                i += 1;
                j = last;
                j -= 1;
                if !c(&a[first], &a[j]) {
                    loop {
                        if i == j {
                            return;
                        } else if c(&a[first], &a[i]) {
                            a.swap(i, j);
                            n_swaps += 1;
                            i += 1;
                            break;
                        }
                        i += 1;
                    }
                }
                if i == j {
                    return;
                }
                loop {
                    while !c(&a[first], &a[i]) {
                        i += 1;
                    }
                    loop {
                        j -= 1;
                        if !c(&a[first], &a[j]) {
                            break;
                        }
                    }
                    if i >= j {
                        break;
                    }
                    a.swap(i, j);
                    n_swaps += 1;
                    i += 1;
                }
                if nth < i {
                    return;
                }
                first = i;
                continue 'outer;
            }
        }
        i += 1;
        if i < j {
            loop {
                while c(&a[i], &a[m]) {
                    i += 1;
                }
                loop {
                    j -= 1;
                    if c(&a[j], &a[m]) {
                        break;
                    }
                }
                if i >= j {
                    break;
                }
                a.swap(i, j);
                n_swaps += 1;
                if m == i {
                    m = j;
                }
                i += 1;
            }
        }
        if i != m && c(&a[m], &a[i]) {
            a.swap(i, m);
            n_swaps += 1;
        }
        if nth == i {
            return;
        }
        if n_swaps == 0 {
            if nth < i {
                j = first;
                m = first;
                loop {
                    j += 1;
                    if j == i {
                        return;
                    }
                    if c(&a[j], &a[m]) {
                        break;
                    }
                    m = j;
                }
            } else {
                j = i;
                m = i;
                loop {
                    j += 1;
                    if j == last {
                        return;
                    }
                    if c(&a[j], &a[m]) {
                        break;
                    }
                    m = j;
                }
            }
        }
        if nth < i {
            last = i;
        } else {
            i += 1;
            first = i;
        }
    }
}

/// libc++ __sift_down (Heap ab Index 0, Länge len, Startstelle start).
fn sift_down<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], c: &mut F, len: usize, start: usize) {
    let mut start = start;
    let mut child = start;
    if len < 2 || (len - 2) / 2 < child {
        return;
    }
    child = 2 * child + 1;
    let mut ci = child;
    if child + 1 < len && c(&a[ci], &a[ci + 1]) {
        ci += 1;
        child += 1;
    }
    if c(&a[ci], &a[start]) {
        return;
    }
    let top = a[start].clone();
    loop {
        a[start] = a[ci].clone();
        start = ci;
        if (len - 2) / 2 < child {
            break;
        }
        child = 2 * child + 1;
        ci = child;
        if child + 1 < len && c(&a[ci], &a[ci + 1]) {
            ci += 1;
            child += 1;
        }
        if c(&a[ci], &top) {
            break;
        }
    }
    a[start] = top;
}

/// libc++ __make_heap.
pub fn make_heap<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], n: usize, c: &mut F) {
    if n > 1 {
        let mut start = ((n - 2) / 2) as isize;
        while start >= 0 {
            sift_down(a, c, n, start as usize);
            start -= 1;
        }
    }
}

/// libc++ __floyd_sift_down, liefert die Lochstelle.
fn floyd_sift_down<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], c: &mut F, len: usize) -> usize {
    let mut hole = 0usize;
    let mut child_i = 0usize;
    let mut child = 0usize;
    loop {
        child_i += child + 1;
        child = 2 * child + 1;
        if child + 1 < len && c(&a[child_i], &a[child_i + 1]) {
            child_i += 1;
            child += 1;
        }
        a[hole] = a[child_i].clone();
        hole = child_i;
        if child > (len - 2) / 2 {
            return hole;
        }
    }
}

/// libc++ __sift_up (Heap ab Index 0, `last` ist exklusive Obergrenze, len = Länge).
fn sift_up<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], last: usize, c: &mut F, len: usize) {
    let mut len = len;
    let mut last = last;
    if len > 1 {
        len = (len - 2) / 2;
        let mut ptr = len;
        last -= 1;
        if c(&a[ptr], &a[last]) {
            let t = a[last].clone();
            loop {
                a[last] = a[ptr].clone();
                last = ptr;
                if len == 0 {
                    break;
                }
                len = (len - 1) / 2;
                ptr = len;
                if !c(&a[ptr], &t) {
                    break;
                }
            }
            a[last] = t;
        }
    }
}

/// libc++ __pop_heap auf [0, last) mit Länge len.
pub fn pop_heap<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], last: usize, c: &mut F, len: usize) {
    if len > 1 {
        let top = a[0].clone();
        let hole = floyd_sift_down(a, c, len);
        let last = last - 1;
        if hole == last {
            a[hole] = top;
        } else {
            a[hole] = a[last].clone();
            let hole = hole + 1;
            a[last] = top;
            sift_up(a, hole, c, hole);
        }
    }
}

/// libc++ __sort_heap.
pub fn sort_heap<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], len: usize, c: &mut F) {
    let mut last = len;
    let mut n = len;
    while n > 1 {
        pop_heap(a, last, c, n);
        last -= 1;
        n -= 1;
    }
}

/// libc++ std::partial_sort(first, first+middle, last).
pub fn partial_sort<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], middle: usize, mut comp: F) {
    if middle == 0 {
        return;
    }
    let c = &mut comp;
    make_heap(a, middle, c);
    let len = middle;
    let mut i = middle;
    while i != a.len() {
        if c(&a[i], &a[0]) {
            a.swap(i, 0);
            sift_down(a, c, len, 0);
        }
        i += 1;
    }
    sort_heap(a, middle, c);
}

/// libc++ std::push_heap(first, last, comp) auf dem ganzen Stück (letztes Element ist das neue).
pub fn push_heap<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], mut comp: F) {
    let n = a.len();
    sift_up(a, n, &mut comp, n);
}

/// libc++ __sort4 (nicht verzweigungsfrei: der Pfad gilt nur für arithmetische Typen mit std::less).
fn sort4<T, F: FnMut(&T, &T) -> bool>(a: &mut [T], x1: usize, x2: usize, x3: usize, x4: usize, c: &mut F) {
    sort3(a, x1, x2, x3, c);
    if c(&a[x4], &a[x3]) {
        a.swap(x3, x4);
        if c(&a[x3], &a[x2]) {
            a.swap(x2, x3);
            if c(&a[x2], &a[x1]) {
                a.swap(x1, x2);
            }
        }
    }
}

/// libc++ __sort5 (nicht verzweigungsfrei).
fn sort5<T, F: FnMut(&T, &T) -> bool>(a: &mut [T], x1: usize, x2: usize, x3: usize, x4: usize, x5: usize, c: &mut F) {
    sort4(a, x1, x2, x3, x4, c);
    if c(&a[x5], &a[x4]) {
        a.swap(x4, x5);
        if c(&a[x4], &a[x3]) {
            a.swap(x3, x4);
            if c(&a[x3], &a[x2]) {
                a.swap(x2, x3);
                if c(&a[x2], &a[x1]) {
                    a.swap(x1, x2);
                }
            }
        }
    }
}

/// libc++ __insertion_sort_unguarded auf [first, last): wie insertion_sort, aber ohne Grenzprüfung links
/// (links von `first` steht ein Element, das nie größer ist; das garantiert der Aufrufer).
fn insertion_sort_unguarded<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut F) {
    if first == last {
        return;
    }
    let mut i = first + 1;
    while i != last {
        let j0 = i - 1;
        if c(&a[i], &a[j0]) {
            let t = a[i].clone();
            let mut k = j0;
            let mut j = i;
            loop {
                a[j] = a[k].clone();
                j = k;
                k -= 1;
                if !c(&t, &a[k]) {
                    break;
                }
            }
            a[j] = t;
        }
        i += 1;
    }
}

/// libc++ __insertion_sort_incomplete (Grenze 8 Verschiebungen); true, wenn fertig sortiert.
fn insertion_sort_incomplete<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut F) -> bool {
    match last - first {
        0 | 1 => return true,
        2 => {
            if c(&a[last - 1], &a[first]) {
                a.swap(first, last - 1);
            }
            return true;
        }
        3 => {
            sort3(a, first, first + 1, last - 1, c);
            return true;
        }
        4 => {
            sort4(a, first, first + 1, first + 2, last - 1, c);
            return true;
        }
        5 => {
            sort5(a, first, first + 1, first + 2, first + 3, last - 1, c);
            return true;
        }
        _ => {}
    }
    let mut j = first + 2;
    sort3(a, first, first + 1, j, c);
    let limit = 8u32;
    let mut count = 0u32;
    let mut i = j + 1;
    while i != last {
        if c(&a[i], &a[j]) {
            let t = a[i].clone();
            let mut k = j;
            j = i;
            loop {
                a[j] = a[k].clone();
                j = k;
                if j == first {
                    break;
                }
                k -= 1;
                if !c(&t, &a[k]) {
                    break;
                }
            }
            a[j] = t;
            count += 1;
            if count == limit {
                i += 1;
                return i == last;
            }
        }
        j = i;
        i += 1;
    }
    true
}

/// libc++ __partition_with_equals_on_right: liefert (Pivotstelle, schon_partitioniert).
fn partition_with_equals_on_right<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut F) -> (usize, bool) {
    let begin = first;
    let mut first = first;
    let mut last = last;
    let pivot = a[first].clone();
    loop {
        first += 1;
        if !c(&a[first], &pivot) {
            break;
        }
    }
    if begin == first - 1 {
        while first < last {
            last -= 1;
            if c(&a[last], &pivot) {
                break;
            }
        }
    } else {
        loop {
            last -= 1;
            if c(&a[last], &pivot) {
                break;
            }
        }
    }
    let already = first >= last;
    while first < last {
        a.swap(first, last);
        loop {
            first += 1;
            if !c(&a[first], &pivot) {
                break;
            }
        }
        loop {
            last -= 1;
            if c(&a[last], &pivot) {
                break;
            }
        }
    }
    let pivot_pos = first - 1;
    if begin != pivot_pos {
        a[begin] = a[pivot_pos].clone();
    }
    a[pivot_pos] = pivot;
    (pivot_pos, already)
}

/// libc++ __partition_with_equals_on_left: liefert die Stelle hinter dem Pivot.
#[allow(clippy::nonminimal_bool)] // bitgleich zu C++: NaN-Verhalten
fn partition_with_equals_on_left<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut F) -> usize {
    let begin = first;
    let mut first = first;
    let mut last = last;
    let pivot = a[first].clone();
    if c(&pivot, &a[last - 1]) {
        loop {
            first += 1;
            if c(&pivot, &a[first]) {
                break;
            }
        }
    } else {
        loop {
            first += 1;
            if !(first < last && !c(&pivot, &a[first])) {
                break;
            }
        }
    }
    if first < last {
        loop {
            last -= 1;
            if !c(&pivot, &a[last]) {
                break;
            }
        }
    }
    while first < last {
        a.swap(first, last);
        loop {
            first += 1;
            if c(&pivot, &a[first]) {
                break;
            }
        }
        loop {
            last -= 1;
            if !c(&pivot, &a[last]) {
                break;
            }
        }
    }
    let pivot_pos = first - 1;
    if begin != pivot_pos {
        a[begin] = a[pivot_pos].clone();
    }
    a[pivot_pos] = pivot;
    first
}

fn log2i(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    (usize::BITS - 1 - n.leading_zeros()) as usize
}

/// libc++ __introsort (ohne Bitset-Partition: `_UseBitSetPartition` ist für Typen, die keine
/// Zahlen sind, false). `leftmost` wie im Original.
fn introsort<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut F, depth: isize, leftmost: bool) {
    let mut first = first;
    let mut last = last;
    let mut depth = depth;
    let mut leftmost = leftmost;
    const LIMIT: usize = 24;
    const NINTHER_THRESHOLD: usize = 128;
    loop {
        let len = last - first;
        match len {
            0 | 1 => return,
            2 => {
                last -= 1;
                if c(&a[last], &a[first]) {
                    a.swap(first, last);
                }
                return;
            }
            3 => {
                sort3(a, first, first + 1, last - 1, c);
                return;
            }
            4 => {
                sort4(a, first, first + 1, first + 2, last - 1, c);
                return;
            }
            5 => {
                sort5(a, first, first + 1, first + 2, first + 3, last - 1, c);
                return;
            }
            _ => {}
        }
        if len < LIMIT {
            if leftmost {
                // libc++ __insertion_sort über [first, last)
                let sub = &mut a[first..last];
                insertion_sort(sub, |x, y| c(x, y));
            } else {
                insertion_sort_unguarded(a, first, last, c);
            }
            return;
        }
        if depth == 0 {
            // __partial_sort(first, last, last)
            let sub = &mut a[first..last];
            let n = sub.len();
            partial_sort(sub, n, |x, y| c(x, y));
            return;
        }
        depth -= 1;
        {
            let half_len = len / 2;
            if len > NINTHER_THRESHOLD {
                sort3(a, first, first + half_len, last - 1, c);
                sort3(a, first + 1, first + (half_len - 1), last - 2, c);
                sort3(a, first + 2, first + (half_len + 1), last - 3, c);
                sort3(a, first + (half_len - 1), first + half_len, first + (half_len + 1), c);
                a.swap(first, first + half_len);
            } else {
                sort3(a, first + half_len, first, last - 1, c);
            }
        }
        if !leftmost && !c(&a[first - 1], &a[first]) {
            first = partition_with_equals_on_left(a, first, last, c);
            continue;
        }
        let (i, already) = partition_with_equals_on_right(a, first, last, c);
        if already {
            let fs = insertion_sort_incomplete(a, first, i, c);
            if insertion_sort_incomplete(a, i + 1, last, c) {
                if fs {
                    return;
                }
                last = i;
                continue;
            } else if fs {
                first = i + 1;
                continue;
            }
        }
        introsort(a, first, i, c, depth, leftmost);
        leftmost = false;
        first = i + 1;
    }
}

/// libc++ std::sort(first, last, comp) (LLVM 19, NDK r28): exakte Vertauschungsfolge, nicht stabil.
/// `comp` ist "kleiner als". Gilt für Elementtypen, die keine Zahlen sind (kein verzweigungsfreier Pfad).
pub fn sort<T: Clone, F: FnMut(&T, &T) -> bool>(a: &mut [T], mut comp: F) {
    let n = a.len();
    let depth = (2 * log2i(n)) as isize;
    introsort(a, 0, n, &mut comp, depth, true);
}
