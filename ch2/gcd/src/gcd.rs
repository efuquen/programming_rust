pub(crate) mod proofs;

#[cfg(verus_only)]
use proofs::*;
use vstd::prelude::*;

verus! {

/// Returns the greatest common divisor of `a` and `b`, with gcd(0, 0) = 0.
/// Each Euclidean step preserves all common divisors and decreases the second operand.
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

/// Returns the GCD of a nonempty slice. A singleton returns its only element.
/// The result is zero exactly when every element is zero.
///
/// # Panics
///
/// Panics if `numbers` is empty. Verus requires verified callers to rule this out.
pub(crate) fn gcd_many(numbers: &[u64]) -> (result: u64)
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
fn test_gcd() {
    assert_eq!(gcd(14, 15), 1);
    assert_eq!(gcd(2 * 3 * 54321, 5 * 7 * 54321), 54321);
    assert_eq!(gcd(0, 0), 0);
    assert_eq!(gcd(0, 42), 42);
    assert_eq!(gcd(42, 0), 42);
    assert_eq!(gcd(42, 42), 42);
    assert_eq!(gcd(u64::MAX, u64::MAX), u64::MAX);
}

#[test]
fn test_gcd_many() {
    assert_eq!(gcd_many(&[12, 18, 24]), 6);
    assert_eq!(gcd_many(&[25, 85]), 5);
    assert_eq!(gcd_many(&[42]), 42);
    assert_eq!(gcd_many(&[0]), 0);
    assert_eq!(gcd_many(&[0, 0, 0]), 0);
    assert_eq!(gcd_many(&[0, 12, 18, 0]), 6);
    assert_eq!(gcd_many(&[12, 18, 25]), 1);
}
