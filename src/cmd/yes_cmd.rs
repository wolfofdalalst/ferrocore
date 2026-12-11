use common::{FerroExitCode, SoleFlag, sole_flag};
use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;

const BUF_TARGET: usize = 64 * 1024;

pub fn run(args: &[OsString]) -> FerroExitCode {
    match sole_flag(args) {
        Some(SoleFlag::Help) => {
            println!(
                "Usage: yes [STRING]...\nRepeatedly output a line with all specified STRING(s), or 'y'."
            );
            return FerroExitCode::Success;
        }
        Some(SoleFlag::Version) => {
            println!("ferrocore yes {}", env!("CARGO_PKG_VERSION"));
            return FerroExitCode::Success;
        }
        None => {}
    }
    let buf = fill_buffer(&build_line(args));
    let stdout = io::stdout();
    let mut out = stdout.lock();

    loop {
        match out.write_all(&buf) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return FerroExitCode::Success,
            Err(e) => {
                eprintln!("yes: standard output: {e}");
                return FerroExitCode::Failure;
            }
        }
    }
}

/// "y\n", or all args joined by single spaces plus "\n"
fn build_line(args: &[OsString]) -> Vec<u8> {
    let mut line = Vec::new();
    if args.is_empty() {
        line.push(b'y');
    } else {
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                line.push(b' ');
            }
            line.extend_from_slice(a.as_bytes());
        }
    }
    line.push(b'\n');
    line
}

fn fill_buffer(line: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(BUF_TARGET + line.len());
    while buf.len() < BUF_TARGET {
        buf.extend_from_slice(line);
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_line_is_y() {
        assert_eq!(build_line(&[]), b"y\n");
    }

    #[test]
    fn args_joined_with_spaces() {
        let args = [OsString::from("a"), OsString::from("b c")];
        assert_eq!(build_line(&args), b"a b c\n");
    }

    #[test]
    fn buffer_holds_whole_lines() {
        let line = build_line(&[]);
        let buf = fill_buffer(&line);
        assert!(buf.len() >= BUF_TARGET);
        assert_eq!(buf.len() % line.len(), 0);
    }
}
