// Topic 16: Closures
// Run: cargo run --example t16_closures

fn ex151() {
    // Basic closure
    let add = |a, b| a + b;
    println!("{}", add(2, 3));
}

fn ex152() {
    // Typed closure with block body
    let square = |x: i32| -> i32 {
        let r = x * x;
        r
    };
    println!("{}", square(7));
}

fn ex153() {
    // Capturing the environment by reference
    let factor = 3;
    let times = |x| x * factor;
    println!("{} {}", times(4), factor);
}

fn ex154() {
    // Mutable capture (FnMut)
    let mut count = 0;
    let mut inc = || { count += 1; count };
    inc();
    inc();
    println!("{}", count);
}

fn ex155() {
    // move closures take ownership
    let name = String::from("Rust");
    let greet = move || println!("Hi {name}");
    greet();
    // println!("{name}"); // ERROR: moved into closure
}

fn ex156() {
    // Passing closures to functions (generic Fn)
    fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }
    println!("{}", apply(|x| x + 1, 10));
}

fn ex157() {
    // FnOnce: can only be called once (consumes captured value)
    fn run<F: FnOnce() -> String>(f: F) -> String { f() }
    let s = String::from("owned");
    println!("{}", run(move || s));
}

fn ex158() {
    // Returning closures
    fn adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }
    let add5 = adder(5);
    println!("{}", add5(10));
}

fn ex159() {
    // Boxed closures stored in a Vec
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(|x| x - 3),
    ];
    println!("{}", ops.iter().fold(10, |acc, f| f(acc)));
}

fn ex160() {
    // Closures as sort keys and callbacks
    let mut words = vec!["banana", "kiwi", "apple"];
    words.sort_by_key(|w| w.len());
    println!("{:?}", words);
    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}

fn main() {
    ex151(); ex152(); ex153(); ex154(); ex155();
    ex156(); ex157(); ex158(); ex159(); ex160();
}
