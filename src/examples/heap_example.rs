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

    let mut h2 = Heap::new();
    
    h2.push(16);
    h2.push(14);
    h2.push(10);
    h2.push(8);
    h2.push(7);
    h2.push(9);
    h2.push(3);
    h2.push(2);
    h2.push(4);
    h2.push(1);

    h2.print_all();

    heap_decrease_key(&mut h2, 2, 5);

    h2.print_all();

    min_heap_insert(&mut h2, 3);

    h2.print_all();

}