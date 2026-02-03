/// Prime Factorization
///
/// # Rust Features Demonstrated
/// - **While Loop Control**: Indefinite iteration when count is unknown
/// - **Vec::new() and push()**: Dynamic array growth
/// - **Compound Assignment**: `/=` and `+=` operators
/// - **Early Termination**: Optimization with d * d <= n
///
/// # Algorithm
/// Divide n by d starting at 2. If divisible, add d to factors and divide.
/// Otherwise increment d. Continue until d² > n.
///
/// # Complexity
/// - Time: O(√n)
/// - Space: O(log n) for storing factors

fn prime_factors(mut n: u64) -> Vec<u64> {
    // Create an empty vector - it will grow dynamically
    let mut factors = Vec::new();
    let mut d = 2;

    // Only check divisors up to √n
    // If no factor found by then, n itself is prime
    while d * d <= n {
        // While d divides n evenly
        while n % d == 0 {
            factors.push(d); // Add d to factors
            n /= d; // Divide n by d
        }
        d += 1; // Try next potential factor
    }

    // If n is still > 1, it's a prime factor
    if n > 1 {
        factors.push(n);
    }

    factors
}

/// Alternative: Returns the unique prime factors (no duplicates)
fn unique_prime_factors(n: u64) -> Vec<u64> {
    let all_factors = prime_factors(n);
    let mut unique = Vec::new();

    for f in all_factors {
        if unique.last() != Some(&f) {
            unique.push(f);
        }
    }

    unique
}

/// Returns prime factorization as (prime, exponent) pairs
fn prime_factorization(mut n: u64) -> Vec<(u64, u32)> {
    let mut result = Vec::new();
    let mut d = 2;

    while d * d <= n {
        let mut count = 0;
        while n % d == 0 {
            count += 1;
            n /= d;
        }
        if count > 0 {
            result.push((d, count));
        }
        d += 1;
    }

    if n > 1 {
        result.push((n, 1));
    }

    result
}

fn main() {
    println!("=== Prime Factorization ===\n");

    let test_cases = [12, 84, 100, 97, 360, 1000];

    for n in test_cases {
        let factors = prime_factors(n);
        let factorization = prime_factorization(n);

        println!("{} = {:?}", n, factors);

        // Pretty print
        print!("   = ");
        for (i, (prime, exp)) in factorization.iter().enumerate() {
            if i > 0 {
                print!(" × ");
            }
            if *exp == 1 {
                print!("{}", prime);
            } else {
                print!("{}^{}", prime, exp);
            }
        }
        println!();

        // Verify by multiplying back
        let product: u64 = factors.iter().product();
        assert_eq!(product, n);
    }

    println!("\n=== Rust Feature: Loop Control ===");
    println!();
    println!("The `while` loop is ideal when:");
    println!("  • Number of iterations is unknown");
    println!("  • Condition depends on changing values");
    println!();
    println!("Example patterns:");
    println!("  while d * d <= n {{ ... }}  // Until √n");
    println!("  while n % d == 0 {{ ... }}  // While divisible");
    println!();
    println!("Vec operations:");
    println!("  let mut v = Vec::new();  // Empty vector");
    println!("  v.push(x);               // Add element");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prime_factors() {
        assert_eq!(prime_factors(12), vec![2, 2, 3]);
        assert_eq!(prime_factors(84), vec![2, 2, 3, 7]);
        assert_eq!(prime_factors(100), vec![2, 2, 5, 5]);
    }

    #[test]
    fn test_prime_number() {
        assert_eq!(prime_factors(97), vec![97]);
        assert_eq!(prime_factors(2), vec![2]);
    }

    #[test]
    fn test_unique_factors() {
        assert_eq!(unique_prime_factors(12), vec![2, 3]);
        assert_eq!(unique_prime_factors(360), vec![2, 3, 5]);
    }

    #[test]
    fn test_factorization() {
        assert_eq!(prime_factorization(12), vec![(2, 2), (3, 1)]);
        assert_eq!(prime_factorization(360), vec![(2, 3), (3, 2), (5, 1)]);
    }
}
