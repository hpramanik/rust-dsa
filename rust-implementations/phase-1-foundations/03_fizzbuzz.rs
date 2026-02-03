/// FizzBuzz
///
/// # Rust Features Demonstrated
/// - **Pattern Matching**: `match` is an expression that returns a value
/// - **Tuple Matching**: Match on multiple values at once
/// - **Wildcard Pattern**: `_` matches anything
/// - **Exhaustive Matching**: All cases must be handled
///
/// # Algorithm
/// For each number from 1 to n:
/// - Print "FizzBuzz" if divisible by both 3 and 5
/// - Print "Fizz" if divisible by 3 only
/// - Print "Buzz" if divisible by 5 only
/// - Print the number otherwise
///
/// # Complexity
/// - Time: O(n)
/// - Space: O(1)

fn fizzbuzz(n: u32) {
    for i in 1..=n {
        // Match on a tuple of (i % 3, i % 5)
        // This creates a clean truth table
        match (i % 3, i % 5) {
            (0, 0) => println!("FizzBuzz"), // Divisible by both
            (0, _) => println!("Fizz"),     // Divisible by 3 only
            (_, 0) => println!("Buzz"),     // Divisible by 5 only
            _ => println!("{}", i),         // Neither
        }
    }
}

/// Alternative: Returns a String instead of printing
fn fizzbuzz_string(i: u32) -> String {
    match (i % 3, i % 5) {
        (0, 0) => String::from("FizzBuzz"),
        (0, _) => String::from("Fizz"),
        (_, 0) => String::from("Buzz"),
        _ => i.to_string(),
    }
}

/// Alternative: Using if-else (less elegant, but works)
fn fizzbuzz_if_else(i: u32) -> String {
    if i % 15 == 0 {
        String::from("FizzBuzz")
    } else if i % 3 == 0 {
        String::from("Fizz")
    } else if i % 5 == 0 {
        String::from("Buzz")
    } else {
        i.to_string()
    }
}

/// Collect all results into a vector
fn fizzbuzz_collect(n: u32) -> Vec<String> {
    (1..=n).map(fizzbuzz_string).collect()
}

fn main() {
    println!("=== FizzBuzz ===\n");

    println!("FizzBuzz from 1 to 20:");
    fizzbuzz(20);

    println!("\n=== Rust Feature: Pattern Matching ===");
    println!("Rust's `match` is more powerful than switch statements:");
    println!();
    println!("  match (i % 3, i % 5) {{");
    println!("      (0, 0) => \"FizzBuzz\",  // Both conditions");
    println!("      (0, _) => \"Fizz\",       // Only first");
    println!("      (_, 0) => \"Buzz\",       // Only second");
    println!("      _      => i,             // Default");
    println!("  }}");
    println!();
    println!("Key features:");
    println!("  • `match` is an EXPRESSION - it returns a value");
    println!("  • Matching must be EXHAUSTIVE - all cases covered");
    println!("  • `_` is a wildcard that matches anything");
    println!("  • Tuple matching allows multiple conditions");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz() {
        assert_eq!(fizzbuzz_string(3), "Fizz");
        assert_eq!(fizzbuzz_string(6), "Fizz");
        assert_eq!(fizzbuzz_string(9), "Fizz");
    }

    #[test]
    fn test_buzz() {
        assert_eq!(fizzbuzz_string(5), "Buzz");
        assert_eq!(fizzbuzz_string(10), "Buzz");
        assert_eq!(fizzbuzz_string(20), "Buzz");
    }

    #[test]
    fn test_fizzbuzz() {
        assert_eq!(fizzbuzz_string(15), "FizzBuzz");
        assert_eq!(fizzbuzz_string(30), "FizzBuzz");
    }

    #[test]
    fn test_number() {
        assert_eq!(fizzbuzz_string(1), "1");
        assert_eq!(fizzbuzz_string(7), "7");
        assert_eq!(fizzbuzz_string(11), "11");
    }

    #[test]
    fn test_methods_match() {
        for i in 1..=100 {
            assert_eq!(fizzbuzz_string(i), fizzbuzz_if_else(i));
        }
    }
}
