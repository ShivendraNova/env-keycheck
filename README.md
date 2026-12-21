# env-keycheck

Compare two dotenv files without printing values.

## Try a failing example

With Rust and Cargo installed, run these commands from the repository root.

```sh
cargo test --locked
cargo run --locked -- example.env local.sample
```

The sample intentionally reports `Missing PORT` and exits with code 1. Replace the sample paths with your own files.

Supports one NAME=value per line, optional export, blank lines and # comments. Duplicate names and malformed lines stop the check. Empty values count as present. Only key names are compared.

Inputs must be UTF-8 and at most 4 MiB each. Exit codes are 0 for success, 1 for findings and 2 for input errors. No external crates or network requests are required.

