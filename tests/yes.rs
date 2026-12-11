use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

fn spawn_yes(args: &[&str]) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_ferrocore"))
        .arg("yes")
        .args(args)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn prints_y_repeatedly() {
    let mut child = spawn_yes(&[]);
    let reader = BufReader::new(child.stdout.take().unwrap());
    let lines: Vec<String> = reader.lines().take(3).map(|l| l.unwrap()).collect();
    assert_eq!(lines, ["y", "y", "y"]);
    // dropping the reader closes the pipe; the child should then exit
    assert!(child.wait().unwrap().success());
}

#[test]
fn joins_arguments() {
    let mut child = spawn_yes(&["hello", "world"]);
    let reader = BufReader::new(child.stdout.take().unwrap());
    let lines: Vec<String> = reader.lines().take(2).map(|l| l.unwrap()).collect();
    assert_eq!(lines, ["hello world", "hello world"]);
    child.wait().unwrap();
}
