/// Insertion Sort
///
/// # Rust Features Demonstrated
/// - **While Loop with State**: Imperative control when needed
/// - **Decrementing Loops**: j -= 1 pattern
/// - **Boolean AND**: && for short-circuit evaluation
///
/// # Algorithm
/// Build sorted array one item at a time by taking each element
/// and inserting it in its correct position among previously sorted elements.
///
/// # Complexity
/// - Time: O(n²) worst, O(n) best (already sorted)
/// - Space: O(1)

fn insertion_sort(arr: &mut [i32]) {
    for i in 1..arr.len() {
        let mut j = i;

        // While there's an element to the left AND it's greater
        // Short-circuit: j > 0 is checked first
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1; // Move left
        }
    }
}

/// Alternative: Using key (like standard insertion sort)
fn insertion_sort_key(arr: &mut [i32]) {
    for i in 1..arr.len() {
        let key = arr[i];
        let mut j = i;

        // Shift elements right until we find key's position
        while j > 0 && arr[j - 1] > key {
            arr[j] = arr[j - 1];
            j -= 1;
        }
        arr[j] = key;
    }
}

/// Binary insertion sort (uses binary search for insertion point)
fn binary_insertion_sort(arr: &mut [i32]) {
    for i in 1..arr.len() {
        let key = arr[i];

        // Binary search for insertion point in arr[0..i]
        let pos = arr[..i].partition_point(|&x| x < key);

        // Shift elements and insert
        arr[pos..=i].rotate_right(1);
    }
}

/// Generic insertion sort
fn insertion_sort_generic<T: Ord>(arr: &mut [T]) {
    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1;
        }
    }
}

fn main() {
    println!("=== Insertion Sort ===\n");

    let mut arr = [12, 11, 13, 5, 6];
    println!("Before: {:?}", arr);

    insertion_sort(&mut arr);
    println!("After:  {:?}", arr);

    println!("\n--- Step by Step ---");
    let mut demo = [12, 11, 13, 5, 6];
    println!("Initial: {:?}", demo);

    for i in 1..demo.len() {
        let mut j = i;
        while j > 0 && demo[j - 1] > demo[j] {
            demo.swap(j - 1, j);
            j -= 1;
        }
        println!("Insert {}: {:?}", i, demo);
    }

    println!("\n=== Rust Feature: While with State ===");
    println!();
    println!("While loops are ideal when:");
    println!("  • Condition depends on previous iteration");
    println!("  • Number of iterations unknown");
    println!("  • Need to modify loop variable");
    println!();
    println!("Pattern for moving backwards:");
    println!("  let mut j = i;");
    println!("  while j > 0 && condition(j) {{");
    println!("      // do work");
    println!("      j -= 1;");
    println!("  }}");
    println!();
    println!("Short-circuit evaluation:");
    println!("  j > 0 && arr[j-1] > arr[j]");
    println!("  // arr[j-1] only accessed if j > 0");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insertion_sort() {
        let mut arr = [12, 11, 13, 5, 6];
        insertion_sort(&mut arr);
        assert_eq!(arr, [5, 6, 11, 12, 13]);
    }

    #[test]
    fn test_already_sorted() {
        let mut arr = [1, 2, 3, 4, 5];
        insertion_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_reverse() {
        let mut arr = [5, 4, 3, 2, 1];
        insertion_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_single_and_empty() {
        let mut single = [1];
        insertion_sort(&mut single);
        assert_eq!(single, [1]);

        let mut empty: [i32; 0] = [];
        insertion_sort(&mut empty);
    }

    #[test]
    fn test_key_version_matches() {
        let original = [64, 25, 12, 22, 11, 90, 45, 33];
        let mut a = original.clone();
        let mut b = original.clone();
        insertion_sort(&mut a);
        insertion_sort_key(&mut b);
        assert_eq!(a, b);
    }
}
