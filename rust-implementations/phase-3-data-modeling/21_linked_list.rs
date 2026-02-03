/// Singly Linked List
///
/// # Rust Features Demonstrated
/// - **Box**: Heap allocation for recursive types (required for sized types)
/// - **Enum for Recursive Structures**: Node::Empty vs Node::Cons pattern
/// - **std::mem::replace**: Safely swap values while maintaining ownership
///
/// # Algorithm
/// Linked list with nodes containing value and pointer to next node.
/// Operations: push, pop, peek, iterate.
///
/// # Complexity
/// - Push/Pop (front): O(1)
/// - Search: O(n)
/// - Space: O(n)

/// Node enum - either Empty or contains value and next node
#[derive(Clone, Debug)]
enum Node<T> {
    Empty,
    Cons(T, Box<Node<T>>), // Box is required for recursive types
}

/// Linked List wrapper
#[derive(Clone, Debug)]
struct LinkedList<T> {
    head: Node<T>,
    len: usize,
}

impl<T> LinkedList<T> {
    /// Create empty list
    fn new() -> Self {
        LinkedList {
            head: Node::Empty,
            len: 0,
        }
    }

    /// Push to front - O(1)
    fn push(&mut self, val: T) {
        // std::mem::replace swaps self.head with Empty, returning old head
        let old_head = std::mem::replace(&mut self.head, Node::Empty);
        self.head = Node::Cons(val, Box::new(old_head));
        self.len += 1;
    }

    /// Pop from front - O(1)
    fn pop(&mut self) -> Option<T> {
        // Take ownership of current head
        let old_head = std::mem::replace(&mut self.head, Node::Empty);

        match old_head {
            Node::Empty => None,
            Node::Cons(val, next) => {
                self.head = *next; // Dereference Box
                self.len -= 1;
                Some(val)
            }
        }
    }

    /// Peek at front - O(1)
    fn peek(&self) -> Option<&T> {
        match &self.head {
            Node::Empty => None,
            Node::Cons(val, _) => Some(val),
        }
    }

    /// Check if empty
    fn is_empty(&self) -> bool {
        matches!(self.head, Node::Empty)
    }

    /// Get length
    fn len(&self) -> usize {
        self.len
    }
}

/// Alternative implementation using Option instead of Empty variant
struct ListNode<T> {
    val: T,
    next: Option<Box<ListNode<T>>>,
}

struct LinkedList2<T> {
    head: Option<Box<ListNode<T>>>,
}

impl<T> LinkedList2<T> {
    fn new() -> Self {
        LinkedList2 { head: None }
    }

    fn push(&mut self, val: T) {
        let new_node = Box::new(ListNode {
            val,
            next: self.head.take(), // take() replaces with None and returns old value
        });
        self.head = Some(new_node);
    }

    fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.val
        })
    }
}

fn main() {
    println!("=== Singly Linked List ===\n");

    let mut list = LinkedList::new();

    println!("Pushing 1, 2, 3...");
    list.push(1);
    list.push(2);
    list.push(3);

    println!("List: {:?}", list);
    println!("Length: {}", list.len());
    println!("Peek: {:?}", list.peek());

    println!("\nPopping...");
    while let Some(val) = list.pop() {
        println!("  Popped: {}", val);
    }

    println!("Is empty: {}", list.is_empty());

    println!("\n=== Rust Feature: Box ===");
    println!();
    println!("Box<T> is needed for recursive types:");
    println!("  enum Node<T> {{");
    println!("      Empty,");
    println!("      Cons(T, Box<Node<T>>),  // Box adds indirection");
    println!("  }}");
    println!();
    println!("Without Box, the type would have infinite size:");
    println!("  Node = T + Node = T + T + Node = T + T + T + ... ∞");
    println!();
    println!("Box provides a pointer with known size (8 bytes on 64-bit).");
    println!();
    println!("std::mem::replace is essential for ownership manipulation:");
    println!("  let old = std::mem::replace(&mut self.head, Node::Empty);");
    println!("  // Now we OWN old and can manipulate it");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        let mut list = LinkedList::new();
        list.push(1);
        list.push(2);
        list.push(3);

        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
    }

    #[test]
    fn test_peek() {
        let mut list = LinkedList::new();
        assert_eq!(list.peek(), None);

        list.push(42);
        assert_eq!(list.peek(), Some(&42));

        list.pop();
        assert_eq!(list.peek(), None);
    }

    #[test]
    fn test_length() {
        let mut list = LinkedList::new();
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());

        list.push(1);
        list.push(2);
        assert_eq!(list.len(), 2);

        list.pop();
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn test_option_version() {
        let mut list = LinkedList2::new();
        list.push(1);
        list.push(2);

        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
    }
}
