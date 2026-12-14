#[derive(Debug)]
struct Node <T> {
    pub element: T,
    pub next: Option<Box<Node<T>>>
}

#[derive(Debug)]
pub struct Stack<T> {
    pub top: Option<Box<Node<T>>>
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { top: None }
    }

    pub fn push(&mut self, val: T) {

        let new_node:Box<Node<T>> = Box::new(Node {
            element: val,
            next: self.top.take(),
        });
        
        self.top = Some(new_node);
    }

    pub fn pop(&mut self) {
        self.top = self.top.take().unwrap().next;
    }

    pub fn get_element(&self) -> T 
    where 
        T: Clone, 
    {
        self.top.as_ref().unwrap().element.clone()
    }
}