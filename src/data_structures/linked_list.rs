struct SingleNode<T> {
    element: T,
    next: Option<Box<T>>,
}

struct SingleLinkedList<T>{
    first: Option<Box<SingleNode<T>>>
}

