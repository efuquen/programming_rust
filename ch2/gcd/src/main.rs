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

fn main() {
    println!("Hello, world!");
}
