// Topic 4: Functions
// Run: cargo run --example t04_functions

fn ex031() {
    // Basic function with parameters
    fn greet(name: &str) {
        println!("Hello, {name}!");
    }
    greet("Rust");
}

fn ex032() {
    // Return value: last expression, no semicolon
    fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    println!("{}", add(2, 3));
}

fn ex033() {
    // Early return with `return`
    fn abs(n: i32) -> i32 {
        if n < 0 {
            return -n;
        }
        n
    }
    println!("{} {}", abs(-5), abs(5));
}

fn ex034() {
    // Returning multiple values via a tuple
    fn min_max(v: &[i32]) -> (i32, i32) {
        (*v.iter().min().unwrap(), *v.iter().max().unwrap())
    }
    let (lo, hi) = min_max(&[3, 1, 4, 1, 5]);
    println!("{lo} {hi}");
}

fn ex035() {
    // Blocks are expressions
    let y = {
        let x = 3;
        x + 1
    };
    println!("y = {y}");
}

fn ex036() {
    // Recursion
    fn factorial(n: u64) -> u64 {
        if n <= 1 { 1 } else { n * factorial(n - 1) }
    }
    println!("5! = {}", factorial(5));
}

fn ex037() {
    // Function pointers: functions are values
    fn double(x: i32) -> i32 { x * 2 }
    fn apply(f: fn(i32) -> i32, v: i32) -> i32 { f(v) }
    println!("{}", apply(double, 21));
}

fn ex038() {
    // Diverging function: returns `!` (never)
    fn fail(msg: &str) -> ! {
        panic!("{msg}");
    }
    let _ = fail; // referenced but not called, so the example exits cleanly
    println!("`!` means the function never returns");
}

fn ex039() {
    // Nested functions and constants inside functions
    fn outer() -> i32 {
        const BASE: i32 = 10;
        fn inner(x: i32) -> i32 { x + BASE }
        inner(5)
    }
    println!("{}", outer());
}

fn ex040() {
    // Generic function
    fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
        let mut m = items[0];
        for &i in items {
            if i > m { m = i; }
        }
        m
    }
    println!("{} {}", largest(&[1, 9, 3]), largest(&[1.5, 0.2]));
}

fn main() {
    ex031(); ex032(); ex033(); ex034(); ex035();
    ex036(); ex037(); ex038(); ex039(); ex040();
}
