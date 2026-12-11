use std::process::Command;

fn ferrocore(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ferrocore"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn true_exits_zero() {
    assert_eq!(ferrocore(&["true"]).status.code(), Some(0));
}

#[test]
fn true_ignores_arguments() {
    assert_eq!(ferrocore(&["true", "foo", "bar"]).status.code(), Some(0));
}

#[test]
fn false_exits_one() {
    assert_eq!(ferrocore(&["false"]).status.code(), Some(1));
}

#[test]
fn help_only_when_sole_arguement() {
    assert!(!ferrocore(&["true", "--help"]).stdout.is_empty());
    assert!(ferrocore(&["true", "--help", "x"]).stdout.is_empty());
}
