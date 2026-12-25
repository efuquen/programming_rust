use vstd::prelude::*;

verus! {

spec fn multiple(d: int, k: int) -> int {
    d * k
}

spec fn divides(d: int, n: int) -> bool {
    exists |k: int| n == #[trigger] multiple(d, k)
}

proof fn euclid_step(d: int, x: int, y: int)
    requires y > 0, divides(d, y),
    ensures divides(d, x) <==> divides(d, x % y),
{
    vstd::arithmetic::div_mod::lemma_fundamental_div_mod(x, y);
    let q = x / y;
    let r = x % y;
    let factor = choose |k: int| y == #[trigger] multiple(d, k);
    if divides(d, x) {
        let coeff = choose |k: int| x == #[trigger] multiple(d, k);
        assert(d * (coeff - factor * q) == d * coeff - (d * factor) * q)
            by (nonlinear_arith);
        assert(multiple(d, coeff - factor * q) == r);
    }
    if divides(d, r) {
        let coeff = choose |k: int| r == #[trigger] multiple(d, k);
        assert(d * (coeff + factor * q) == d * coeff + (d * factor) * q)
            by (nonlinear_arith);
        assert(multiple(d, coeff + factor * q) == x);
    }
}

spec fn is_gcd(a: int, b: int, d: int) -> bool {
    &&& d >= 0
    &&& divides(d, a)
    &&& divides(d, b)
    &&& forall |k: int|
        (divides(k, a) && divides(k, b))
            ==> divides(k, d)
}

// Takes two numbers, n and m, and returns the greatest common divisor.
// If both numbers are zero, returns zero.
fn gcd(a: u64, b: u64) -> (result: u64)
    ensures
        is_gcd(a as int, b as int, result as int),
{
    let mut n = a;
    let mut m = b;
    // Continue until the remainder is zero.
    while m != 0
        invariant
            forall |k: int|
                (divides(k, a as int) && divides(k, b as int))
                <==>
                (divides(k, n as int) && divides(k, m as int)),
        decreases m,
    {
        let remainder = n % m;
        proof {
            assert forall |k: int| #[trigger] divides(k, m as int) implies
                (divides(k, n as int) <==> divides(k, remainder as int)) by {
                euclid_step(k, n as int, m as int);
            }
        }
        n = m;
        m = remainder;
    }
    // n now holds the greatest common divisor.
    proof {
        assert(multiple(n as int, 1) == n as int);
        assert(multiple(n as int, 0) == 0);
        assert(divides(n as int, n as int));
        assert(divides(n as int, 0));
    }
    n
}

#[test]
fn test_gcd() {
    assert_eq!(gcd(14, 15), 1);
    assert_eq!(gcd(2 * 3 * 54321, 5 * 7 * 54321), 54321);
    assert_eq!(gcd(0, 0), 0);
}

spec fn divides_all(d: int, numbers: Seq<u64>) -> bool {
    forall |i: int| 0 <= i < numbers.len()
        ==> divides(d, (#[trigger] numbers[i]) as int)
}

spec fn is_gcd_many(numbers: Seq<u64>, d: int) -> bool {
    &&& d >= 0
    &&& divides_all(d, numbers)
    &&& forall |k: int|
        divides_all(k, numbers) ==> divides(k, d)
}

proof fn divides_transitive(first: int, middle: int, last: int)
    requires divides(first, middle), divides(middle, last),
    ensures divides(first, last),
{
    let left = choose |factor: int| middle == #[trigger] multiple(first, factor);
    let right = choose |factor: int| last == #[trigger] multiple(middle, factor);
    assert(first * (left * right) == (first * left) * right) by (nonlinear_arith);
    assert(multiple(first, left * right) == last);
}

proof fn extend_gcd(values: Seq<u64>, index: int, previous: int, next: int)
    requires
        0 <= index < values.len(),
        is_gcd_many(values.take(index), previous),
        is_gcd(previous, values[index] as int, next),
    ensures is_gcd_many(values.take(index + 1), next),
{
    let prefix = values.take(index);
    let extended = values.take(index + 1);
    assert forall |pos: int| 0 <= pos < extended.len() implies
        divides(next, (#[trigger] extended[pos]) as int) by {
        if pos < index {
            assert(prefix[pos] == extended[pos]);
            divides_transitive(next, previous, prefix[pos] as int);
        }
    }
    assert forall |factor: int| #[trigger] divides_all(factor, extended) implies
        divides(factor, next) by {
        assert forall |pos: int| 0 <= pos < prefix.len() implies
            divides(factor, (#[trigger] prefix[pos]) as int) by {
            assert(prefix[pos] == extended[pos]);
        }
        assert(divides_all(factor, prefix));
        assert(divides(factor, previous));
        assert(extended[index] == values[index]);
    }
}

// Returns the greatest common divisor of a list of u64 numbers.
fn gcd_many(numbers: &[u64]) -> (result: u64)
    requires
        numbers.len() > 0,
    ensures
        is_gcd_many(numbers@, result as int),
{
    let mut d = numbers[0];
    let mut i = 1;
    proof {
        assert(multiple(d as int, 1) == d as int);
        assert(divides(d as int, d as int));
        assert(numbers@.take(1)[0] == d);
    }

    while i < numbers.len()
        invariant
            1 <= i <= numbers.len(),
            is_gcd_many(numbers@.take(i as int), d as int),
        decreases numbers.len() - i,
    {
        let next = gcd(d, numbers[i]);
        proof {
            extend_gcd(numbers@, i as int, d as int, next as int);
        }
        d = next;
        i += 1;
    }
    assert(numbers@.take(i as int) =~= numbers@);
    d
}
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
