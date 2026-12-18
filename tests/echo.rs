use std::process::Command;

fn echo(args: &[&str]) -> (Vec<u8>, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_ferrocore"))
        .arg("echo")
        .args(args)
        .output()
        .unwrap();
    (out.stdout, out.status.code())
}

#[test]
fn no_args_prints_newline() {
    assert_eq!(echo(&[]), (b"\n".to_vec(), Some(0)));
}

#[test]
fn joins_with_single_spaces() {
    assert_eq!(echo(&["a", "b", "c"]).0, b"a b c\n");
}

#[test]
fn n_suppresses_newline() {
    assert_eq!(echo(&["-n", "hi"]).0, b"hi");
}

#[test]
fn escapes_ignored_by_default() {
    assert_eq!(echo(&["a\\tb"]).0, b"a\\tb\n");
}

#[test]
fn flag_after_text_is_text() {
    assert_eq!(echo(&["hi", "-n"]).0, b"hi -n\n");
}

#[test]
fn invalid_group_is_printed() {
    assert_eq!(echo(&["-nx", "hi"]).0, b"-nx hi\n");
}

#[test]
fn version_prints_one_line_only() {
    let out = echo(&["--version"]).0;
    assert_eq!(out.iter().filter(|&&b| b == b'\n').count(), 1);
}

#[test]
fn help_only_when_sole_argument() {
    assert_eq!(echo(&["--help", "x"]).0, b"--help x\n");
}
