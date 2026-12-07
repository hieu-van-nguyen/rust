# rust

Rust learning repo: 300 small runnable examples for beginners in `src/examples/`, 30 topic files of 10 examples each.

## Stack
- Language: Rust, edition 2024 (rustc/cargo 1.100)
- Dependencies: none (std only). Do not add crates.
- Git: yes, branch `main`
- Developed on Windows (PowerShell is the default shell; Git Bash is also available)

## Structure
- `Cargo.toml`: package `rust_examples`, no deps, no lib/bin target on purpose. Examples live in `src/examples/`, which Cargo does not auto-discover, so each file has an explicit `[[example]]` entry (`name` + `path`). A new topic file needs a new entry, or Cargo ignores it.
- `Cargo.lock`, `.gitignore` (ignores `/target`): present locally, untracked like `Cargo.toml` until the owner commits them
- `src/examples/t01_*.rs` ... `t30_*.rs`: 30 topic files, each a standalone program with its own `main()`
- `README.md`: user-facing intro, run instructions, and the full topic index (file, example range, title)

## Example file conventions
- Header: `// Topic N: <title>` then `// Run: cargo run --example <name>`.
- Each example is `fn exNNN()` with a one-line `//` comment first. Numbers are global and sequential, 001-300, ten per file (t01 = 001-010, t02 = 011-020, and so on).
- `main()` calls the 10 functions in order, as compact one-line `ex001(); ex002(); ...` calls. Every `exNNN` must be called, or rustc warns about dead code.
- Define example-local structs, enums, and traits inside the function when possible. Shared types go at file top.
- File names start with a letter (`tNN_`), not a digit.
- Borrow-checker/compile errors appear only as `// ERROR: ...` comments, never as live code.
- File-level `#![allow(dead_code)]` is used where types exist only to be printed with `{:?}` (t14, t29, t30). Prefer `#[allow(dead_code)]` on a single item when only one is affected (as in t10, t19).
- `t25_macros_misc.rs` prints `env!("CARGO_PKG_NAME")`, so it must be built through Cargo. Renaming the package changes its output.
- `cargo fmt` is not enforced.

## Hard requirements for examples
- Every example binary must exit 0, with no stdin, no panics, and no infinite loops.
- Output must be deterministic. Sort `HashMap`/`HashSet` results before printing. No timing-dependent output.
- Disk I/O goes only to `std::env::temp_dir()` with a per-process unique name, and is deleted afterward (see `tmp()` in `t27_file_io.rs`).
- Edition 2024 rules: `std::env::set_var` is unsafe, `gen` is a reserved keyword, and references to `static mut` are rejected. Use atomics or `OnceLock` for globals.
- Keep examples short and beginner-readable. One concept per function.

## Commands
Run from the repo root:
- Build all: `cargo build --examples` (must be warning-free)
- Run one topic: `cargo run --example t01_basics`
- Lint: `cargo clippy --examples` (must have zero `error:`; style warnings are tolerated on purpose)
- No unit tests. Verification is build plus running every example.

Run all examples, Git Bash (no output means all exited 0):
```sh
for f in src/examples/*.rs; do n=$(basename $f .rs); ./target/debug/examples/$n >/dev/null 2>&1 || echo "FAIL $n"; done
```

PowerShell:
```powershell
Get-ChildItem src/examples/*.rs | ForEach-Object { & "target/debug/examples/$($_.BaseName).exe" | Out-Null; if ($LASTEXITCODE -ne 0) { "FAIL $($_.BaseName)" } }
```

Count check (expect 300, and no duplicates printed):
```sh
grep -hE "^fn ex[0-9]{3}" src/examples/*.rs | wc -l
grep -hoE "^fn ex[0-9]{3}" src/examples/*.rs | sort | uniq -d
```

Environment note: on the owner's machine, Windows Application Control may block an agent's sandboxed shell from executing built binaries and `cargo-clippy` (os error 4551). If that happens, report that runs/lint were not verified rather than claiming success, and ask the user to run them.

## Working on this repo
- After any edit: `cargo build --examples` must be warning-free, then run the affected example.
- Adding examples: continue numbering at ex301 in a new `src/examples/t31_*.rs` with 10 examples, add its `[[example]]` entry to `Cargo.toml`, then add a row to the topic table in `README.md`.
- Removing or renumbering examples: renumber consecutively and update the README topic table so ranges stay correct.
- Pitfalls hit before: `println!("{:?} {:?}", q, q.pop_front())` fails the borrow checker (bind the result first); `p.peek()` and `p.next()` in one `println!` has the same problem; `3.14`/`2.718` float literals trigger clippy's deny-level `approx_constant` (use `std::f64::consts` or other values); `x == x` on NaN needs `#[allow(clippy::eq_op)]`.
- Don't make a build pass by suppressing warnings broadly with crate-level allows. Fix the code.
