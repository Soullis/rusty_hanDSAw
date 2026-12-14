use crate::data_structures::*;

pub fn stack_example() {
    let mut s1 = Stack::new();
    s1.push(32);
    s1.push(33);
    s1.push(34);
    s1.pop();
    s1.push(100);

    let mut s2 = Stack::new();
    s2.push('a');
    s2.push('b');
    s2.push('c');
    s2.pop();

    println!("s1.top is {}", s1.get_element());
    println!("s2.top is {}", s2.get_element());
}