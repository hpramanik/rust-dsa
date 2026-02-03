/// Binary Search
///
/// # Rust Features Demonstrated
/// - **Ordering Enum**: std::cmp::Ordering for three-way comparison
/// - **Match on Enum**: Pattern matching with Ordering variants
/// - **Range Safety**: Avoiding overflow in midpoint calculation
///
/// # Algorithm
/// For sorted arrays: compare target with middle element.
/// If less, search left half. If greater, search right half.
/// Repeat until found or range is empty.
///
/// # Complexity
/// - Time: O(log n)
/// - Space: O(1)
use std::cmp::Ordering;

fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    let (mut low, mut high) = (0, arr.len());

    while low < high {
        // Safe midpoint calculation (avoids overflow)
        let mid = low + (high - low) / 2;

        // Three-way comparison using Ordering enum
        match arr[mid].cmp(&target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
        }
    }

    None
}

/// Using Rust's built-in binary_search
fn binary_search_builtin(arr: &[i32], target: i32) -> Option<usize> {
    // Returns Result<found_index, insert_position>
    arr.binary_search(&target).ok()
}

/// Find leftmost occurrence (lower bound)
fn lower_bound(arr: &[i32], target: i32) -> usize {
    let (mut low, mut high) = (0, arr.len());

    while low < high {
        let mid = low + (high - low) / 2;
        if arr[mid] < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }

    low
}

/// Find rightmost occurrence (upper bound)
fn upper_bound(arr: &[i32], target: i32) -> usize {
    let (mut low, mut high) = (0, arr.len());

    while low < high {
        let mid = low + (high - low) / 2;
        if arr[mid] <= target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }

    low
}

/// Count occurrences of target
fn count_occurrences(arr: &[i32], target: i32) -> usize {
    upper_bound(arr, target) - lower_bound(arr, target)
}

fn main() {
    println!("=== Binary Search ===\n");

    let arr = [1, 3, 5, 7, 9, 11, 13, 15, 17, 19];
    println!("Sorted Array: {:?}\n", arr);

    let targets = [7, 1, 19, 8];
    for target in targets {
        match binary_search(&arr, target) {
            Some(idx) => println!("Found {} at index {}", target, idx),
            None => println!("{} not found", target),
        }
    }

    println!("\n--- Bounds Example ---");
    let arr2 = [1, 2, 2, 2, 3, 4, 4, 5];
    println!("Array: {:?}", arr2);
    println!(
        "lower_bound(2) = {} (first position)",
        lower_bound(&arr2, 2)
    );
    println!("upper_bound(2) = {} (after last)", upper_bound(&arr2, 2));
    println!("Count of 2s: {}", count_occurrences(&arr2, 2));

    println!("\n=== Rust Feature: Ordering Enum ===");
    println!();
    println!("std::cmp::Ordering has three variants:");
    println!("  Less    - a < b");
    println!("  Equal   - a == b");
    println!("  Greater - a > b");
    println!();
    println!("The cmp() method returns Ordering:");
    println!("  5.cmp(&3) == Ordering::Greater");
    println!("  3.cmp(&5) == Ordering::Less");
    println!("  5.cmp(&5) == Ordering::Equal");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binary_search() {
        let arr = [1, 3, 5, 7, 9, 11, 13];
        assert_eq!(binary_search(&arr, 7), Some(3));
        assert_eq!(binary_search(&arr, 1), Some(0));
        assert_eq!(binary_search(&arr, 13), Some(6));
        assert_eq!(binary_search(&arr, 8), None);
    }

    #[test]
    fn test_empty() {
        let arr: [i32; 0] = [];
        assert_eq!(binary_search(&arr, 1), None);
    }

    #[test]
    fn test_single() {
        assert_eq!(binary_search(&[5], 5), Some(0));
        assert_eq!(binary_search(&[5], 3), None);
    }

    #[test]
    fn test_bounds() {
        let arr = [1, 2, 2, 2, 3, 4];
        assert_eq!(lower_bound(&arr, 2), 1);
        assert_eq!(upper_bound(&arr, 2), 4);
        assert_eq!(count_occurrences(&arr, 2), 3);
    }

    #[test]
    fn test_matches_builtin() {
        let arr = [1, 3, 5, 7, 9, 11, 13];
        for target in 0..20 {
            assert_eq!(
                binary_search(&arr, target),
                binary_search_builtin(&arr, target)
            );
        }
    }
}
