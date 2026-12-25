use std::str::FromStr;

/// Skips the program name and parses the remaining arguments as unsigned integers.
/// Success guarantees a nonempty vector with argument order and duplicates preserved.
///
/// # Errors
///
/// Returns a usage message if no numbers follow the program name, or identifies
/// the first argument that cannot be parsed as a `u64`.
pub(crate) fn get_numbers(args: impl Iterator<Item = String>) -> Result<Vec<u64>, String> {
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

#[test]
fn test_get_numbers_accepts_one_number() {
    let args = ["gcd", "42"].map(String::from);
    assert_eq!(get_numbers(args.into_iter()), Ok(vec![42]));
}
