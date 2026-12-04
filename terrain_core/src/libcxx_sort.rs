// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
//! Nachbau von libc++ `std::sort` (introsort, ohne Bitset-Partition, ohne
//! verzweigungsfreie Netze: gilt für beliebige Vergleichsfunktionen).
//! Gleiche Reihenfolge bei Gleichständen wie Android-NDK-libc++.

fn sort3<T: Copy, C: FnMut(&T, &T) -> bool>(a: &mut [T], x: usize, y: usize, z: usize, c: &mut C) {
    if !c(&a[y], &a[x]) {
        if !c(&a[z], &a[y]) {
            return;
        }
        a.swap(y, z);
        if c(&a[y], &a[x]) {
            a.swap(x, y);
        }
        return;
    }
    if c(&a[z], &a[y]) {
        a.swap(x, z);
        return;
    }
    a.swap(x, y);
    if c(&a[z], &a[y]) {
        a.swap(y, z);
    }
}

fn sort4<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    x1: usize,
    x2: usize,
    x3: usize,
    x4: usize,
    c: &mut C,
) {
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

fn sort5<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    x1: usize,
    x2: usize,
    x3: usize,
    x4: usize,
    x5: usize,
    c: &mut C,
) {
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

fn insertion_sort<T: Copy, C: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut C) {
    if first == last {
        return;
    }
    for i in first + 1..last {
        let mut j = i - 1;
        if c(&a[i], &a[j]) {
            let t = a[i];
            let mut k = j;
            j = i;
            loop {
                a[j] = a[k];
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
        }
    }
}

fn insertion_sort_unguarded<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    last: usize,
    c: &mut C,
) {
    if first == last {
        return;
    }
    for i in first + 1..last {
        let mut j = i - 1;
        if c(&a[i], &a[j]) {
            let t = a[i];
            let mut k = j;
            j = i;
            loop {
                a[j] = a[k];
                j = k;
                k -= 1;
                if !c(&t, &a[k]) {
                    break;
                }
            }
            a[j] = t;
        }
    }
}

fn insertion_sort_incomplete<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    last: usize,
    c: &mut C,
) -> bool {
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
            let t = a[i];
            let mut k = j;
            j = i;
            loop {
                a[j] = a[k];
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

fn partition_with_equals_on_right<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    mut first: usize,
    mut last: usize,
    c: &mut C,
) -> (usize, bool) {
    let begin = first;
    let pivot = a[first];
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
    let already_partitioned = first >= last;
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
        a[begin] = a[pivot_pos];
    }
    a[pivot_pos] = pivot;
    (pivot_pos, already_partitioned)
}

fn partition_with_equals_on_left<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    mut first: usize,
    mut last: usize,
    c: &mut C,
) -> usize {
    let begin = first;
    let pivot = a[first];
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
            if first >= last || c(&pivot, &a[first]) {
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
        a[begin] = a[pivot_pos];
    }
    a[pivot_pos] = pivot;
    first
}

fn sift_down<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    c: &mut C,
    len: isize,
    start: usize,
) {
    let mut start = start;
    let mut child = (start - first) as isize;
    if len < 2 || (len - 2) / 2 < child {
        return;
    }
    child = 2 * child + 1;
    let mut child_i = first + child as usize;
    if child + 1 < len && c(&a[child_i], &a[child_i + 1]) {
        child_i += 1;
        child += 1;
    }
    if c(&a[child_i], &a[start]) {
        return;
    }
    let top = a[start];
    loop {
        a[start] = a[child_i];
        start = child_i;
        if (len - 2) / 2 < child {
            break;
        }
        child = 2 * child + 1;
        child_i = first + child as usize;
        if child + 1 < len && c(&a[child_i], &a[child_i + 1]) {
            child_i += 1;
            child += 1;
        }
        if !c(&a[child_i], &top) {
            // while (!comp(child, top)) setzt fort, solange nicht kleiner
            continue;
        }
        break;
    }
    a[start] = top;
}

