use crate::data_structures::Heap;
use num_traits::Bounded;

// MAX

pub fn max_heapify<T: PartialOrd>(h: &mut Heap<T>, i: usize, max_size: usize) { // PartialOrd is to restrict the generic type to only ordable ones
    let l: usize = h.get_left(i);
    let r: usize = h.get_right(i);
    let mut largest: usize;

    if l < max_size && h.get(l) > h.get(i) {
        largest = l;
    } else {
        largest = i;
    }

    if r < max_size && h.get(r) > h.get(largest) {
        largest = r;
    }
    
    if largest != i {
        h.swap(largest, i);
        max_heapify(h, largest, max_size);
    }
}

macro_rules! max_heapify { // macro needed because on heapsort actual heap size is modified
    ($h:expr, $i:expr) => {
        max_heapify($h, $i, $   h.len());
    };
    ($h:expr, $i:expr, $s:expr) => {
        max_heapify($h, $i, $s);
    };
}


pub fn build_max_heap<T: PartialOrd>(h: &mut Heap<T>) {
    let size: usize = h.len();
    for i in (0..(size / 2)).rev() {
        max_heapify!(h, i);
    }
}

pub fn heapsort_asc<T: PartialOrd + std::fmt::Display>(h: &mut Heap<T>) {
    let mut size: usize = h.len();
    build_max_heap(h);
    for i in (1..size).rev() {
        size -= 1;
        h.swap(0, i);
        max_heapify!(h, 0, size);
    }
}

// MIN

pub fn min_heapify<T: PartialOrd>(h: &mut Heap<T>, i: usize, max_size: usize) { // PartialOrd is to restrict the generic type to only ordable ones
    let l: usize = h.get_left(i);
    let r: usize = h.get_right(i);
    let mut smallest: usize;

    if l < max_size && h.get(l) < h.get(i) {
        smallest = l;
    } else {
        smallest = i;
    }

    if r < max_size && h.get(r) < h.get(smallest) {
        smallest = r;
    }
    
    if smallest != i {
        h.swap(smallest, i);
        min_heapify(h, smallest, max_size);
    }
}

macro_rules! min_heapify { // macro needed because on heapsort actual heap size is modified
    ($h:expr, $i:expr) => {
        min_heapify($h, $i, $   h.len());
    };
    ($h:expr, $i:expr, $s:expr) => {
        min_heapify($h, $i, $s);
    };
}

pub fn build_min_heap<T: PartialOrd>(h: &mut Heap<T>) {
    let size: usize = h.len();
    for i in (0..(size / 2)).rev() {
        min_heapify!(h, i);
    }
}


pub fn heapsort_dsc<T: PartialOrd>(h: &mut Heap<T>) {
    let mut size: usize = h.len();
    build_min_heap(h);
    for i in (1..size).rev() {
        size -= 1;
        h.swap(0, i);
        min_heapify!(h, 0, size);
    }
}

// PRIORITY QUEUES MAX

pub fn heap_extract_max<T: PartialOrd>(h: &mut Heap<T>) -> Option<T> {
    let size: usize = h.len() - 1;
    if size < 0 {
        return None;
    }

    let last = size;
    h.swap(0, last);
    let max = h.pop();

    max_heapify(h, 0, h.len());
    return max;
}

pub fn heap_increase_key<T: PartialOrd>(h: &mut Heap<T>, mut i: usize, k: T) {
    if k < h[i] {
        return;
    }

    h[i] = k;
    
    while i > 0 && h[h.get_parent(i)] < h[i] {
        h.swap(i, h.get_parent(i));
        i = h.get_parent(i);
    }
}

pub fn max_heap_insert<T: PartialOrd + Bounded>(h: &mut Heap<T>, k: T) {
    h.push(T::min_value());
    heap_increase_key(h, h.len() - 1, k);
}

// PRIORITY QUEUES MIN

pub fn heap_extract_min<T: PartialOrd>(h: &mut Heap<T>) -> Option<T> {
    let size: usize = h.len() - 1;
    if size < 0 {
        return None;
    }

    let last = size;
    h.swap(0, last);
    let min = h.pop();

    min_heapify(h, 0, h.len());
    return min;
}

pub fn heap_decrease_key<T: PartialOrd>(h: &mut Heap<T>, mut i: usize, k: T) {
    if k > h[i] {
        return;
    }

    h[i] = k;
    
    while i > 0 && h[h.get_parent(i)] > h[i] {
        h.swap(i, h.get_parent(i));
        i = h.get_parent(i);
    }
}

pub fn min_heap_insert<T: PartialOrd + Bounded>(h: &mut Heap<T>, k: T) {
    h.push(T::max_value());
    heap_decrease_key(h, h.len() - 1, k);
}