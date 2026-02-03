/// Stack (Vec-based)
///
/// # Rust Features Demonstrated
/// - **Composition**: Wrapping Vec to create restricted API
/// - **API Design**: Only expose stack operations (LIFO)
/// - **Generic Implementation**: Works with any type T
///
/// # Algorithm
/// LIFO (Last In, First Out) data structure.
/// Push adds to top, Pop removes from top.
///
/// # Complexity
/// - Push: O(1) amortized
/// - Pop: O(1)
/// - Peek: O(1)
/// - Space: O(n)

/// Stack wrapping Vec - restricts API to LIFO operations only
#[derive(Debug, Clone)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Create empty stack
    fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Create stack with initial capacity
    fn with_capacity(capacity: usize) -> Self {
        Stack {
            items: Vec::with_capacity(capacity),
        }
    }

    /// Push element onto stack - O(1) amortized
    fn push(&mut self, val: T) {
        self.items.push(val);
    }

    /// Pop element from stack - O(1)
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Peek at top element - O(1)
    fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Mutable peek
    fn peek_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }

    /// Check if empty
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Get size
    fn len(&self) -> usize {
        self.items.len()
    }

    /// Clear all elements
    fn clear(&mut self) {
        self.items.clear();
    }
}

/// Enable iteration over stack (from top to bottom)
impl<T> IntoIterator for Stack<T> {
    type Item = T;
    type IntoIter = std::iter::Rev<std::vec::IntoIter<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter().rev()
    }
}

/// Application: Balanced parentheses checker
fn is_balanced(s: &str) -> bool {
    let mut stack = Stack::new();

    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }
            }
            _ => {}
        }
    }

    stack.is_empty()
}

/// Application: Reverse string using stack
fn reverse_string(s: &str) -> String {
    let mut stack = Stack::new();

    for c in s.chars() {
        stack.push(c);
    }

    let mut result = String::new();
    while let Some(c) = stack.pop() {
        result.push(c);
    }

    result
}

fn main() {
    println!("=== Stack (Vec-based) ===\n");

    let mut stack = Stack::new();

    println!("Pushing 1, 2, 3, 4, 5...");
    for i in 1..=5 {
        stack.push(i);
        println!("  Push {}: top = {:?}", i, stack.peek());
    }

    println!("\nPopping...");
    while let Some(val) = stack.pop() {
        println!("  Pop: {}", val);
    }

    println!("\n--- Balanced Parentheses ---");
    let tests = ["(())", "([{}])", "(()", "([)]", ""];
    for s in tests {
        println!(
            "  \"{}\" → {}",
            s,
            if is_balanced(s) {
                "✓ balanced"
            } else {
                "✗ unbalanced"
            }
        );
    }

    println!("\n--- Reverse String ---");
    let s = "Hello, World!";
    println!("  \"{}\" → \"{}\"", s, reverse_string(s));

    println!("\n=== Rust Feature: Composition ===");
    println!();
    println!("Wrapping Vec creates a restricted, type-safe API:");
    println!("  struct Stack<T> {{ items: Vec<T> }}");
    println!();
    println!("Benefits:");
    println!("  • Users can only use stack operations");
    println!("  • No accidental index access");
    println!("  • Clear semantic meaning");
    println!("  • Can add custom behavior (e.g., capacity limits)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        stack.push(3);

        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_peek() {
        let mut stack = Stack::new();
        assert_eq!(stack.peek(), None);

        stack.push(42);
        assert_eq!(stack.peek(), Some(&42));

        // Peek doesn't remove
        assert_eq!(stack.peek(), Some(&42));
    }

    #[test]
    fn test_len() {
        let mut stack = Stack::new();
        assert!(stack.is_empty());

        stack.push(1);
        stack.push(2);
        assert_eq!(stack.len(), 2);

        stack.pop();
        assert_eq!(stack.len(), 1);
    }

    #[test]
    fn test_balanced() {
        assert!(is_balanced("()"));
        assert!(is_balanced("([{}])"));
        assert!(is_balanced(""));
        assert!(!is_balanced("("));
        assert!(!is_balanced("([)]"));
    }

    #[test]
    fn test_reverse() {
        assert_eq!(reverse_string("hello"), "olleh");
        assert_eq!(reverse_string(""), "");
        assert_eq!(reverse_string("a"), "a");
    }
}
