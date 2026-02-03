use std::cmp::Reverse;
/// Min/Max Heap
///
/// # Rust Features Demonstrated
/// - **BinaryHeap**: Standard library max-heap
/// - **Reverse Wrapper**: Convert max-heap to min-heap
/// - **Ord Trait**: Required for heap ordering
///
/// # Algorithm
/// Heap: Complete binary tree with heap property
/// Max-Heap: Parent >= children
/// Min-Heap: Parent <= children
///
/// # Complexity
/// - Push: O(log n)
/// - Pop: O(log n)
/// - Peek: O(1)
use std::collections::BinaryHeap;

/// Find k smallest elements using max-heap of size k
fn k_smallest(nums: Vec<i32>, k: usize) -> Vec<i32> {
    // BinaryHeap is a max-heap by default
    let mut heap = BinaryHeap::new();

    for n in nums {
        heap.push(n);
        // Keep only k smallest by removing largest when size > k
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.into_sorted_vec()
}

/// Find k largest elements
fn k_largest(nums: Vec<i32>, k: usize) -> Vec<i32> {
    // Use Reverse to create min-heap behavior
    let mut heap = BinaryHeap::new();

    for n in nums {
        heap.push(Reverse(n));
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.into_iter().map(|Reverse(x)| x).collect()
}

/// Kth largest element
fn kth_largest(nums: &[i32], k: usize) -> Option<i32> {
    if k == 0 || k > nums.len() {
        return None;
    }

    // Min-heap of size k
    let mut heap = BinaryHeap::new();

    for &n in nums {
        heap.push(Reverse(n));
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.peek().map(|Reverse(x)| *x)
}

/// Merge k sorted arrays
fn merge_k_sorted(arrays: Vec<Vec<i32>>) -> Vec<i32> {
    // Min-heap of (value, array_index, element_index)
    let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::new();

    // Add first element from each array
    for (i, arr) in arrays.iter().enumerate() {
        if !arr.is_empty() {
            heap.push(Reverse((arr[0], i, 0)));
        }
    }

    let mut result = Vec::new();

    while let Some(Reverse((val, arr_idx, elem_idx))) = heap.pop() {
        result.push(val);

        // Add next element from same array
        if elem_idx + 1 < arrays[arr_idx].len() {
            heap.push(Reverse((
                arrays[arr_idx][elem_idx + 1],
                arr_idx,
                elem_idx + 1,
            )));
        }
    }

    result
}

/// Median finder using two heaps
struct MedianFinder {
    // Max-heap for lower half
    lower: BinaryHeap<i32>,
    // Min-heap for upper half
    upper: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    fn new() -> Self {
        MedianFinder {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
        }
    }

    fn add(&mut self, num: i32) {
        // Add to lower half first
        self.lower.push(num);

        // Move largest from lower to upper
        if let Some(max_lower) = self.lower.pop() {
            self.upper.push(Reverse(max_lower));
        }

        // Balance: lower can have at most 1 more element
        if self.upper.len() > self.lower.len() {
            if let Some(Reverse(min_upper)) = self.upper.pop() {
                self.lower.push(min_upper);
            }
        }
    }

    fn median(&self) -> Option<f64> {
        match (self.lower.len(), self.upper.len()) {
            (0, 0) => None,
            (l, u) if l > u => self.lower.peek().map(|&x| x as f64),
            _ => {
                let a = self.lower.peek().map(|&x| x as f64)?;
                let b = self.upper.peek().map(|Reverse(x)| *x as f64)?;
                Some((a + b) / 2.0)
            }
        }
    }
}

fn main() {
    println!("=== Min/Max Heap ===\n");

    let nums = vec![3, 2, 1, 5, 6, 4];
    println!("Array: {:?}", nums);

    println!("\nK smallest (k=2): {:?}", k_smallest(nums.clone(), 2));
    println!("K largest (k=3): {:?}", k_largest(nums.clone(), 3));
    println!("3rd largest: {:?}", kth_largest(&nums, 3));

    println!("\n--- Merge K Sorted Arrays ---");
    let arrays = vec![vec![1, 4, 7], vec![2, 5, 8], vec![3, 6, 9]];
    println!("Arrays: {:?}", arrays);
    println!("Merged: {:?}", merge_k_sorted(arrays));

    println!("\n--- Median Finder ---");
    let mut mf = MedianFinder::new();
    for n in [1, 2, 3, 4, 5] {
        mf.add(n);
        println!("After adding {}: median = {:?}", n, mf.median());
    }

    println!("\n=== Rust Feature: Reverse Wrapper ===");
    println!();
    println!("BinaryHeap is max-heap. For min-heap, use Reverse:");
    println!("  use std::cmp::Reverse;");
    println!();
    println!("  // Min-heap");
    println!("  heap.push(Reverse(value));");
    println!("  if let Some(Reverse(min)) = heap.pop() {{ ... }}");
    println!();
    println!("Reverse inverts the Ord comparison.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_k_smallest() {
        assert_eq!(k_smallest(vec![3, 2, 1, 5, 6, 4], 2), vec![1, 2]);
    }

    #[test]
    fn test_k_largest() {
        let mut result = k_largest(vec![3, 2, 1, 5, 6, 4], 2);
        result.sort();
        assert_eq!(result, vec![5, 6]);
    }

    #[test]
    fn test_kth_largest() {
        assert_eq!(kth_largest(&[3, 2, 1, 5, 6, 4], 2), Some(5));
        assert_eq!(kth_largest(&[3, 2, 3, 1, 2, 4, 5, 5, 6], 4), Some(4));
    }

    #[test]
    fn test_merge_k_sorted() {
        let arrays = vec![vec![1, 4], vec![2, 5], vec![3, 6]];
        assert_eq!(merge_k_sorted(arrays), vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_median_finder() {
        let mut mf = MedianFinder::new();
        mf.add(1);
        assert_eq!(mf.median(), Some(1.0));
        mf.add(2);
        assert_eq!(mf.median(), Some(1.5));
        mf.add(3);
        assert_eq!(mf.median(), Some(2.0));
    }
}
