/// Find Duplicate
///
/// # Rust Features Demonstrated
/// - **HashSet**: O(1) lookup for seen elements
/// - **insert() Return Value**: Returns false if element already exists
/// - **Pattern Matching in For**: &x to dereference
///
/// # Algorithm
/// Track seen numbers in a HashSet. When inserting, check if it
/// already exists (insert returns false for duplicates).
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(n)
use std::collections::HashSet;

fn find_duplicate(arr: &[i32]) -> Option<i32> {
    let mut seen = HashSet::new();

    for &x in arr {
        // insert() returns false if value was already present
        if !seen.insert(x) {
            return Some(x);
        }
    }

    None
}

/// Find all duplicates
fn find_all_duplicates(arr: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut duplicates = HashSet::new();

    for &x in arr {
        if !seen.insert(x) {
            duplicates.insert(x);
        }
    }

    duplicates.into_iter().collect()
}

/// Count occurrences of each element
fn count_elements(arr: &[i32]) -> std::collections::HashMap<i32, usize> {
    let mut counts = std::collections::HashMap::new();
    for &x in arr {
        *counts.entry(x).or_insert(0) += 1;
    }
    counts
}

/// Has any duplicates (boolean)
fn has_duplicates(arr: &[i32]) -> bool {
    let mut seen = HashSet::new();
    arr.iter().any(|x| !seen.insert(x))
}

/// Check if all elements are unique
fn all_unique(arr: &[i32]) -> bool {
    let set: HashSet<_> = arr.iter().collect();
    set.len() == arr.len()
}

/// Find first duplicate using Floyd's cycle detection (for arrays 1..n)
fn find_duplicate_floyd(nums: &[i32]) -> Option<i32> {
    if nums.len() < 2 {
        return None;
    }

    // Treat array values as next pointers
    let mut slow = nums[0];
    let mut fast = nums[0];

    // Find intersection point
    loop {
        slow = nums[slow as usize];
        fast = nums[nums[fast as usize] as usize];
        if slow == fast {
            break;
        }
    }

    // Find entrance to cycle
    slow = nums[0];
    while slow != fast {
        slow = nums[slow as usize];
        fast = nums[fast as usize];
    }

    Some(slow)
}

fn main() {
    println!("=== Find Duplicate ===\n");

    let arr = [1, 3, 4, 2, 2];
    println!("Array: {:?}", arr);

    match find_duplicate(&arr) {
        Some(dup) => println!("First duplicate: {}", dup),
        None => println!("No duplicates found"),
    }

    println!("\n--- More Examples ---");
    let arrays = [
        vec![1, 2, 3, 4, 5],
        vec![1, 2, 3, 2, 5],
        vec![1, 1, 1, 1, 1],
        vec![5, 4, 3, 2, 1, 2, 3],
    ];

    for arr in &arrays {
        let dups = find_all_duplicates(arr);
        println!("{:?}", arr);
        println!(
            "  Has dups: {}, All dups: {:?}\n",
            has_duplicates(arr),
            dups
        );
    }

    println!("=== Rust Feature: HashSet Ownership ===");
    println!();
    println!("HashSet::insert() has a clever return value:");
    println!("  true  - element was newly inserted");
    println!("  false - element already existed");
    println!();
    println!("This enables a common pattern:");
    println!("  if !seen.insert(x) {{");
    println!("      // x was a duplicate!");
    println!("  }}");
    println!();
    println!("Key HashSet methods:");
    println!("  insert(v) -> bool    // Add, return if new");
    println!("  contains(&v) -> bool // Check existence");
    println!("  remove(&v) -> bool   // Remove, return if existed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_duplicate() {
        assert_eq!(find_duplicate(&[1, 3, 4, 2, 2]), Some(2));
        assert_eq!(find_duplicate(&[3, 1, 3, 4, 2]), Some(3));
    }

    #[test]
    fn test_no_duplicate() {
        assert_eq!(find_duplicate(&[1, 2, 3, 4, 5]), None);
    }

    #[test]
    fn test_all_same() {
        assert_eq!(find_duplicate(&[1, 1, 1, 1]), Some(1));
    }

    #[test]
    fn test_find_all_duplicates() {
        let dups: HashSet<_> = find_all_duplicates(&[1, 2, 2, 3, 3, 3])
            .into_iter()
            .collect();
        assert_eq!(dups, [2, 3].into_iter().collect());
    }

    #[test]
    fn test_has_duplicates() {
        assert!(!has_duplicates(&[1, 2, 3, 4, 5]));
        assert!(has_duplicates(&[1, 2, 3, 2, 5]));
    }

    #[test]
    fn test_all_unique() {
        assert!(all_unique(&[1, 2, 3, 4, 5]));
        assert!(!all_unique(&[1, 2, 3, 2, 5]));
    }
}
