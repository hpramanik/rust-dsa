/// Rotate Array
///
/// # Rust Features Demonstrated
/// - **Slice Methods**: rotate_right(), rotate_left() built-in methods
/// - **Modulo Wrap**: k % len to handle rotations > array length
/// - **Three Reversal Trick**: Classic algorithm using only reverse
///
/// # Algorithm
/// Shift elements right by K positions. Elements that move past
/// the end wrap around to the beginning.
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(1)

fn rotate(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }

    // Handle k > arr.len()
    let k = k % arr.len();

    // Rust provides optimized rotate methods
    // Uses memory moves (memmove) internally for performance
    arr.rotate_right(k);
}

/// Manual implementation using three reversals
fn rotate_manual(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }
    let k = k % arr.len();
    let n = arr.len();

    // Step 1: Reverse entire array
    arr.reverse();

    // Step 2: Reverse first k elements
    arr[..k].reverse();

    // Step 3: Reverse remaining elements
    arr[k..].reverse();
}

/// Rotate left by k positions
fn rotate_left(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }
    let k = k % arr.len();
    arr.rotate_left(k);
}

/// Using extra space (simpler but O(n) space)
fn rotate_with_extra_space(arr: &[i32], k: usize) -> Vec<i32> {
    if arr.is_empty() {
        return vec![];
    }
    let k = k % arr.len();
    let n = arr.len();

    let mut result = vec![0; n];
    for i in 0..n {
        result[(i + k) % n] = arr[i];
    }
    result
}

/// Cyclic replacement (O(1) space, O(n) time)
fn rotate_cyclic(arr: &mut [i32], k: usize) {
    if arr.is_empty() {
        return;
    }
    let n = arr.len();
    let k = k % n;
    if k == 0 {
        return;
    }

    let mut count = 0;
    let mut start = 0;

    while count < n {
        let mut current = start;
        let mut prev = arr[start];

        loop {
            let next = (current + k) % n;
            std::mem::swap(&mut arr[next], &mut prev);
            current = next;
            count += 1;

            if start == current {
                break;
            }
        }

        start += 1;
    }
}

fn main() {
    println!("=== Rotate Array ===\n");

    let original = [1, 2, 3, 4, 5, 6, 7];

    println!("Original: {:?}\n", original);

    // Demonstrate different rotations
    for k in 0..=7 {
        let mut arr = original.clone();
        rotate(&mut arr, k);
        println!("Rotate right {}: {:?}", k, arr);
    }

    println!("\n--- Three Reversal Trick ---");
    let mut demo = [1, 2, 3, 4, 5, 6, 7];
    let k = 3;
    println!("Original:     {:?}, k={}", demo, k);
    demo.reverse();
    println!("Reverse all:  {:?}", demo);
    demo[..k].reverse();
    println!("Reverse [0:{}]: {:?}", k, demo);
    demo[k..].reverse();
    println!("Reverse [{}:]: {:?}", k, demo);

    println!("\n=== Rust Feature: Slice Methods ===");
    println!();
    println!("Rust provides optimized slice operations:");
    println!("  arr.rotate_right(k)  // Elements shift right");
    println!("  arr.rotate_left(k)   // Elements shift left");
    println!("  arr.reverse()        // Reverse in place");
    println!();
    println!("These are implemented using memmove for speed.");
    println!();
    println!("Modulo wrap pattern:");
    println!("  let k = k % arr.len();  // Handle k > len");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate_right() {
        let mut arr = [1, 2, 3, 4, 5, 6, 7];
        rotate(&mut arr, 3);
        assert_eq!(arr, [5, 6, 7, 1, 2, 3, 4]);
    }

    #[test]
    fn test_rotate_left() {
        let mut arr = [1, 2, 3, 4, 5, 6, 7];
        rotate_left(&mut arr, 3);
        assert_eq!(arr, [4, 5, 6, 7, 1, 2, 3]);
    }

    #[test]
    fn test_rotate_full() {
        let mut arr = [1, 2, 3, 4, 5];
        rotate(&mut arr, 5);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_rotate_overflow() {
        let mut arr = [1, 2, 3, 4, 5];
        rotate(&mut arr, 7); // 7 % 5 = 2
        let mut expected = [1, 2, 3, 4, 5];
        rotate(&mut expected, 2);
        assert_eq!(arr, expected);
    }

    #[test]
    fn test_manual_matches_builtin() {
        let original = [1, 2, 3, 4, 5, 6, 7];
        for k in 0..10 {
            let mut a = original.clone();
            let mut b = original.clone();
            rotate(&mut a, k);
            rotate_manual(&mut b, k);
            assert_eq!(a, b, "Failed for k={}", k);
        }
    }

    #[test]
    fn test_empty() {
        let mut arr: [i32; 0] = [];
        rotate(&mut arr, 3);
        assert_eq!(arr, []);
    }
}
