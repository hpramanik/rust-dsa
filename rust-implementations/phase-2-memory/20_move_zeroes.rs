/// Move Zeroes
///
/// # Rust Features Demonstrated
/// - **In-place Mutation**: Modifying array without extra space
/// - **Two-Pointer Write**: Maintaining a "write position" index
/// - **Conditional Swap**: Only swap when necessary
///
/// # Algorithm
/// Maintain a pointer for the position to place non-zero elements.
/// Iterate through array, swapping non-zero elements to the write position.
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(1)

fn move_zeroes(nums: &mut [i32]) {
    let mut last_non_zero = 0;

    for i in 0..nums.len() {
        if nums[i] != 0 {
            // Only swap if positions differ (optimization)
            if i != last_non_zero {
                nums.swap(last_non_zero, i);
            }
            last_non_zero += 1;
        }
    }
}

/// Alternative: Partition-style
fn move_zeroes_partition(nums: &mut [i32]) {
    let mut write = 0;

    // First pass: move all non-zeroes to front
    for i in 0..nums.len() {
        if nums[i] != 0 {
            nums[write] = nums[i];
            write += 1;
        }
    }

    // Second pass: fill rest with zeroes
    for i in write..nums.len() {
        nums[i] = 0;
    }
}

/// Move specific value to end
fn move_value_to_end(nums: &mut [i32], val: i32) {
    let mut write = 0;

    for i in 0..nums.len() {
        if nums[i] != val {
            nums.swap(write, i);
            write += 1;
        }
    }
}

/// Remove element (return new length)
fn remove_element(nums: &mut [i32], val: i32) -> usize {
    let mut write = 0;

    for i in 0..nums.len() {
        if nums[i] != val {
            nums[write] = nums[i];
            write += 1;
        }
    }

    write
}

/// Count zeroes efficiently
fn count_zeroes_sorted(nums: &[i32]) -> usize {
    // For sorted array, use binary search
    nums.partition_point(|&x| x < 0) + nums.iter().take_while(|&&x| x == 0).count()
}

fn main() {
    println!("=== Move Zeroes ===\n");

    let mut arr = [0, 1, 0, 3, 12];
    println!("Before: {:?}", arr);

    move_zeroes(&mut arr);
    println!("After:  {:?}", arr);

    println!("\n--- Step by Step ---");
    let mut demo = [0, 1, 0, 3, 12];
    println!("Initial: {:?}", demo);

    let mut last_non_zero = 0;
    for i in 0..demo.len() {
        if demo[i] != 0 {
            if i != last_non_zero {
                demo.swap(last_non_zero, i);
                println!("Swap positions {} and {}: {:?}", last_non_zero, i, demo);
            } else {
                println!("Position {} stays: {:?}", i, demo);
            }
            last_non_zero += 1;
        }
    }

    println!("\n--- More Examples ---");
    let cases = [vec![0, 0, 1], vec![1, 0, 1], vec![0], vec![1], vec![2, 1]];

    for mut arr in cases {
        let before = arr.clone();
        move_zeroes(&mut arr);
        println!("{:?} → {:?}", before, arr);
    }

    println!("\n=== Rust Feature: In-place Mutation ===");
    println!();
    println!("The write-pointer pattern:");
    println!("  let mut write = 0;");
    println!("  for i in 0..len {{");
    println!("      if condition(arr[i]) {{");
    println!("          arr.swap(write, i);");
    println!("          write += 1;");
    println!("      }}");
    println!("  }}");
    println!();
    println!("Uses:");
    println!("  • Move zeroes to end");
    println!("  • Remove duplicates");
    println!("  • Filter in-place");
    println!("  • Partition array");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_zeroes() {
        let mut arr = [0, 1, 0, 3, 12];
        move_zeroes(&mut arr);
        assert_eq!(arr, [1, 3, 12, 0, 0]);
    }

    #[test]
    fn test_all_zeroes() {
        let mut arr = [0, 0, 0];
        move_zeroes(&mut arr);
        assert_eq!(arr, [0, 0, 0]);
    }

    #[test]
    fn test_no_zeroes() {
        let mut arr = [1, 2, 3];
        move_zeroes(&mut arr);
        assert_eq!(arr, [1, 2, 3]);
    }

    #[test]
    fn test_single() {
        let mut arr = [0];
        move_zeroes(&mut arr);
        assert_eq!(arr, [0]);

        let mut arr = [1];
        move_zeroes(&mut arr);
        assert_eq!(arr, [1]);
    }

    #[test]
    fn test_partition_matches() {
        let cases = [vec![0, 1, 0, 3, 12], vec![0, 0, 1], vec![1, 0, 1]];

        for arr in cases {
            let mut a = arr.clone();
            let mut b = arr.clone();
            move_zeroes(&mut a);
            move_zeroes_partition(&mut b);
            assert_eq!(a, b);
        }
    }

    #[test]
    fn test_remove_element() {
        let mut arr = [3, 2, 2, 3];
        let new_len = remove_element(&mut arr, 3);
        assert_eq!(new_len, 2);
        assert_eq!(arr[..new_len], [2, 2]);
    }
}
