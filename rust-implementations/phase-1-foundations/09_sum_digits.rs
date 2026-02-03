/// Sum of Digits
///
/// # Rust Features Demonstrated
/// - **Fold**: Functional accumulator pattern - the workhorse of iterators
/// - **Closures**: Anonymous functions |args| expression
/// - **unwrap_or**: Safe default value extraction from Option
///
/// # Algorithm
/// Convert number to string, iterate over characters, convert each to
/// digit value, and accumulate the sum using fold.
///
/// # Complexity
/// - Time: O(d) where d = number of digits
/// - Space: O(d) for string conversion

fn sum_digits(n: u32) -> u32 {
    n.to_string()
        .chars()
        // fold(initial, accumulator_fn)
        // Starts with 0, adds each digit
        .fold(0, |acc, c| acc + c.to_digit(10).unwrap_or(0))
}

/// Alternative: Using sum() with map()
fn sum_digits_map(n: u32) -> u32 {
    n.to_string().chars().filter_map(|c| c.to_digit(10)).sum()
}

/// Alternative: Using integer operations only
fn sum_digits_numeric(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

/// Recursive version
fn sum_digits_recursive(n: u32) -> u32 {
    if n < 10 {
        n
    } else {
        n % 10 + sum_digits_recursive(n / 10)
    }
}

/// Digital root: keep summing until single digit
fn digital_root(n: u32) -> u32 {
    let sum = sum_digits(n);
    if sum < 10 {
        sum
    } else {
        digital_root(sum)
    }
}

/// Mathematical digital root (O(1) formula)
fn digital_root_math(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        1 + (n - 1) % 9
    }
}

fn main() {
    println!("=== Sum of Digits ===\n");

    let test_cases = [0, 5, 12, 123, 9999, 12345, 999999];

    for &n in &test_cases {
        let sum = sum_digits(n);
        let root = digital_root(n);
        println!("{:>8} → sum = {:>2}, digital root = {}", n, sum, root);
    }

    println!("\n=== Rust Feature: Fold ===");
    println!();
    println!("fold() is the Swiss Army knife of iterators:");
    println!();
    println!("  Iterator          Initial    Closure");
    println!("      │                │         │");
    println!("  [1,2,3].fold(       0,    |acc, x| acc + x)");
    println!("                      │              │    │");
    println!("                   Start          Accum  Item");
    println!();
    println!("Step by step:");
    println!("  acc=0, x=1 → acc=0+1=1");
    println!("  acc=1, x=2 → acc=1+2=3");
    println!("  acc=3, x=3 → acc=3+3=6");
    println!("  Result: 6");
    println!();
    println!("Common fold patterns:");
    println!("  .fold(0, |a, x| a + x)     // sum");
    println!("  .fold(1, |a, x| a * x)     // product");
    println!("  .fold(\"\", |a, x| a + x)   // concat");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_digits() {
        assert_eq!(sum_digits(0), 0);
        assert_eq!(sum_digits(5), 5);
        assert_eq!(sum_digits(12), 3);
        assert_eq!(sum_digits(123), 6);
        assert_eq!(sum_digits(9999), 36);
    }

    #[test]
    fn test_methods_match() {
        for n in 0..10000 {
            let a = sum_digits(n);
            let b = sum_digits_map(n);
            let c = sum_digits_numeric(n);
            let d = sum_digits_recursive(n);
            assert_eq!(a, b);
            assert_eq!(b, c);
            assert_eq!(c, d);
        }
    }

    #[test]
    fn test_digital_root() {
        assert_eq!(digital_root(0), 0);
        assert_eq!(digital_root(5), 5);
        assert_eq!(digital_root(99), 9);
        assert_eq!(digital_root(12345), 6);
    }

    #[test]
    fn test_digital_root_formula() {
        for n in 0..10000 {
            assert_eq!(digital_root(n), digital_root_math(n));
        }
    }
}
