/// Bubble Sort
///
/// # Rust Features Demonstrated
/// - **Mutable Slices**: &mut [T] allows modifying borrowed data
/// - **swap()**: Safe element swapping without manual temp variable
/// - **saturating_sub()**: Subtraction that clamps to 0 instead of panicking
///
/// # Algorithm
/// Repeatedly swap adjacent elements if they are in wrong order.
/// After each pass, the largest unsorted element "bubbles up" to its position.
///
/// # Complexity
/// - Time: O(n²) worst/average, O(n) best (already sorted)
/// - Space: O(1)

fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();

    for i in 0..n {
        // saturating_sub prevents underflow (returns 0 if result would be negative)
        for j in 0..n.saturating_sub(1 + i) {
            if arr[j] > arr[j + 1] {
                // swap() is a safe method that doesn't require unsafe code
                arr.swap(j, j + 1);
            }
        }
    }
}

/// Optimized: Stop early if no swaps occurred
fn bubble_sort_optimized(arr: &mut [i32]) {
    let n = arr.len();

    for i in 0..n {
        let mut swapped = false;

        for j in 0..n.saturating_sub(1 + i) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }

        // If no swaps, array is sorted
        if !swapped {
            break;
        }
    }
}

/// Generic bubble sort
fn bubble_sort_generic<T: Ord>(arr: &mut [T]) {
    let n = arr.len();
    for i in 0..n {
        let mut swapped = false;
        for j in 0..n.saturating_sub(1 + i) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }
}

/// Returns sorted copy without modifying original
fn bubble_sort_copy(arr: &[i32]) -> Vec<i32> {
    let mut result = arr.to_vec();
    bubble_sort(&mut result);
    result
}

fn main() {
    println!("=== Bubble Sort ===\n");

    let mut arr = [64, 34, 25, 12, 22, 11, 90];
    println!("Before: {:?}", arr);

    bubble_sort(&mut arr);
    println!("After:  {:?}", arr);

    // Test with different arrays
    println!("\n--- More Examples ---");

    let arrays = [
        vec![5, 1, 4, 2, 8],
        vec![1, 2, 3, 4, 5], // Already sorted
        vec![5, 4, 3, 2, 1], // Reverse sorted
    ];

    for arr in arrays {
        let sorted = bubble_sort_copy(&arr);
        println!("{:?} → {:?}", arr, sorted);
    }

    println!("\n=== Rust Feature: Mutable Slices ===");
    println!();
    println!("&mut [T] allows modification of borrowed data:");
    println!("  fn sort(arr: &mut [i32]) {{ ... }}");
    println!();
    println!("The swap() method is safe because:");
    println!("  • It checks bounds at runtime");
    println!("  • Handles the temporary variable internally");
    println!("  • Works with any indexable type");
    println!();
    println!("Without swap(), you'd need unsafe code or:");
    println!("  let temp = arr[i];");
    println!("  arr[i] = arr[j];  // ERROR: can't move twice");
    println!("  arr[j] = temp;");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble_sort() {
        let mut arr = [64, 34, 25, 12, 22, 11, 90];
        bubble_sort(&mut arr);
        assert_eq!(arr, [11, 12, 22, 25, 34, 64, 90]);
    }

    #[test]
    fn test_already_sorted() {
        let mut arr = [1, 2, 3, 4, 5];
        bubble_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_reverse_sorted() {
        let mut arr = [5, 4, 3, 2, 1];
        bubble_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_empty_and_single() {
        let mut empty: [i32; 0] = [];
        bubble_sort(&mut empty);
        assert_eq!(empty, []);

        let mut single = [42];
        bubble_sort(&mut single);
        assert_eq!(single, [42]);
    }

    #[test]
    fn test_optimized_matches() {
        for _ in 0..100 {
            let arr: Vec<i32> = (0..20).map(|_| rand::random::<i32>() % 100).collect();
            let mut a = arr.clone();
            let mut b = arr.clone();
            bubble_sort(&mut a);
            bubble_sort_optimized(&mut b);
            assert_eq!(a, b);
        }
    }
}

// Simple random for testing
mod rand {
    use std::cell::Cell;
    thread_local!(static SEED: Cell<u64> = Cell::new(12345));

    pub fn random<T: From<i32>>() -> T {
        SEED.with(|s| {
            let x = s.get().wrapping_mul(1103515245).wrapping_add(12345);
            s.set(x);
            T::from((x >> 16) as i32)
        })
    }
}
