/// Binary to Decimal Conversion
///
/// # Rust Features Demonstrated
/// - **Result Handling**: Rust's error handling with Result<T, E>
/// - **from_str_radix**: Parse strings with different bases
/// - **unwrap vs expect vs ?**: Different error handling strategies
///
/// # Algorithm
/// Parse a binary string (base 2) into a decimal integer.
/// Each digit position represents a power of 2.
///
/// # Complexity
/// - Time: O(n) where n = string length
/// - Space: O(1)

fn bin_to_dec(s: &str) -> u32 {
    // from_str_radix returns Result<u32, ParseIntError>
    // unwrap() extracts the value but PANICS on error
    u32::from_str_radix(s, 2).unwrap()
}

/// Safe version returning Result
fn bin_to_dec_safe(s: &str) -> Result<u32, std::num::ParseIntError> {
    u32::from_str_radix(s, 2)
}

/// Safe version returning Option
fn bin_to_dec_option(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 2).ok()
}

/// Manual implementation (educational)
fn bin_to_dec_manual(s: &str) -> Option<u32> {
    let mut result = 0u32;

    for c in s.chars() {
        result *= 2; // Shift left
        match c {
            '0' => {}
            '1' => result += 1,
            _ => return None, // Invalid character
        }
    }

    Some(result)
}

/// Decimal to binary conversion
fn dec_to_bin(mut n: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }

    let mut bits = Vec::new();
    while n > 0 {
        bits.push(if n % 2 == 0 { '0' } else { '1' });
        n /= 2;
    }
    bits.iter().rev().collect()
}

/// Generic base conversion
fn convert_base(s: &str, from_base: u32, to_base: u32) -> Option<String> {
    // Parse from source base
    let num = u64::from_str_radix(s, from_base).ok()?;

    // Convert to target base
    if num == 0 {
        return Some("0".to_string());
    }

    let mut result = Vec::new();
    let mut n = num;
    while n > 0 {
        let digit = (n % to_base as u64) as u32;
        let c = if digit < 10 {
            (b'0' + digit as u8) as char
        } else {
            (b'a' + (digit - 10) as u8) as char
        };
        result.push(c);
        n /= to_base as u64;
    }

    Some(result.iter().rev().collect())
}

fn main() {
    println!("=== Binary to Decimal ===\n");

    let binary_examples = ["0", "1", "10", "1010", "11111111", "10000000"];

    for bin in binary_examples {
        let dec = bin_to_dec(bin);
        println!("  Binary {:>8} = Decimal {:>3}", bin, dec);
    }

    println!("\nRound-trip conversion:");
    for n in [0, 1, 42, 100, 255, 1024] {
        let bin = dec_to_bin(n);
        let back = bin_to_dec(&bin);
        println!("  {} → {} → {}", n, bin, back);
        assert_eq!(n, back);
    }

    println!("\n=== Rust Feature: Result Handling ===");
    println!();
    println!("from_str_radix returns Result<T, E>:");
    println!("  Ok(value)  - success");
    println!("  Err(error) - failure");
    println!();
    println!("Ways to handle Result:");
    println!("  .unwrap()           // Panic on error");
    println!("  .expect(\"msg\")      // Panic with message");
    println!("  .ok()               // Convert to Option");
    println!("  ?                   // Propagate error up");
    println!("  match {{ Ok/Err }}    // Handle both cases");
    println!();

    // Demonstrate error handling
    let good = bin_to_dec_safe("1010");
    let bad = bin_to_dec_safe("1021"); // Invalid binary

    println!("Parsing \"1010\": {:?}", good);
    println!("Parsing \"1021\": {:?}", bad);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bin_to_dec() {
        assert_eq!(bin_to_dec("0"), 0);
        assert_eq!(bin_to_dec("1"), 1);
        assert_eq!(bin_to_dec("10"), 2);
        assert_eq!(bin_to_dec("1010"), 10);
        assert_eq!(bin_to_dec("11111111"), 255);
    }

    #[test]
    fn test_dec_to_bin() {
        assert_eq!(dec_to_bin(0), "0");
        assert_eq!(dec_to_bin(1), "1");
        assert_eq!(dec_to_bin(10), "1010");
        assert_eq!(dec_to_bin(255), "11111111");
    }

    #[test]
    fn test_roundtrip() {
        for n in 0..1000 {
            let bin = dec_to_bin(n);
            let back = bin_to_dec(&bin);
            assert_eq!(n, back);
        }
    }

    #[test]
    fn test_safe_error() {
        assert!(bin_to_dec_safe("1010").is_ok());
        assert!(bin_to_dec_safe("1021").is_err());
        assert!(bin_to_dec_safe("abc").is_err());
    }

    #[test]
    fn test_manual_matches() {
        for n in 0..1000 {
            let bin = dec_to_bin(n);
            assert_eq!(Some(n), bin_to_dec_manual(&bin));
        }
    }
}
