// Topic 8: Option and Result, error handling
// Run: cargo run --example t08_option_result

use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;

fn ex071() {
    // Option<T>: Some(value) or None (no null in Rust)
    let some: Option<i32> = Some(5);
    let none: Option<i32> = None;
    println!("{:?} {:?}", some, none);
}

fn ex072() {
    // unwrap_or / unwrap_or_default
    let a: Option<i32> = None;
    println!("{} {}", a.unwrap_or(10), a.unwrap_or_default());
}

fn ex073() {
    // map and and_then on Option
    let x = Some(4);
    println!("{:?}", x.map(|v| v * 2));
    println!("{:?}", x.and_then(|v| if v > 5 { Some(v) } else { None }));
}

fn ex074() {
    // Option returned from lookups
    let v = vec![10, 20, 30];
    println!("{:?} {:?}", v.get(1), v.get(9));
    let mut m = HashMap::new();
    m.insert("k", 1);
    println!("{:?}", m.get("k"));
}

fn ex075() {
    // Result<T, E>: Ok or Err
    let good: Result<i32, _> = "42".parse::<i32>();
    let bad: Result<i32, _> = "abc".parse::<i32>();
    println!("{:?}", good);
    println!("{:?}", bad);
}

fn ex076() {
    // Matching on Result
    match "7".parse::<u8>() {
        Ok(n) => println!("number {n}"),
        Err(e) => println!("error: {e}"),
    }
    match "300".parse::<u8>() {
        Ok(n) => println!("number {n}"),
        Err(e) => println!("error: {e}"),
    }
}

fn ex077() {
    // The ? operator propagates errors
    fn sum(a: &str, b: &str) -> Result<i32, ParseIntError> {
        let x: i32 = a.parse()?;
        let y: i32 = b.parse()?;
        Ok(x + y)
    }
    println!("{:?} {:?}", sum("1", "2"), sum("1", "z").is_err());
}

fn ex078() {
    // Custom error type with Display
    #[derive(Debug)]
    enum MathError { DivByZero, Negative }
    impl fmt::Display for MathError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                MathError::DivByZero => write!(f, "division by zero"),
                MathError::Negative => write!(f, "negative input"),
            }
        }
    }
    fn div(a: i32, b: i32) -> Result<i32, MathError> {
        if b == 0 { Err(MathError::DivByZero) } else { Ok(a / b) }
    }
    println!("{:?}", div(6, 3));
    if let Err(e) = div(1, 0) { println!("error: {e}"); }
    let _ = MathError::Negative;
}

fn ex079() {
    // Box<dyn Error> for mixed error types
    use std::error::Error;
    fn run() -> Result<i32, Box<dyn Error>> {
        let n: i32 = "5".parse()?;
        if n > 3 { return Err("too big".into()); }
        Ok(n)
    }
    println!("{:?}", run().map_err(|e| e.to_string()));
}

fn ex080() {
    // Converting between Option and Result; ok_or, ok(), expect, unwrap_or_else
    let o: Option<i32> = None;
    let r: Result<i32, &str> = o.ok_or("missing");
    println!("{:?}", r);
    let n = "9".parse::<i32>().ok();
    println!("{:?}", n);
    let v = "x".parse::<i32>().unwrap_or_else(|_| -1);
    println!("{v}");
    println!("{}", Some(2).expect("has value"));
}

fn main() {
    ex071(); ex072(); ex073(); ex074(); ex075();
    ex076(); ex077(); ex078(); ex079(); ex080();
}