fn floyd_sift_down<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    c: &mut C,
    len: isize,
) -> usize {
    let mut hole = first;
    let mut child_i = first;
    let mut child: isize = 0;
    loop {
        child_i += (child + 1) as usize;
        child = 2 * child + 1;
        if child + 1 < len && c(&a[child_i], &a[child_i + 1]) {
            child_i += 1;
            child += 1;
        }
        a[hole] = a[child_i];
        hole = child_i;
        if child > (len - 2) / 2 {
            return hole;
        }
    }
}

fn sift_up<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    last: usize,
    c: &mut C,
    len: isize,
) {
    if len > 1 {
        let mut len = (len - 2) / 2;
        let mut ptr = first + len as usize;
        let mut last = last - 1;
        if c(&a[ptr], &a[last]) {
            let t = a[last];
            loop {
                a[last] = a[ptr];
                last = ptr;
                if len == 0 {
                    break;
                }
                len = (len - 1) / 2;
                ptr = first + len as usize;
                if !c(&a[ptr], &t) {
                    break;
                }
            }
            a[last] = t;
        }
    }
}

fn pop_heap<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    last: usize,
    c: &mut C,
    len: isize,
) {
    if len > 1 {
        let top = a[first];
        let mut hole = floyd_sift_down(a, first, c, len);
        let last = last - 1;
        if hole == last {
            a[hole] = top;
        } else {
            a[hole] = a[last];
            hole += 1;
            a[last] = top;
            sift_up(a, first, hole, c, (hole - first) as isize);
        }
    }
}

fn make_heap<T: Copy, C: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut C) {
    let n = (last - first) as isize;
    if n > 1 {
        let mut start = (n - 2) / 2;
        while start >= 0 {
            sift_down(a, first, c, n, first + start as usize);
            start -= 1;
        }
    }
}

fn sort_heap<T: Copy, C: FnMut(&T, &T) -> bool>(a: &mut [T], first: usize, last: usize, c: &mut C) {
    let mut last = last;
    let mut n = (last - first) as isize;
    while n > 1 {
        pop_heap(a, first, last, c, n);
        last -= 1;
        n -= 1;
    }
}

/// partial_sort(first, last, last): Heapsort (Notfallzweig, Tiefe 0).
fn partial_sort_full<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    first: usize,
    last: usize,
    c: &mut C,
) {
    if first == last {
        return;
    }
    make_heap(a, first, last, c);
    sort_heap(a, first, last, c);
}

fn introsort<T: Copy, C: FnMut(&T, &T) -> bool>(
    a: &mut [T],
    mut first: usize,
    mut last: usize,
    c: &mut C,
    mut depth: isize,
    mut leftmost: bool,
) {
    loop {
        let len = (last - first) as isize;
        match len {
            0 | 1 => return,
            2 => {
                if c(&a[last - 1], &a[first]) {
                    a.swap(first, last - 1);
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
        if len < 24 {
            if leftmost {
                insertion_sort(a, first, last, c);
            } else {
                insertion_sort_unguarded(a, first, last, c);
            }
            return;
        }
        if depth == 0 {
            partial_sort_full(a, first, last, c);
            return;
        }
        depth -= 1;
        {
            let half_len = (len / 2) as usize;
            if len > 128 {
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
        let (mut i, already) = partition_with_equals_on_right(a, first, last, c);
        if already {
            let fs = insertion_sort_incomplete(a, first, i, c);
            if insertion_sort_incomplete(a, i + 1, last, c) {
                if fs {
                    return;
                }
                last = i;
                continue;
            } else if fs {
                i += 1;
                first = i;
                continue;
            }
        }
        introsort(a, first, i, c, depth, leftmost);
        leftmost = false;
        i += 1;
        first = i;
    }
}

fn log2i(n: usize) -> isize {
    if n == 0 {
        0
    } else {
        (usize::BITS - 1 - n.leading_zeros()) as isize
    }
}

/// `std::sort(begin, end, comp)` von libc++.
pub fn sort_by<T: Copy, C: FnMut(&T, &T) -> bool>(a: &mut [T], mut comp: C) {
    let n = a.len();
    let depth = 2 * log2i(n);
    introsort(a, 0, n, &mut comp, depth, true);
}
