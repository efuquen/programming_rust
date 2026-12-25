use vstd::prelude::*;

verus! {

/// Names the product so Verus can match it when looking for a divisibility witness.
pub(crate) open spec fn multiple(d: int, k: int) -> int {
    d * k
}

/// An integer divides a number if multiplying it by some integer gives that number.
/// Every integer divides zero, and zero divides only zero.
pub(crate) open spec fn divides(d: int, n: int) -> bool {
    exists |k: int| n == #[trigger] multiple(d, k)
}

/// When d divides y, replacing x by its remainder preserves divisibility by d.
/// Write x = y*q + r and y = d*factor. If x = d*coeff, then r = d*(coeff - factor*q).
/// Conversely, if r = d*coeff, then x = d*(coeff + factor*q).
pub(super) proof fn euclid_step(d: int, x: int, y: int)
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

/// The GCD is a nonnegative common divisor divisible by every common divisor.
/// For two zeros, zero itself is a common divisor, forcing the result to be zero.
pub(crate) open spec fn is_gcd(a: int, b: int, d: int) -> bool {
    &&& d >= 0
    &&& divides(d, a)
    &&& divides(d, b)
    &&& forall |k: int|
        (divides(k, a) && divides(k, b))
            ==> divides(k, d)
}

/// Checks divisibility at every position, including repeated values.
pub(crate) open spec fn divides_all(d: int, numbers: Seq<u64>) -> bool {
    forall |i: int| 0 <= i < numbers.len()
        ==> divides(d, (#[trigger] numbers[i]) as int)
}

/// Characterizes the GCD of a sequence by the same divisibility rule as a pair.
pub(crate) open spec fn is_gcd_many(numbers: Seq<u64>, d: int) -> bool {
    &&& d >= 0
    &&& divides_all(d, numbers)
    &&& forall |k: int|
        divides_all(k, numbers) ==> divides(k, d)
}

/// Multiplying the two integer witnesses gives a witness for the outer pair.
pub(super) proof fn divides_transitive(first: int, middle: int, last: int)
    requires divides(first, middle), divides(middle, last),
    ensures divides(first, last),
{
    let left = choose |factor: int| middle == #[trigger] multiple(first, factor);
    let right = choose |factor: int| last == #[trigger] multiple(middle, factor);
    assert(first * (left * right) == (first * left) * right) by (nonlinear_arith);
    assert(multiple(first, left * right) == last);
}

/// Extends the GCD of a prefix by one element.
/// The new GCD divides the previous GCD and hence every earlier element.
/// Conversely, any common divisor of the extended prefix divides both the
/// previous GCD and the new element, so it divides their GCD.
pub(super) proof fn extend_gcd(values: Seq<u64>, index: int, previous: int, next: int)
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
}
