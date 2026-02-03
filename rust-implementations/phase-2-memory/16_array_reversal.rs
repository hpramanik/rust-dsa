/// Array Reversal
///
/// # Rust Features Demonstrated
/// - **Two-Pointer Technique**: Classic algorithm pattern
/// - **Boundary Checks**: is_empty() guard
/// - **Simultaneous Update**: While with dual counters
///
/// # Algorithm
/// Use two pointers starting at opposite ends.
/// Swap elements at both positions, then move pointers toward center.
///
/// # Complexity
/// - Time: O(n/2) = O(n)
/// - Space: O(1)

fn reverse_array(arr: &mut [i32]) {
    if arr.is_empty() {
        return;
    }

    let (mut left, mut right) = (0, arr.len() - 1);

    while left < right {
        arr.swap(left, right);
        left += 1;
        right -= 1;
    }
}

/// Using Rust's built-in reverse
fn reverse_builtin(arr: &mut [i32]) {
    arr.reverse();
}

/// Using iterator (creates new Vec)
fn reverse_iter(arr: &[i32]) -> Vec<i32> {
    arr.iter().rev().cloned().collect()
}

/// Reverse in chunks (rotate left/right)
fn rotate_left(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }
    let k = k % arr.len();
    arr.rotate_left(k);
}

fn rotate_right(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }
    let k = k % arr.len();
    arr.rotate_right(k);
}

/// Reverse portion using three-reversal trick
fn rotate_using_reverse(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }
    let k = k % arr.len();
    let n = arr.len();

    // Reverse first k elements
    arr[..k].reverse();
    // Reverse remaining elements
    arr[k..].reverse();
    // Reverse entire array
    arr.reverse();
    // This effectively rotates right by k
}

/// Reverse elements in range
fn reverse_range(arr: &mut [i32], start: usize, end: usize) {
    if start >= end || end > arr.len() {
        return;
    }
    arr[start..end].reverse();
}

fn main() {
    println!("=== Array Reversal ===\n");

    let mut arr = [1, 2, 3, 4, 5];
    println!("Before: {:?}", arr);

    reverse_array(&mut arr);
    println!("After:  {:?}", arr);

    println!("\n--- Step by Step ---");
    let mut demo = [1, 2, 3, 4, 5, 6, 7];
    println!("Initial: {:?}", demo);

    let mut left = 0;
    let mut right = demo.len() - 1;
    while left < right {
        demo.swap(left, right);
        println!("Swap positions {} and {}: {:?}", left, right, demo);
        left += 1;
        right -= 1;
    }

    println!("\n--- Rotation ---");
    let mut rot = [1, 2, 3, 4, 5, 6, 7];
    println!("Original: {:?}", rot);

    rotate_left(&mut rot, 2);
    println!("Rotate left 2: {:?}", rot);

    let mut rot2 = [1, 2, 3, 4, 5, 6, 7];
    rotate_right(&mut rot2, 2);
    println!("Rotate right 2: {:?}", rot2);

    println!("\n=== Rust Feature: Two-Pointer Iteration ===");
    println!();
    println!("Classic two-pointer pattern:");
    println!("  let (mut left, mut right) = (0, len - 1);");
    println!("  while left < right {{");
    println!("      // process arr[left] and arr[right]");
    println!("      left += 1;");
    println!("      right -= 1;");
    println!("  }}");
    println!();
    println!("Common applications:");
    println!("  • Reversing arrays");
    println!("  • Palindrome checking");
    println!("  • Two Sum (sorted array)");
    println!("  • Container with most water");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse() {
        let mut arr = [1, 2, 3, 4, 5];
        reverse_array(&mut arr);
        assert_eq!(arr, [5, 4, 3, 2, 1]);
    }

    #[test]
    fn test_reverse_even() {
        let mut arr = [1, 2, 3, 4];
        reverse_array(&mut arr);
        assert_eq!(arr, [4, 3, 2, 1]);
    }

    #[test]
    fn test_empty_and_single() {
        let mut empty: [i32; 0] = [];
        reverse_array(&mut empty);
        assert_eq!(empty, []);

        let mut single = [42];
        reverse_array(&mut single);
        assert_eq!(single, [42]);
    }

    #[test]
    fn test_matches_builtin() {
        let mut a = [1, 2, 3, 4, 5, 6, 7];
        let mut b = a.clone();
        reverse_array(&mut a);
        reverse_builtin(&mut b);
        assert_eq!(a, b);
    }

    #[test]
    fn test_rotation() {
        let mut arr = [1, 2, 3, 4, 5];
        rotate_left(&mut arr, 2);
        assert_eq!(arr, [3, 4, 5, 1, 2]);

        let mut arr = [1, 2, 3, 4, 5];
        rotate_right(&mut arr, 2);
        assert_eq!(arr, [4, 5, 1, 2, 3]);
    }
}
