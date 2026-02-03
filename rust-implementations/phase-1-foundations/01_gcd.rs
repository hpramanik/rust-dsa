/// Euclidean Algorithm for finding the Greatest Common Divisor (GCD)
/// 
/// # Rust Features Demonstrated
/// - **Explicit Mutability**: Variables are immutable by default. We use `mut` to allow changes.
/// - **While Loop**: Indefinite iteration based on a condition.
/// - **Implicit Return**: The last expression without a semicolon is returned.
/// 
/// # Algorithm
/// Repeatedly replace the larger number with the remainder of the division
/// until the remainder is 0. The last non-zero value is the GCD.
/// 
/// # Complexity
/// - Time: O(log(min(a, b)))
/// - Space: O(1)

fn gcd(mut a: u64, mut b: u64) -> u64 {
    // The `mut` keyword is required because we modify a and b inside the loop
    while b != 0 {
        let temp = b;      // Store b before modifying it
        b = a % b;         // New b is the remainder
        a = temp;          // New a is the old b
    }
    a // Implicit return - no semicolon
}

/// Alternative: Using Rust's std library method (for comparison)
fn gcd_builtin(a: u64, b: u64) -> u64 {
    // Rust doesn't have a built-in GCD, but we can use recursion
    if b == 0 { a } else { gcd_builtin(b, a % b) }
}

fn main() {
    // Test cases
    let test_cases = [
        (48, 18),
        (56, 42),
        (101, 103),
        (0, 5),
        (1071, 462),
    ];

    println!("=== Euclidean Algorithm (GCD) ===\n");

    for (a, b) in test_cases {
        let result = gcd(a, b);
        println!("gcd({}, {}) = {}", a, b, result);
        
        // Verify: GCD should divide both numbers
        if a > 0 && b > 0 {
            assert!(a % result == 0 && b % result == 0);
        }
    }

    println!("\n=== Rust Feature: Explicit Mutability ===");
    println!("Variables in Rust are IMMUTABLE by default.");
    println!("To modify a variable, we declare it with `mut`:");
    println!("  let mut a = 48;  // Mutable");
    println!("  let b = 18;      // Immutable - cannot change");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcd_basic() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(56, 42), 14);
    }

    #[test]
    fn test_gcd_coprime() {
        assert_eq!(gcd(101, 103), 1);
    }

    #[test]
    fn test_gcd_with_zero() {
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(5, 0), 5);
    }

    #[test]
    fn test_gcd_same_number() {
        assert_eq!(gcd(7, 7), 7);
    }
}
