/// Factorial
///
/// # Rust Features Demonstrated
/// - **Iterator Consumers**: `product()` consumes an iterator and multiplies all elements
/// - **Range Syntax**: `1..=n` creates an inclusive range from 1 to n
/// - **Zero-Cost Abstractions**: Iterator methods are optimized to be as fast as loops
///
/// # Algorithm
/// Calculate n! = 1 × 2 × 3 × ... × n
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(1)

fn factorial(n: u64) -> u64 {
    // `1..=n` creates a range from 1 to n (inclusive)
    // `product()` multiplies all elements together
    // This is idiomatic Rust and often optimized by the compiler
    (1..=n).product()
}

/// Alternative: Using fold (more explicit about the accumulation)
fn factorial_fold(n: u64) -> u64 {
    (1..=n).fold(1, |acc, x| acc * x)
}

/// Alternative: Recursive (demonstrates recursion but less efficient)
fn factorial_recursive(n: u64) -> u64 {
    match n {
        0 | 1 => 1,
        _ => n * factorial_recursive(n - 1),
    }
}

/// Alternative: Imperative style with a loop
fn factorial_loop(n: u64) -> u64 {
    let mut result = 1u64;
    for i in 1..=n {
        result *= i;
    }
    result
}

/// Calculate factorial with overflow checking
fn factorial_checked(n: u64) -> Option<u64> {
    (1..=n).try_fold(1u64, |acc, x| acc.checked_mul(x))
}

fn main() {
    println!("=== Factorial ===\n");

    println!("Factorials from 0! to 20!:");
    for n in 0..=20 {
        match factorial_checked(n) {
            Some(result) => println!("  {}! = {}", n, result),
            None => println!("  {}! = OVERFLOW", n),
        }
    }

    println!("\n=== Rust Feature: Iterator Consumers ===");
    println!("Instead of writing a C-style loop:");
    println!();
    println!("  // C style");
    println!("  let mut result = 1;");
    println!("  for i in 1..=n {{");
    println!("      result *= i;");
    println!("  }}");
    println!();
    println!("Rust allows:");
    println!();
    println!("  // Idiomatic Rust");
    println!("  (1..=n).product()");
    println!();
    println!("Benefits:");
    println!("  • More concise and readable");
    println!("  • Often optimized to SIMD instructions");
    println!("  • Expresses WHAT, not HOW");

    // Show that all methods produce the same result
    println!("\n=== Verification ===");
    for n in 0..10 {
        let a = factorial(n);
        let b = factorial_fold(n);
        let c = factorial_recursive(n);
        let d = factorial_loop(n);
        assert_eq!(a, b);
        assert_eq!(b, c);
        assert_eq!(c, d);
        println!("  {}! = {} ✓", n, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factorial_base_cases() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
    }

    #[test]
    fn test_factorial_values() {
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(10), 3628800);
    }

    #[test]
    fn test_all_methods_equal() {
        for n in 0..15 {
            let expected = factorial(n);
            assert_eq!(factorial_fold(n), expected);
            assert_eq!(factorial_recursive(n), expected);
            assert_eq!(factorial_loop(n), expected);
        }
    }

    #[test]
    fn test_factorial_checked_overflow() {
        assert!(factorial_checked(20).is_some());
        assert!(factorial_checked(21).is_none()); // Overflows u64
    }
}
