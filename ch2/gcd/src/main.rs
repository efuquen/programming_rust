// Takes two numbers, n and m, and returns the greatest common divisor.
// If both numbers are zero, returns zero.
fn gcd(mut n: u64, mut m: u64) -> u64 {
    // Continue until the remainder is zero.
    while m != 0 {
        let remainder = n % m;
        n = m;
        m = remainder;
    }
    // n now holds the greatest common divisor.
    n
}

#[test]
fn test_gcd() {
    assert_eq!(gcd(14, 15), 1);
    assert_eq!(gcd(2 * 3 * 54321, 5 * 7 * 54321), 54321);
    assert_eq!(gcd(0, 0), 0);
}

// Returns the greatest common divisor of a list of u64 numbers.
fn gcd_many(numbers: &[u64]) -> u64 {
    let mut d = numbers[0];
    for m in &numbers[1..] {
        d = gcd(d, *m);
    }
    d
}

#[test]
fn test_gcd_many() {
    assert_eq!(gcd_many(&[12, 18, 24]), 6);
    assert_eq!(gcd_many(&[25, 85]), 5);
}

use std::env;
use std::str::FromStr;

// Returns a list of u64 numbers from passed in arguments, skipping the first
// argument.
//
// Returns an error if arguments cannt be parsed into a u64 or no numbers
// provided.
//
// Invariant: len(get_numbers(args)) == len(args) - 1
fn get_numbers(args: impl Iterator<Item = String>) -> Result<Vec<u64>, String> {
    let mut numbers = Vec::new();

    for arg in args.skip(1) {
        let number = u64::from_str(&arg).map_err(|err| format!("Invalid number '{arg}': {err}"))?;
        numbers.push(number);
    }
    if numbers.is_empty() {
        return Err("Usage: gcd NUMBER ...".to_string());
    }
    Ok(numbers)
}

#[test]
fn test_get_numbers_skips_program_name_and_preserves_order() {
    let args = ["gcd", "24", "12", "24", "18"].map(String::from);
    assert_eq!(get_numbers(args.into_iter()), Ok(vec![24, 12, 24, 18]));
}

#[test]
fn test_get_numbers_accepts_u64_boundaries() {
    let args = ["gcd", "0", "18446744073709551615"].map(String::from);
    assert_eq!(get_numbers(args.into_iter()), Ok(vec![0, u64::MAX]));
}

#[test]
fn test_get_numbers_requires_numbers() {
    for args in [vec![], vec![String::from("gcd")]] {
        assert_eq!(
            get_numbers(args.into_iter()),
            Err(String::from("Usage: gcd NUMBER ..."))
        );
    }
}

#[test]
fn test_get_numbers_rejects_invalid_numbers() {
    for invalid in ["abc", "-1", "1.5", "", "18446744073709551616"] {
        let args = ["gcd", "12", invalid, "18"].map(String::from);
        let message = get_numbers(args.into_iter()).unwrap_err();
        let prefix = format!("Invalid number '{invalid}': ");
        assert!(message.starts_with(&prefix), "{message}");
        assert!(message.len() > prefix.len(), "{message}");
    }
}

fn main() {
    let numbers = match get_numbers(env::args()) {
        Ok(numbers) => numbers,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    let d = gcd_many(&numbers);

    println!("The greatest common divsor of {numbers:?} is {d}");
}
