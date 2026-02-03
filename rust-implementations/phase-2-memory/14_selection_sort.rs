/// Selection Sort
///
/// # Rust Features Demonstrated
/// - **Nested Ranges**: Using ranges (i+1)..len in loops
/// - **Mutable Index**: Tracking minimum index during search
/// - **In-place Modification**: Sorting without extra memory
///
/// # Algorithm
/// Find the minimum element in unsorted portion and swap it with
/// the first unsorted element. Repeat until sorted.
///
/// # Complexity
/// - Time: O(n²) always
/// - Space: O(1)

fn selection_sort(arr: &mut [i32]) {
    let len = arr.len();

    for i in 0..len {
        // Find minimum in unsorted portion
        let mut min_idx = i;

        // Nested range: (i+1)..len
        for j in (i + 1)..len {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
        }

        // Swap minimum with first unsorted element
        arr.swap(i, min_idx);
    }
}

/// Using iterator to find minimum
fn selection_sort_iter(arr: &mut [i32]) {
    let len = arr.len();

    for i in 0..len {
        // Find index of minimum in arr[i..]
        if let Some((min_offset, _)) = arr[i..].iter().enumerate().min_by_key(|&(_, v)| v) {
            arr.swap(i, i + min_offset);
        }
    }
}

/// Generic selection sort
fn selection_sort_generic<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    for i in 0..len {
        let mut min_idx = i;
        for j in (i + 1)..len {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
        }
        arr.swap(i, min_idx);
    }
}

/// Double selection sort (min and max simultaneously)
fn double_selection_sort(arr: &mut [i32]) {
    if arr.len() <= 1 {
        return;
    }

    let mut left = 0;
    let mut right = arr.len() - 1;

    while left < right {
        let mut min_idx = left;
        let mut max_idx = left;

        for i in left..=right {
            if arr[i] < arr[min_idx] {
                min_idx = i;
            }
            if arr[i] > arr[max_idx] {
                max_idx = i;
            }
        }

        // Place minimum at left
        arr.swap(left, min_idx);

        // Update max_idx if it was at left
        if max_idx == left {
            max_idx = min_idx;
        }

        // Place maximum at right
        arr.swap(right, max_idx);

        left += 1;
        right -= 1;
    }
}

fn main() {
    println!("=== Selection Sort ===\n");

    let mut arr = [64, 25, 12, 22, 11];
    println!("Before: {:?}", arr);

    selection_sort(&mut arr);
    println!("After:  {:?}", arr);

    println!("\n--- Step by Step ---");
    let mut demo = [64, 25, 12, 22, 11];
    println!("Initial: {:?}", demo);

    for i in 0..demo.len() {
        let mut min_idx = i;
        for j in (i + 1)..demo.len() {
            if demo[j] < demo[min_idx] {
                min_idx = j;
            }
        }
        demo.swap(i, min_idx);
        println!("Pass {}: {:?} (placed {})", i + 1, demo, demo[i]);
    }

    println!("\n=== Rust Feature: Nested Ranges ===");
    println!();
    println!("Ranges can start from computed values:");
    println!("  for i in 0..len {{ }}          // 0 to len-1");
    println!("  for j in (i+1)..len {{ }}      // i+1 to len-1");
    println!("  for k in i..=j {{ }}           // i to j inclusive");
    println!();
    println!("This avoids off-by-one errors common in C:");
    println!("  C:    for (j = i+1; j < len; j++)");
    println!("  Rust: for j in (i+1)..len");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_sort() {
        let mut arr = [64, 25, 12, 22, 11];
        selection_sort(&mut arr);
        assert_eq!(arr, [11, 12, 22, 25, 64]);
    }

    #[test]
    fn test_already_sorted() {
        let mut arr = [1, 2, 3, 4, 5];
        selection_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_reverse_sorted() {
        let mut arr = [5, 4, 3, 2, 1];
        selection_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_duplicates() {
        let mut arr = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];
        selection_sort(&mut arr);
        assert_eq!(arr, [1, 1, 2, 3, 3, 4, 5, 5, 5, 6, 9]);
    }

    #[test]
    fn test_iter_version_matches() {
        let original = [64, 25, 12, 22, 11, 90, 45];
        let mut a = original.clone();
        let mut b = original.clone();
        selection_sort(&mut a);
        selection_sort_iter(&mut b);
        assert_eq!(a, b);
    }
}
