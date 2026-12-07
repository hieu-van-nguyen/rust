# rust_dev

A workspace for learning Rust. The main content is `rust_examples/`: 300 small, runnable examples for beginners, using only the standard library.

## Quick start

Requires Rust (edition 2024, tested with cargo/rustc 1.100).

```sh
cd rust_examples
cargo run --example t01_basics     # run one topic (10 examples)
cargo build --examples             # compile all 30 topics
```

Each topic file has ten `fn exNNN()` functions, each showing one concept with a one-line comment. Read the code, guess the output, then run it. Lines starting with `// ERROR:` show code the compiler rejects.

## Layout

- `rust_examples/examples/`: 30 topic files, `t01_basics.rs` through `t30_mini_programs.rs`
- `rust_examples/README.md`: full index of topics and example numbers
- `rust_examples/src/main.rs`: unused placeholder
- `main.rs`, `main`: older scratch file and its compiled binary
- `AGENTS.md`: conventions for AI assistants working here

## Topics

- 001-050: basics, types, control flow, functions, ownership
- 051-100: structs, enums and `match`, `Option`/`Result`, strings, `Vec`
- 101-150: `HashMap`, other collections, traits, generics, lifetimes
- 151-200: closures, iterators, smart pointers, interior mutability
- 201-250: threads, `Mutex`/atomics, modules, patterns, macros
- 251-300: numbers, file I/O, algorithms, design patterns, mini programs

## Check everything

Run from `rust_examples/` after `cargo build --examples`:

```sh
for f in examples/*.rs; do n=$(basename $f .rs); ./target/debug/examples/$n >/dev/null 2>&1 || echo "FAIL $n"; done
```

No output means every example exits 0.
