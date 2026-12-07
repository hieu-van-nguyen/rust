// Topic 1: Basics - printing, variables, constants, shadowing
// Run: cargo run --example t01_basics

fn ex001() {
    // Hello world with println!
    println!("Hello, world!");
}

fn ex002() {
    // Variables are immutable by default
    let x = 5;
    println!("x = {x}");
    // x = 6; // ERROR: cannot assign twice to immutable variable
}

fn ex003() {
    // `mut` makes a variable mutable
    let mut count = 0;
    count += 1;
    count += 1;
    println!("count = {count}");
}

fn ex004() {
    // Shadowing: re-declare a name, even with a new type
    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces = {spaces}");
}

fn ex005() {
    // Constants: always immutable, type required, UPPER_SNAKE_CASE
    const MAX_POINTS: u32 = 100_000;
    println!("max = {MAX_POINTS}");
}

fn ex006() {
    // Type annotations
    let a: i32 = -42;
    let b: u8 = 255;
    let c: f64 = 2.5;
    println!("{a} {b} {c}");
}

fn ex007() {
    // Positional and named format arguments
    println!("{0} {1} {0}", "a", "b");
    println!("{name} is {age}", name = "Ann", age = 30);
}

fn ex008() {
    // Debug formatting with {:?} and pretty debug {:#?}
    let v = vec![1, 2, 3];
    println!("{:?}", v);
    println!("{:#?}", (1, "two"));
}

fn ex009() {
    // Number formatting: width, precision, padding, bases
    println!("[{:5}] [{:<5}] [{:^5}] [{:>5}]", 42, 42, 42, 42);
    println!("{:.2} {:05} {:+}", 1.23456, 42, 7);
    println!("{:b} {:o} {:x} {:X} {:#x}", 10, 10, 255, 255, 255);
}

fn ex010() {
    // Comments: line, block, and doc comments
    // line comment
    /* block comment */
    // Doc comments (///) go above items like fns/structs, not statements
    let _unused = 1; // leading underscore silences "unused" warnings
    println!("comments are ignored by the compiler");
}

fn main() {
    ex001(); ex002(); ex003(); ex004(); ex005();
    ex006(); ex007(); ex008(); ex009(); ex010();
}
