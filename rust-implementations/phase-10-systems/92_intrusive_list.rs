/// Intrusive Linked List - Unsafe structures
use std::ptr::NonNull;

struct IntrusiveNode<T> {
    data: T,
    next: Option<NonNull<IntrusiveNode<T>>>,
    prev: Option<NonNull<IntrusiveNode<T>>>,
}

struct IntrusiveList<T> {
    head: Option<NonNull<IntrusiveNode<T>>>,
    tail: Option<NonNull<IntrusiveNode<T>>>,
}

impl<T> IntrusiveList<T> {
    fn new() -> Self {
        IntrusiveList {
            head: None,
            tail: None,
        }
    }

    fn push_back(&mut self, node: &mut IntrusiveNode<T>) {
        unsafe {
            let node_ptr = NonNull::new_unchecked(node as *mut _);
            node.prev = self.tail;
            node.next = None;

            match self.tail {
                Some(mut tail) => tail.as_mut().next = Some(node_ptr),
                None => self.head = Some(node_ptr),
            }
            self.tail = Some(node_ptr);
        }
    }
}

fn main() {
    let mut node1 = IntrusiveNode {
        data: 1,
        next: None,
        prev: None,
    };
    let mut node2 = IntrusiveNode {
        data: 2,
        next: None,
        prev: None,
    };

    let mut list = IntrusiveList::new();
    list.push_back(&mut node1);
    list.push_back(&mut node2);
    println!("Intrusive list created");
}
