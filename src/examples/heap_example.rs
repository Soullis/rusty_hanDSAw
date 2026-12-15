use crate::data_structures::*;
use crate::algorithms::*;

pub fn heap_example() {
    let mut h = Heap::new();

    h.push(2);
    h.push(24);
    h.push(19);
    h.push(0);
    h.push(3901);
    h.push(30);
    h.push(32);
    h.push(1112);
    h.push(-1);
    h.push(25);

    h.print_all();

    build_max_heap(&mut h);

    h.print_all();

    heapsort_asc(&mut h);

    h.print_all();

    heapsort_dsc(&mut h);

    h.print_all();

}