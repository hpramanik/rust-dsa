/// Queue (VecDeque)
///
/// # Rust Features Demonstrated
/// - **VecDeque**: Double-ended queue (ring buffer) from standard library
/// - **Standard Library Usage**: Leveraging existing efficient implementations
/// - **FIFO Operations**: First In, First Out semantics
///
/// # Algorithm
/// Queue with enqueue (add to back) and dequeue (remove from front).
/// VecDeque uses a ring buffer for O(1) operations at both ends.
///
/// # Complexity
/// - Enqueue: O(1) amortized
/// - Dequeue: O(1)
/// - Space: O(n)
use std::collections::VecDeque;

/// Queue wrapping VecDeque
#[derive(Debug, Clone)]
struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    /// Create empty queue
    fn new() -> Self {
        Queue {
            items: VecDeque::new(),
        }
    }

    /// Create with capacity
    fn with_capacity(capacity: usize) -> Self {
        Queue {
            items: VecDeque::with_capacity(capacity),
        }
    }

    /// Add to back - O(1) amortized
    fn enqueue(&mut self, val: T) {
        self.items.push_back(val);
    }

    /// Remove from front - O(1)
    fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// Peek at front element
    fn front(&self) -> Option<&T> {
        self.items.front()
    }

    /// Peek at back element
    fn back(&self) -> Option<&T> {
        self.items.back()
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

use std::cmp::Reverse;
/// Priority Queue (using BinaryHeap)
use std::collections::BinaryHeap;

struct MinPriorityQueue<T: Ord> {
    heap: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> MinPriorityQueue<T> {
    fn new() -> Self {
        MinPriorityQueue {
            heap: BinaryHeap::new(),
        }
    }

    fn push(&mut self, val: T) {
        self.heap.push(Reverse(val));
    }

    fn pop(&mut self) -> Option<T> {
        self.heap.pop().map(|Reverse(v)| v)
    }

    fn peek(&self) -> Option<&T> {
        self.heap.peek().map(|Reverse(v)| v)
    }
}

/// Application: BFS Level Order Traversal (simulated)
fn bfs_levels(adj: &[Vec<usize>], start: usize) -> Vec<Vec<usize>> {
    let mut visited = vec![false; adj.len()];
    let mut queue = Queue::new();
    let mut levels = Vec::new();

    queue.enqueue(start);
    visited[start] = true;

    while !queue.is_empty() {
        let level_size = queue.len();
        let mut current_level = Vec::new();

        for _ in 0..level_size {
            if let Some(node) = queue.dequeue() {
                current_level.push(node);

                for &neighbor in &adj[node] {
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        queue.enqueue(neighbor);
                    }
                }
            }
        }

        levels.push(current_level);
    }

    levels
}

fn main() {
    println!("=== Queue (VecDeque) ===\n");

    let mut queue = Queue::new();

    println!("Enqueueing 1, 2, 3, 4, 5...");
    for i in 1..=5 {
        queue.enqueue(i);
        println!(
            "  Enqueue {}: front={:?}, back={:?}",
            i,
            queue.front(),
            queue.back()
        );
    }

    println!("\nDequeueing...");
    while let Some(val) = queue.dequeue() {
        println!("  Dequeue: {}", val);
    }

    println!("\n--- BFS Level Order ---");
    // Simple graph: 0 -> 1,2; 1 -> 3; 2 -> 4
    let graph = vec![
        vec![1, 2], // 0's neighbors
        vec![3],    // 1's neighbors
        vec![4],    // 2's neighbors
        vec![],     // 3's neighbors
        vec![],     // 4's neighbors
    ];

    let levels = bfs_levels(&graph, 0);
    for (i, level) in levels.iter().enumerate() {
        println!("  Level {}: {:?}", i, level);
    }

    println!("\n=== Rust Feature: VecDeque ===");
    println!();
    println!("VecDeque is std's double-ended queue:");
    println!("  use std::collections::VecDeque;");
    println!();
    println!("Internal structure: Ring buffer");
    println!("  • push_back/pop_back: O(1)");
    println!("  • push_front/pop_front: O(1)");
    println!("  • Access by index: O(1)");
    println!();
    println!("Unlike Vec which reallocates on front operations,");
    println!("VecDeque wraps around, making it ideal for queues.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fifo_order() {
        let mut queue = Queue::new();
        queue.enqueue(1);
        queue.enqueue(2);
        queue.enqueue(3);

        assert_eq!(queue.dequeue(), Some(1));
        assert_eq!(queue.dequeue(), Some(2));
        assert_eq!(queue.dequeue(), Some(3));
        assert_eq!(queue.dequeue(), None);
    }

    #[test]
    fn test_front_back() {
        let mut queue = Queue::new();
        assert_eq!(queue.front(), None);
        assert_eq!(queue.back(), None);

        queue.enqueue(1);
        queue.enqueue(2);

        assert_eq!(queue.front(), Some(&1));
        assert_eq!(queue.back(), Some(&2));
    }

    #[test]
    fn test_len() {
        let mut queue = Queue::new();
        assert!(queue.is_empty());

        queue.enqueue(1);
        queue.enqueue(2);
        assert_eq!(queue.len(), 2);

        queue.dequeue();
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn test_min_priority_queue() {
        let mut pq = MinPriorityQueue::new();
        pq.push(5);
        pq.push(2);
        pq.push(8);
        pq.push(1);

        assert_eq!(pq.pop(), Some(1));
        assert_eq!(pq.pop(), Some(2));
        assert_eq!(pq.pop(), Some(5));
        assert_eq!(pq.pop(), Some(8));
    }
}
