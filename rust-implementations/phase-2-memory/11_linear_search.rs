/// Linear Search
///
/// # Rust Features Demonstrated
/// - **Slices**: &[T] allows accepting any contiguous collection
/// - **Option Return**: Return Some(index) or None
/// - **enumerate()**: Iterate with indices
/// - **Pattern Matching in For**: Destructure while iterating
///
/// # Algorithm
/// Iterate through the array sequentially, comparing each element
/// with the target until a match is found.
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(1)

fn linear_search(arr: &[i32], target: i32) -> Option<usize> {
    // enumerate() adds index to each element
    // &item dereferences the element
    for (i, &item) in arr.iter().enumerate() {
        if item == target {
            return Some(i);
        }
    }
    None
}

/// Using position() iterator method
fn linear_search_position(arr: &[i32], target: i32) -> Option<usize> {
    arr.iter().position(|&x| x == target)
}

/// Find all occurrences
fn find_all(arr: &[i32], target: i32) -> Vec<usize> {
    arr.iter()
        .enumerate()
        .filter(|(_, &x)| x == target)
        .map(|(i, _)| i)
        .collect()
}

/// Generic linear search
fn linear_search_generic<T: PartialEq>(arr: &[T], target: &T) -> Option<usize> {
    arr.iter().position(|x| x == target)
}

fn main() {
    println!("=== Linear Search ===\n");

    let arr = [64, 34, 25, 12, 22, 11, 90, 25];
    println!("Array: {:?}\n", arr);

    let targets = [25, 11, 100];
    for target in targets {
        match linear_search(&arr, target) {
            Some(idx) => println!("Found {} at index {}", target, idx),
            None => println!("{} not found", target),
        }
    }

    println!("\nAll occurrences of 25: {:?}", find_all(&arr, 25));

    println!("\n=== Rust Feature: Slices ===");
    println!();
    println!("&[T] is a slice - a view into contiguous memory:");
    println!("  fn search(arr: &[i32]) {{ ... }}");
    println!();
    println!("Slices can be created from:");
    println!("  • Arrays: &arr or &arr[..]");
    println!("  • Vectors: &vec or &vec[..]");
    println!("  • Other slices: &slice[1..5]");
    println!();
    println!("Key benefits:");
    println!("  • No ownership transfer");
    println!("  • Works with any contiguous data");
    println!("  • Zero-cost abstraction");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_found() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(linear_search(&arr, 3), Some(2));
        assert_eq!(linear_search(&arr, 1), Some(0));
        assert_eq!(linear_search(&arr, 5), Some(4));
    }

    #[test]
    fn test_not_found() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(linear_search(&arr, 6), None);
        assert_eq!(linear_search(&arr, 0), None);
    }

    #[test]
    fn test_empty() {
        let arr: [i32; 0] = [];
        assert_eq!(linear_search(&arr, 1), None);
    }

    #[test]
    fn test_methods_match() {
        let arr = [64, 34, 25, 12, 22, 11, 90];
        for target in -10..100 {
            assert_eq!(
                linear_search(&arr, target),
                linear_search_position(&arr, target)
            );
        }
    }
}
