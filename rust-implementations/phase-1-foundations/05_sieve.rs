/// Sieve of Eratosthenes
///
/// # Rust Features Demonstrated
/// - **Vectors**: `vec![value; count]` creates a vector with count copies of value
/// - **Type Casting**: `as usize` for explicit type conversion to array indices
/// - **filter_map**: Combines filtering and mapping in one iterator method
/// - **enumerate**: Adds indices to iterator elements
///
/// # Algorithm
/// 1. Create a boolean array marking all numbers as potentially prime
/// 2. Starting from 2, mark all multiples of each prime as composite
/// 3. Collect all numbers still marked as prime
///
/// # Complexity
/// - Time: O(n log log n)
/// - Space: O(n)

fn sieve(limit: usize) -> Vec<usize> {
    // Create a vector with `limit + 1` elements, all initialized to `true`
    // This is heap-allocated (unlike arrays which are stack-allocated)
    let mut is_prime = vec![true; limit + 1];

    // 0 and 1 are not prime by definition
    is_prime[0] = false;
    if limit >= 1 {
        is_prime[1] = false;
    }

    // Only need to check up to √limit
    // `as usize` is required because array indices must be usize
    let sqrt_limit = (limit as f64).sqrt() as usize;

    for num in 2..=sqrt_limit {
        if is_prime[num] {
            // Mark all multiples of num as not prime
            // Start from num * num (smaller multiples already marked)
            let mut multiple = num * num;
            while multiple <= limit {
                is_prime[multiple] = false;
                multiple += num;
            }
        }
    }

    // Collect all prime numbers
    // enumerate() adds index to each element: (index, value)
    // filter_map() combines filter and map: returns Some(x) to keep, None to discard
    is_prime
        .iter()
        .enumerate()
        .filter_map(|(i, &is_p)| if is_p { Some(i) } else { None })
        .collect()
}

/// Alternative: Using filter and map separately
fn sieve_verbose(limit: usize) -> Vec<usize> {
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    if limit >= 1 {
        is_prime[1] = false;
    }

    for num in 2..=((limit as f64).sqrt() as usize) {
        if is_prime[num] {
            for multiple in (num * num..=limit).step_by(num) {
                is_prime[multiple] = false;
            }
        }
    }

    // Alternative collection method
    (0..=limit).filter(|&i| is_prime[i]).collect()
}

fn main() {
    println!("=== Sieve of Eratosthenes ===\n");

    let limit = 100;
    let primes = sieve(limit);

    println!("Primes up to {}:", limit);
    println!("  {:?}", primes);
    println!("\nCount: {} primes\n", primes.len());

    println!("=== Rust Feature: Vectors & Indexing ===");
    println!();
    println!("Vector initialization:");
    println!("  vec![true; n]  // Creates n copies of true");
    println!("  vec![0; 100]   // Creates 100 zeros");
    println!();
    println!("Type casting for indices:");
    println!("  let sqrt = (n as f64).sqrt() as usize;");
    println!("  arr[sqrt]  // Indices MUST be usize");
    println!();
    println!("The filter_map pattern:");
    println!("  .filter_map(|(i, &p)| if p {{ Some(i) }} else {{ None }})");
    println!("  // Combines filtering with transformation");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_primes_to_10() {
        assert_eq!(sieve(10), vec![2, 3, 5, 7]);
    }

    #[test]
    fn test_primes_to_30() {
        assert_eq!(sieve(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(sieve(0), vec![]);
        assert_eq!(sieve(1), vec![]);
        assert_eq!(sieve(2), vec![2]);
    }

    #[test]
    fn test_both_methods_equal() {
        for limit in [10, 50, 100, 500] {
            assert_eq!(sieve(limit), sieve_verbose(limit));
        }
    }
}
