use common::{FerroExitCode, SoleFlag, sole_flag};
use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;

#[derive(Debug, Default, PartialEq, Clone)]
struct Options {
    suppress_newline: bool,
    interpret_escapes: bool,
}

pub fn run(args: &[OsString]) -> FerroExitCode {
    match sole_flag(args) {
        Some(SoleFlag::Help) => {
            println!("Usage: echo [-n] [-e] [-E] [--help] [--version] [STRING]");
            return FerroExitCode::Success;
        }
        Some(SoleFlag::Version) => {
            println!("ferrocore echo {}", env!("CARGO_PKG_VERSION"));
            return FerroExitCode::Success;
        }
        None => {}
    }
    let (opts, text) = parse_options(args);
    let mut out: Vec<u8> = Vec::new();
    let mut newline = !opts.suppress_newline;

    for (i, arg) in text.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }

        if opts.interpret_escapes {
            let (bytes, stop) = decode_escapes(arg.as_bytes());
            out.extend_from_slice(&bytes);
            if stop {
                newline = false;
                break;
            }
        } else {
            out.extend_from_slice(arg.as_bytes());
        }
    }

    if newline {
        out.push(b'\n');
    }

    write_stdout(&out)
}

fn write_stdout(bytes: &[u8]) -> FerroExitCode {
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    match handle.write_all(bytes).and_then(|_| handle.flush()) {
        Ok(()) => FerroExitCode::Success,
        // reader went away (`echo ... | head -c0`): nothing useful to report
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => FerroExitCode::Failure,
        Err(e) => {
            eprintln!("echo: write error: {e}");
            FerroExitCode::Failure
        }
    }
}

fn parse_options(args: &[OsString]) -> (Options, &[OsString]) {
    let mut opts = Options::default();
    for (i, arg) in args.iter().enumerate() {
        match apply_group(arg.as_bytes(), opts.clone()) {
            Some(updated) => opts = updated,
            None => return (opts, &args[i..]),
        }
    }
    (opts, &[])
}

fn apply_group(arg: &[u8], mut opts: Options) -> Option<Options> {
    let flags = arg.strip_prefix(b"-")?;
    if flags.is_empty() {
        return None;
    }

    for &b in flags {
        match b {
            b'n' => opts.suppress_newline = true,
            b'e' => opts.interpret_escapes = true,
            b'E' => opts.interpret_escapes = false,
            _ => return None,
        }
    }

    Some(opts)
}

fn decode_escapes(input: &[u8]) -> (Vec<u8>, bool) {
    (input.to_vec(), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_unchanged() {
        assert_eq!(decode_escapes(b"abc"), (b"abc".to_vec(), false));
    }
}
