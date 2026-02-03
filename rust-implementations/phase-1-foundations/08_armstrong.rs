/// Armstrong Number
///
/// # Rust Features Demonstrated
/// - **Iterator Mapping**: Transform elements with map()
/// - **String/Char Conversion**: to_string(), chars(), to_digit()
/// - **Unwrap**: Extract value from Option (panics on None)
/// - **Type Annotations**: Explicit type specification with turbofish ::<>
///
/// # Algorithm  
/// An Armstrong number equals the sum of its digits each raised to the
/// power of the digit count. Example: 153 = 1³ + 5³ + 3³
///
/// # Complexity
/// - Time: O(d) where d = number of digits
/// - Space: O(d) for string conversion

fn is_armstrong(n: u32) -> bool {
    let s = n.to_string();
    let len = s.len() as u32;

    // Chain of iterator operations
    let sum: u32 = s
        .chars() // Iterate over characters
        .map(|c| c.to_digit(10).unwrap()) // Convert char to digit
        .map(|d| d.pow(len)) // Raise to power
        .sum(); // Sum all values

    n == sum
}

/// Alternative: Single map with combined operations
fn is_armstrong_v2(n: u32) -> bool {
    let s = n.to_string();
    let len = s.len() as u32;

    let sum: u32 = s.chars().map(|c| c.to_digit(10).unwrap().pow(len)).sum();

    n == sum
}

/// Alternative: Using integer operations only (no string conversion)
fn is_armstrong_numeric(n: u32) -> bool {
    // Count digits
    let mut temp = n;
    let mut digit_count = 0u32;
    while temp > 0 {
        digit_count += 1;
        temp /= 10;
    }
    if digit_count == 0 {
        digit_count = 1;
    }

    // Sum of digits^count
    temp = n;
    let mut sum = 0u32;
    while temp > 0 {
        let digit = temp % 10;
        sum += digit.pow(digit_count);
        temp /= 10;
    }

    n == sum
}

/// Find all Armstrong numbers in a range
fn find_armstrong_numbers(limit: u32) -> Vec<u32> {
    (0..=limit).filter(|&n| is_armstrong(n)).collect()
}

fn main() {
    println!("=== Armstrong Numbers ===\n");

    println!("Armstrong numbers from 0 to 10000:");
    let armstrong_nums = find_armstrong_numbers(10000);
    println!("  {:?}\n", armstrong_nums);

    // Verify each one
    for &n in &armstrong_nums {
        let s = n.to_string();
        let len = s.len();
        let terms: Vec<String> = s.chars().map(|c| format!("{}^{}", c, len)).collect();
        println!("  {} = {}", n, terms.join(" + "));
    }

    println!("\n=== Rust Feature: Iterator Mapping ===");
    println!();
    println!("The map() method transforms each element:");
    println!("  s.chars()                      // ['1', '5', '3']");
    println!("    .map(|c| c.to_digit(10))     // [Some(1), Some(5), Some(3)]");
    println!("    .map(|d| d.unwrap())         // [1, 5, 3]");
    println!("    .map(|d| d.pow(3))           // [1, 125, 27]");
    println!("    .sum()                       // 153");
    println!();
    println!("Key methods:");
    println!("  to_digit(radix) -> Option<u32>  // Char to digit");
    println!("  unwrap() -> T                   // Extract from Option");
    println!("  pow(exp) -> Self                // Exponentiation");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_armstrong_numbers() {
        assert!(is_armstrong(0));
        assert!(is_armstrong(1));
        assert!(is_armstrong(153));
        assert!(is_armstrong(370));
        assert!(is_armstrong(371));
        assert!(is_armstrong(407));
        assert!(is_armstrong(1634));
    }

    #[test]
    fn test_non_armstrong() {
        assert!(!is_armstrong(10));
        assert!(!is_armstrong(100));
        assert!(!is_armstrong(152));
    }

    #[test]
    fn test_methods_match() {
        for n in 0..10000 {
            let a = is_armstrong(n);
            let b = is_armstrong_v2(n);
            let c = is_armstrong_numeric(n);
            assert_eq!(a, b);
            assert_eq!(b, c);
        }
    }
}
