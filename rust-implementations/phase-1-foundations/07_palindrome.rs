/// Palindrome Check
///
/// # Rust Features Demonstrated
/// - **Copy Semantics**: Primitives like i32 implement Copy, creating full copies on assignment
/// - **Early Return**: `return` keyword for early exit
/// - **Integer Operations**: Modulo and division for digit extraction
///
/// # Algorithm
/// Reverse the integer mathematically and compare to original.
/// Negative numbers are not palindromes.
///
/// # Complexity
/// - Time: O(log n) - number of digits
/// - Space: O(1)

fn is_palindrome(x: i32) -> bool {
    // Negative numbers are not palindromes
    if x < 0 {
        return false;
    }

    // Copy semantics: `original` gets a full copy of `x`
    // This is automatic for primitive types that implement Copy
    let (mut reversed, mut original) = (0i64, x as i64);

    while original > 0 {
        // Extract last digit and add to reversed
        reversed = reversed * 10 + original % 10;
        original /= 10; // Remove last digit
    }

    x as i64 == reversed
}

/// Alternative: Using string conversion (simpler but less efficient)
fn is_palindrome_string(x: i32) -> bool {
    if x < 0 {
        return false;
    }
    let s = x.to_string();
    s == s.chars().rev().collect::<String>()
}

/// Alternative: Compare half of the number (optimized)
fn is_palindrome_half(x: i32) -> bool {
    // Negative or ends with 0 (except 0 itself)
    if x < 0 || (x % 10 == 0 && x != 0) {
        return false;
    }

    let mut num = x;
    let mut reversed = 0;

    // Only reverse half the digits
    while num > reversed {
        reversed = reversed * 10 + num % 10;
        num /= 10;
    }

    // Even length: num == reversed
    // Odd length: num == reversed / 10
    num == reversed || num == reversed / 10
}

fn main() {
    println!("=== Palindrome Check ===\n");

    let test_cases = [121, 12321, -121, 10, 12345, 1234321, 0, 1, 11];

    for &x in &test_cases {
        let result = is_palindrome(x);
        println!(
            "{:>8} → {}",
            x,
            if result {
                "✓ Palindrome"
            } else {
                "✗ Not palindrome"
            }
        );
    }

    println!("\n=== Rust Feature: Copy Semantics ===");
    println!();
    println!("Primitive types implement the Copy trait:");
    println!("  let x = 42;");
    println!("  let y = x;  // y is a COPY, not a reference");
    println!("  // x is still valid and usable");
    println!();
    println!("Non-Copy types (like String) MOVE ownership:");
    println!("  let s = String::from(\"hello\");");
    println!("  let t = s;  // s is MOVED to t");
    println!("  // s is no longer valid!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palindromes() {
        assert!(is_palindrome(121));
        assert!(is_palindrome(12321));
        assert!(is_palindrome(1234321));
        assert!(is_palindrome(0));
        assert!(is_palindrome(1));
        assert!(is_palindrome(11));
    }

    #[test]
    fn test_non_palindromes() {
        assert!(!is_palindrome(-121));
        assert!(!is_palindrome(10));
        assert!(!is_palindrome(12345));
    }

    #[test]
    fn test_methods_match() {
        for x in -100..1000 {
            assert_eq!(is_palindrome(x), is_palindrome_string(x));
            assert_eq!(is_palindrome(x), is_palindrome_half(x));
        }
    }
}
