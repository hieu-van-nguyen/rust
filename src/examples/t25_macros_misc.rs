// Topic 25: Macros and handy std macros
// Run: cargo run --example t25_macros_misc

macro_rules! square {
    ($x:expr) => { $x * $x };
}

macro_rules! maximum {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = maximum!($($rest),+);
        if a > b { a } else { b }
    }};
}

macro_rules! my_vec {
    ( $( $x:expr ),* ) => {{
        let mut v = Vec::new();
        $( v.push($x); )*
        v
    }};
}

fn ex241() {
    // format! builds a String; print!/println! write to stdout
    let s = format!("{}-{}", "a", 1);
    print!("{s}");
    println!();
}

fn ex242() {
    // eprintln! writes to stderr
    eprintln!("this goes to stderr");
    println!("stdout is separate");
}

fn ex243() {
    // vec! and matches!
    let v = vec![1; 3];
    println!("{:?} {}", v, matches!(v.len(), 1..=5));
}

fn ex244() {
    // assert! family: panic only on failure
    let (a, b) = (2, 3);
    assert!(a + a == 4);
    assert_eq!(a * b, 6);
    assert_ne!(a, b);
    debug_assert!(a < b);
    println!("all assertions passed");
}

fn ex245() {
    // dbg! prints expression, value, and location to stderr
    let x = dbg!(2 + 3);
    println!("{x}");
}

fn ex246() {
    // todo!/unimplemented!/unreachable! compile but panic if reached
    fn later() -> i32 { todo!("write me") }
    let _ = later; // not called
    println!("todo!() placeholders compile fine");
}

fn ex247() {
    // Declarative macro with one argument
    println!("{}", square!(7));
}

fn ex248() {
    // Macro with repetition and recursion
    println!("{}", maximum!(3, 9, 4, 1));
}

fn ex249() {
    // Macro that builds a collection
    let v = my_vec![1, 2, 3];
    println!("{:?}", v);
}

fn ex250() {
    // stringify!, concat!, line!, file!, env!, cfg!
    println!("{}", stringify!(a + b));
    println!("{}", concat!("a", 1, true));
    println!("line {}", line!());
    println!("{}", file!().ends_with(".rs"));
    println!("{}", env!("CARGO_PKG_NAME"));
    println!("{}", cfg!(debug_assertions));
}

fn main() {
    ex241(); ex242(); ex243(); ex244(); ex245();
    ex246(); ex247(); ex248(); ex249(); ex250();
}
