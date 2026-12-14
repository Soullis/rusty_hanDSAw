#[derive(Debug)]
#[derive(Clone)]
struct Node<T> {
    element: T,
    next: Option<Box<Node<T>>>,
}

#[derive(Debug)]
pub struct Queue<T>{
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Queue {
            head: None,
            tail: None,
        }
    }

    pub fn push(&mut self, val: T) 
    where T: Clone,
    {

        let new_node:Box<Node<T>> = Box::new(Node {
            element: val,
            next: None,
        });

        if self.head.is_none() && self.head.is_none(){
            self.head = Some(new_node.clone());
            self.tail = Some(new_node.clone());
            return;
        }

        self.tail.unwrap().next = Some(new_node.clone());

    }

    pub fn pop(&mut self) {
        self.head = self.head.take().unwrap().next;
    }
}

