# rust_dev

Rust learning workspace. Main content: `rust_examples/`, 300 small runnable examples for beginners.

## Stack
- Language: Rust, edition 2024 (rustc/cargo 1.100)
- Dependencies: none (std only). Do not add crates.
- Git: not a repository

## Structure
- `rust_examples/Cargo.toml`: package `rust_examples`, no deps
- `rust_examples/examples/t01_*.rs` ... `t30_*.rs`: 30 topic files, 10 examples each
- `rust_examples/src/main.rs`: unused `cargo new` placeholder
- `rust_examples/README.md`: topic index with example number ranges
- `main.rs`, `main` (repo root): older scratch file and compiled binary; leave alone
- `.vscode/`, `.wibey/`: editor/tool config

## Example file conventions
- Header: `// Topic N: <title>` then `// Run: cargo run --example <name>`
- Each example is `fn exNNN()` with a one-line `//` comment first. Numbers are global and sequential: 001-300, ten per file (t01 = 001-010, t02 = 011-020, and so on).
- `main()` calls the 10 functions in order. Every `exNNN` must be called, or rustc warns about dead code.
- Example-local structs, enums, and traits are defined inside the function when possible. Shared types go at file top.
- File names start with a letter (`tNN_`), not a digit.
- Borrow-checker/compile errors are shown only as `// ERROR: ...` comments, never as live code.
- File-level `#![allow(dead_code)]` is used where types exist only to be printed with `{:?}` (t14, t29, t30). Prefer `#[allow(dead_code)]` on a single item when only one is affected.

## Hard requirements for examples
- Every example binary must exit 0, with no stdin, no panics, and no infinite loops.
- Output must be deterministic. Sort `HashMap`/`HashSet` results before printing. No timing-dependent output.
- Disk I/O goes only to `std::env::temp_dir()` with a per-process unique name, and is deleted afterward (see `tmp()` in `t27_file_io.rs`).
- Edition 2024 rules: `std::env::set_var` is unsafe, `gen` is a reserved keyword, and references to `static mut` are rejected. Use atomics or `OnceLock` for globals.
- Keep examples short and beginner-readable. One concept per function.

## Commands
Run from `rust_examples/`:
- Build all: `cargo build --examples`
- Run one topic: `cargo run --example t01_basics`
- Lint: `cargo clippy --examples` (must have zero `error:`; style warnings are tolerated on purpose)
- Format: `cargo fmt` is not enforced. Files use compact one-line `ex001(); ex002(); ...` calls in `main`.
- No unit tests. Verification is build plus running every example.

Run all examples (macOS has no `timeout`):
```sh
for f in examples/*.rs; do n=$(basename $f .rs); ./target/debug/examples/$n >/dev/null 2>&1 || echo "FAIL $n"; done
```

Count check (expect 300, no duplicates):
```sh
grep -hE "^fn ex[0-9]{3}" examples/*.rs | wc -l
grep -hoE "^fn ex[0-9]{3}" examples/*.rs | sort | uniq -d
```

## Working on this project
- After any edit: `cargo build --examples` must be warning-free, then run the affected example.
- Adding examples: continue numbering at ex301 in a new `t31_*.rs`, then update `README.md` (index row with range). Keep 10 per file.
- Removing or renumbering examples: renumber consecutively and regenerate the README index so ranges stay correct.
- Pitfalls hit before: `println!("{:?} {:?}", q, q.pop_front())` fails the borrow checker (bind the result first); `p.peek()` and `p.next()` in one `println!` has the same problem; `3.14`/`2.718` float literals trigger clippy's deny-level `approx_constant` (use `std::f64::consts` or other values); `x == x` on NaN needs `#[allow(clippy::eq_op)]`.
- Do not suppress warnings broadly with crate-level allows to make a build pass; fix the code.
- Use `$HOME/.local/bin/bun` for bun if ever needed; no JS tooling is used here.
