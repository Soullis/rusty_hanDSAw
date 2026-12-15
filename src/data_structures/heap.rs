use std::ops::{Index, IndexMut};

#[derive(Debug)]
pub struct Heap<T> {
    elements: Vec<T>
}

impl<T> Heap<T> {

    // operators overloading

    pub fn new() -> Self {
        Heap {
            elements: vec![]
        }
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        return self.elements.get(i);
    }

    pub fn swap(&mut self, i: usize, j: usize) {
        self.elements.swap(i, j);
    }

    pub fn push(&mut self, v: T) {
        self.elements.push(v);
    }

    pub fn pop(&mut self) -> Option<T> {
        return self.elements.pop()
    }

    pub fn len(&self) -> usize {
        return self.elements.len();
    }

    // particular methods

    pub fn get_parent(&self, i: usize)  -> usize {
        return (i -1) / 2;
    }

    pub fn get_left(&self, i: usize) -> usize {
        return (2*i) + 1;
    }

    pub fn get_right(&self, i: usize) -> usize {
        return (2*i + 1) + 1;
    }

    // utils

    pub fn print_all(&self)
    where
        T: std::fmt::Display,
    {
        print!("[");
        for (i, value) in self.elements.iter().enumerate() {
            if i > 0 {
                print!(", ");
            }
            print!("{value}");
        }
        println!("]");
    }
}

impl<T> Index<usize> for Heap<T> {
    type Output = T;

    fn index(&self, idx: usize) -> &Self::Output {
        &self.elements[idx]
    }
}

impl<T> IndexMut<usize> for Heap<T> {
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        &mut self.elements[idx]
    }
}

