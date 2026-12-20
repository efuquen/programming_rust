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

fn main() {
    let mut numbers = Vec::new();
    for arg in env::args().skip(1) {
        numbers.push(u64::from_str(&arg).expect("error parsing argument"));
    }

    if numbers.len() == 0 {
        eprintln!("Usage: gcd NUMBER ...");
        std::process::exit(1);
    }

    let d = gcd_many(&numbers);

    println!("The greatest common divsor of {numbers:?} is {d}");
}
