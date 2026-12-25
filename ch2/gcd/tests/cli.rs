use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gcd"))
        .args(args)
        .output()
        .expect("failed to run gcd")
}

#[test]
fn prints_gcd_to_stdout() {
    for (args, expected) in [
        (
            &["12", "18", "24"][..],
            "The greatest common divisor of [12, 18, 24] is 6",
        ),
        (&["42"], "The greatest common divisor of [42] is 42"),
        (&["0", "0"], "The greatest common divisor of [0, 0] is 0"),
    ] {
        let output = run(args);
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, format!("{expected}\n").as_bytes());
    }
}

#[test]
fn reports_usage_when_numbers_are_missing() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"Usage: gcd NUMBER ...\n");
}

#[test]
fn reports_invalid_argument_without_printing_a_partial_result() {
    for (args, invalid) in [(&["12", "abc"][..], "abc"), (&["-1"], "-1")] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(message.starts_with(&format!("Invalid number '{invalid}': ")));
    }
}
