/// Two Sum
///
/// # Rust Features Demonstrated
/// - **HashMap Entry API**: Efficient key-value lookup and insertion
/// - **if let Pattern**: Destructuring Option in conditionals
/// - **Reference Types**: &i32 for borrowed values from HashMap
///
/// # Algorithm
/// For each element, calculate the complement (target - element).
/// Check if complement exists in HashMap. If yes, return both indices.
/// Otherwise, store current element with its index.
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(n)
use std::collections::HashMap;

fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut map: HashMap<i32, usize> = HashMap::new();

    for (i, &n) in nums.iter().enumerate() {
        let complement = target - n;

        // if let destructures the Some variant
        if let Some(&idx) = map.get(&complement) {
            return Some((idx, i));
        }

        map.insert(n, i);
    }

    None
}

/// Find all pairs that sum to target
fn two_sum_all(nums: &[i32], target: i32) -> Vec<(usize, usize)> {
    let mut results = Vec::new();
    let mut map: HashMap<i32, Vec<usize>> = HashMap::new();

    for (i, &n) in nums.iter().enumerate() {
        let complement = target - n;

        if let Some(indices) = map.get(&complement) {
            for &idx in indices {
                results.push((idx, i));
            }
        }

        map.entry(n).or_default().push(i);
    }

    results
}

/// Two pointer approach (for sorted arrays)
fn two_sum_sorted(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let (mut left, mut right) = (0, nums.len().saturating_sub(1));

    while left < right {
        let sum = nums[left] + nums[right];

        use std::cmp::Ordering;
        match sum.cmp(&target) {
            Ordering::Equal => return Some((left, right)),
            Ordering::Less => left += 1,
            Ordering::Greater => right -= 1,
        }
    }

    None
}

/// Three sum (find triplets that sum to target)
fn three_sum(nums: &[i32], target: i32) -> Vec<(i32, i32, i32)> {
    let mut sorted = nums.to_vec();
    sorted.sort();

    let mut results = Vec::new();

    for i in 0..sorted.len().saturating_sub(2) {
        // Skip duplicates
        if i > 0 && sorted[i] == sorted[i - 1] {
            continue;
        }

        let remainder = target - sorted[i];
        let (mut left, mut right) = (i + 1, sorted.len() - 1);

        while left < right {
            let sum = sorted[left] + sorted[right];

            use std::cmp::Ordering;
            match sum.cmp(&remainder) {
                Ordering::Equal => {
                    results.push((sorted[i], sorted[left], sorted[right]));
                    // Skip duplicates
                    while left < right && sorted[left] == sorted[left + 1] {
                        left += 1;
                    }
                    while left < right && sorted[right] == sorted[right - 1] {
                        right -= 1;
                    }
                    left += 1;
                    right -= 1;
                }
                Ordering::Less => left += 1,
                Ordering::Greater => right -= 1,
            }
        }
    }

    results
}

fn main() {
    println!("=== Two Sum ===\n");

    let nums = [2, 7, 11, 15];
    let target = 9;

    println!("Array: {:?}", nums);
    println!("Target: {}", target);

    match two_sum(&nums, target) {
        Some((i, j)) => println!(
            "Found: nums[{}] + nums[{}] = {} + {} = {}",
            i, j, nums[i], nums[j], target
        ),
        None => println!("No solution found"),
    }

    println!("\n--- More Examples ---");
    let examples = [
        (vec![3, 2, 4], 6),
        (vec![3, 3], 6),
        (vec![1, 2, 3, 4, 5], 9),
    ];

    for (nums, target) in examples {
        let result = two_sum(&nums, target);
        println!("{:?}, target={} → {:?}", nums, target, result);
    }

    println!("\n--- Three Sum (target=0) ---");
    let nums = [-1, 0, 1, 2, -1, -4];
    println!("Array: {:?}", nums);
    let triplets = three_sum(&nums, 0);
    for (a, b, c) in &triplets {
        println!("  {} + {} + {} = 0", a, b, c);
    }

    println!("\n=== Rust Feature: HashMap Entry API ===");
    println!();
    println!("Pattern: Check then insert");
    println!("  if let Some(&idx) = map.get(&key) {{");
    println!("      // key exists");
    println!("  }}");
    println!("  map.insert(key, value);");
    println!();
    println!("Or using Entry API:");
    println!("  map.entry(key).or_insert(default)");
    println!("  map.entry(key).or_default()");
    println!();
    println!("The & in Some(&idx) dereferences the stored value.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_sum() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    }

    #[test]
    fn test_no_solution() {
        assert_eq!(two_sum(&[1, 2, 3], 10), None);
    }

    #[test]
    fn test_sorted_version() {
        let sorted = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        assert_eq!(two_sum_sorted(&sorted, 10), Some((0, 8)));
        assert_eq!(two_sum_sorted(&sorted, 5), Some((0, 3)));
    }

    #[test]
    fn test_three_sum() {
        let nums = [-1, 0, 1, 2, -1, -4];
        let result = three_sum(&nums, 0);
        assert!(result.contains(&(-1, -1, 2)));
        assert!(result.contains(&(-1, 0, 1)));
    }

    #[test]
    fn test_two_sum_all() {
        let pairs = two_sum_all(&[1, 2, 3, 2, 1], 3);
        assert!(pairs.len() >= 2); // Multiple pairs sum to 3
    }
}
