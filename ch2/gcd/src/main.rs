//! Computes the GCD of one or more unsigned integers.
//! Verus checks the arithmetic in `gcd`. The CLI relies on successful parsing
//! to supply the nonempty slice required by `gcd_many`.

mod args;
mod gcd;

use args::get_numbers;
use gcd::gcd_many;
use std::env;

fn main() {
    let numbers = match get_numbers(env::args()) {
        Ok(numbers) => numbers,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    let d = gcd_many(&numbers);

    println!("The greatest common divisor of {numbers:?} is {d}");
}
