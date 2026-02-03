/// Fibonacci Sequence (Iterative)
///
/// # Rust Features Demonstrated
/// - **Tuple Destructuring**: Simultaneous variable updates (a, b) = (b, a + b)
/// - **Range Iteration**: `0..n` creates an iterator
/// - **Underscore Pattern**: `_` ignores the loop variable when unused
///
/// # Algorithm
/// Start with F(0)=0 and F(1)=1. Each subsequent number is the sum
/// of the previous two: F(n) = F(n-1) + F(n-2)
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(1)

fn fibonacci(n: u32) -> u64 {
    // Tuple destructuring: initialize both variables at once
    let (mut a, mut b) = (0u64, 1u64);

    // `_` means we don't care about the loop counter value
    for _ in 0..n {
        // Simultaneous assignment - no temporary variable needed!
        // The right side is fully evaluated before assignment
        (a, b) = (b, a + b);
    }

    a // Return the nth Fibonacci number
}

/// Alternative: Using a more explicit approach (for comparison)
fn fibonacci_explicit(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }

    let mut prev = 0u64;
    let mut curr = 1u64;

    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    curr
}

/// Recursive version (less efficient, but demonstrates recursion)
fn fibonacci_recursive(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci_recursive(n - 1) + fibonacci_recursive(n - 2),
    }
}

fn main() {
    println!("=== Fibonacci Sequence ===\n");

    println!("First 15 Fibonacci numbers:");
    print!("  ");
    for i in 0..15 {
        print!("{} ", fibonacci(i));
    }
    println!("\n");

    // Verify our implementation
    let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377];
    for (i, &exp) in expected.iter().enumerate() {
        let result = fibonacci(i as u32);
        assert_eq!(result, exp, "F({}) should be {}", i, exp);
    }
    println!("✓ All values verified!\n");

    println!("=== Rust Feature: Tuple Destructuring ===");
    println!("Rust allows simultaneous variable updates:");
    println!("  (a, b) = (b, a + b);");
    println!("\nThis is equivalent to:");
    println!("  let temp = b;");
    println!("  b = a + b;");
    println!("  a = temp;");
    println!("\nBut much more concise and idiomatic!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_base_cases() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn test_fibonacci_sequence() {
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(20), 6765);
    }

    #[test]
    fn test_fibonacci_methods_match() {
        for n in 0..20 {
            assert_eq!(fibonacci(n), fibonacci_explicit(n));
        }
    }
}
