use std::cell::RefCell;
/// Doubly Linked List - Rc, RefCell, Weak for bidirectional pointers
use std::rc::{Rc, Weak};

struct Node<T> {
    val: T,
    next: Option<Rc<RefCell<Node<T>>>>,
    prev: Option<Weak<RefCell<Node<T>>>>,
}

struct DoublyLinkedList<T> {
    head: Option<Rc<RefCell<Node<T>>>>,
    tail: Option<Weak<RefCell<Node<T>>>>,
}

impl<T> DoublyLinkedList<T> {
    fn new() -> Self {
        Self {
            head: None,
            tail: None,
        }
    }

    fn push_back(&mut self, val: T) {
        let new_node = Rc::new(RefCell::new(Node {
            val,
            next: None,
            prev: None,
        }));
        match self.tail.take() {
            Some(old_tail) => {
                if let Some(old) = old_tail.upgrade() {
                    old.borrow_mut().next = Some(Rc::clone(&new_node));
                    new_node.borrow_mut().prev = Some(Weak::clone(&old_tail));
                }
            }
            None => self.head = Some(Rc::clone(&new_node)),
        }
        self.tail = Some(Rc::downgrade(&new_node));
    }
}

fn main() {
    let mut list = DoublyLinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_back(3);
    println!("Doubly linked list created with Rc/RefCell/Weak");
}
