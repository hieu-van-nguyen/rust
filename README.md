# rust

A Rust learning repo: 300 small, runnable examples for beginners, grouped into 30 topic files of 10 examples each. Standard library only, no crates.

## How to use it

Each file in `src/examples/` is a standalone program. Every example is a function `exNNN()` that starts with a one-line comment explaining the concept, and `main()` runs all ten in order. Read an example, guess what it prints, then run it.

Lines marked `// ERROR: ...` show code the compiler rejects (borrow-checker mistakes, for example). They are comments so the file still builds.

## Running

Requires Rust with edition 2024 support (tested with rustc/cargo 1.100). From the repo root:

```sh
cargo run --example t01_basics     # run one topic (10 examples)
cargo build --examples             # compile all 30 topics
```

## Topics

| File | Examples | Topic |
|---|---|---|
| `t01_basics.rs` | 001-010 | Printing, variables, constants, shadowing |
| `t02_types.rs` | 011-020 | Scalar and compound types |
| `t03_control_flow.rs` | 021-030 | Control flow |
| `t04_functions.rs` | 031-040 | Functions |
| `t05_ownership.rs` | 041-050 | Ownership, borrowing, slices |
| `t06_structs.rs` | 051-060 | Structs and methods |
| `t07_enums_match.rs` | 061-070 | Enums and pattern matching |
| `t08_option_result.rs` | 071-080 | `Option`, `Result`, error handling |
| `t09_strings.rs` | 081-090 | Strings |
| `t10_vec.rs` | 091-100 | `Vec` |
| `t11_hashmap.rs` | 101-110 | `HashMap` and `HashSet` |
| `t12_collections_more.rs` | 111-120 | `BTreeMap`, `VecDeque`, `BinaryHeap`, and more |
| `t13_traits.rs` | 121-130 | Traits |
| `t14_generics.rs` | 131-140 | Generics |
| `t15_lifetimes.rs` | 141-150 | Lifetimes |
| `t16_closures.rs` | 151-160 | Closures |
| `t17_iterators.rs` | 161-170 | Iterator basics and adapters |
| `t18_iterators_adv.rs` | 171-180 | Custom iterators, `collect` targets, `partition` |
| `t19_smart_pointers.rs` | 181-190 | `Box`, `Rc`, `Arc`, `Deref`, `Drop` |
| `t20_interior_mutability.rs` | 191-200 | `Cell`, `RefCell`, `Rc<RefCell>`, `Weak` |
| `t21_threads.rs` | 201-210 | Threads and message passing |
| `t22_sync.rs` | 211-220 | `Mutex`, `RwLock`, atomics, shared state |
| `t23_modules.rs` | 221-230 | Modules, visibility, `use`, constants, statics |
| `t24_patterns.rs` | 231-240 | Pattern matching in depth |
| `t25_macros_misc.rs` | 241-250 | Macros and handy std macros |
| `t26_numbers.rs` | 251-260 | Numbers, math, conversions |
| `t27_file_io.rs` | 261-270 | Files, paths, I/O (temp dir only, cleaned up) |
| `t28_algorithms.rs` | 271-280 | Classic algorithms |
| `t29_patterns_design.rs` | 281-290 | Idiomatic design patterns |
| `t30_mini_programs.rs` | 291-300 | Mini programs that combine everything |

## Layout

- `Cargo.toml`: package `rust_examples`, no dependencies, no library or binary target. It lists each topic file as an `[[example]]` with its path, because Cargo only finds examples on its own in a top-level `examples/` folder.
- `src/examples/`: the 30 topic files
- `AGENTS.md`: conventions for AI coding assistants working in this repo
