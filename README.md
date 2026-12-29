# ferrocore 🦀

A cleanroom implementation of GNU coreutils and other command-line tools for Unix and Linux, written in Rust from POSIX specifications and documented behaviour.


## Supported Commands

| Command | Status | Description |
| :--- | :--- | :--- |
| `true` | ✅ Done | Exit with status code `0` |
| `false` | ✅ Done | Exit with status code `1` |
| `yes` | ✅ Done | Repeatedly output a line until killed |
| `echo` | ✅ Done  | Display a line of text |
| `pwd` | ✅ Done  | Display a line of text |
| `whoami` | Planned | Display the full filename of the current working directory |
| `hostname` | Planned | - |

## Usage
```bash
# Build the release binary & execute via cargo
cargo build --release
cargo run -- echo "hello there"

# Run directly as a subcommand
./target/release/ferrocore yes hello
    
# Or multicall via symlink
ln -s "$PWD/target/release/ferrocore" ~/bin/yes
yes hello
```

## Contributing

Contributions are welcome! Because **ferrocore** is a cleanroom implementation, please follow these guidelines when submitting pull requests:

1. **Cleanroom Rule:** Base all implementations strictly on POSIX specifications, man pages, and black-box testing against existing tools. Do not copy or reference source code from GNU coreutils or other GPL-licensed implementations.
2. **Platform Target:** Utilities target Unix and Linux systems.
3. **Quality Checks:** Before opening a PR, make sure formatting, linting, and tests pass:
```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

## License
This project is licensed under the [MIT License](LICENSE)