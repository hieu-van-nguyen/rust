// Topic 29: Idiomatic design patterns
// Run: cargo run --example t29_patterns_design
#![allow(dead_code)] // fields are only shown via Debug

use std::collections::HashMap;
use std::convert::TryFrom;
use std::fmt;

fn ex281() {
    // Default trait and struct update with ..Default::default()
    #[derive(Debug, Default)]
    struct Config { host: String, port: u16, verbose: bool }
    let c = Config { port: 8080, ..Default::default() };
    println!("{:?}", c);
}

fn ex282() {
    // Builder pattern
    #[derive(Debug)]
    struct Req { url: String, retries: u32 }
    struct ReqBuilder { url: String, retries: u32 }
    impl ReqBuilder {
        fn new(url: &str) -> Self { Self { url: url.into(), retries: 0 } }
        fn retries(mut self, n: u32) -> Self { self.retries = n; self }
        fn build(self) -> Req { Req { url: self.url, retries: self.retries } }
    }
    println!("{:?}", ReqBuilder::new("http://x").retries(3).build());
}

fn ex283() {
    // Newtype pattern for type safety
    struct UserId(u32);
    struct OrderId(u32);
    fn find_user(id: UserId) -> String { format!("user#{}", id.0) }
    println!("{}", find_user(UserId(7)));
    let _ = OrderId(1).0;
}

fn ex284() {
    // State machine with an enum
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Light { Red, Green, Yellow }
    impl Light {
        fn next(self) -> Light {
            match self { Light::Red => Light::Green, Light::Green => Light::Yellow, Light::Yellow => Light::Red }
        }
    }
    let mut l = Light::Red;
    for _ in 0..4 { print!("{:?} ", l); l = l.next(); }
    println!();
}

fn ex285() {
    // TryFrom for validated construction
    #[derive(Debug)]
    struct Even(u32);
    impl TryFrom<u32> for Even {
        type Error = String;
        fn try_from(n: u32) -> Result<Self, String> {
            if n % 2 == 0 { Ok(Even(n)) } else { Err(format!("{n} is odd")) }
        }
    }
    println!("{:?} {:?}", Even::try_from(4), Even::try_from(5));
}

fn ex286() {
    // From for error conversion with ?
    #[derive(Debug)]
    enum AppErr { Parse(std::num::ParseIntError) }
    impl From<std::num::ParseIntError> for AppErr {
        fn from(e: std::num::ParseIntError) -> Self { AppErr::Parse(e) }
    }
    fn parse(s: &str) -> Result<i32, AppErr> { Ok(s.parse::<i32>()?) }
    println!("{:?} {}", parse("5"), parse("x").is_err());
    let AppErr::Parse(_) = parse("y").unwrap_err();
}

fn ex287() {
    // FromStr: enable "text".parse::<T>()
    use std::str::FromStr;
    #[derive(Debug)]
    struct Point { x: i32, y: i32 }
    impl FromStr for Point {
        type Err = String;
        fn from_str(s: &str) -> Result<Self, String> {
            let (a, b) = s.split_once(',').ok_or("no comma")?;
            Ok(Point { x: a.trim().parse().map_err(|_| "bad x")?, y: b.trim().parse().map_err(|_| "bad y")? })
        }
    }
    println!("{:?} {:?}", "3, 4".parse::<Point>(), "oops".parse::<Point>());
}

fn ex288() {
    // Custom ordering with Ord/PartialOrd
    use std::cmp::Ordering;
    #[derive(Debug, PartialEq, Eq)]
    struct Task { pri: u32, name: &'static str }
    impl Ord for Task {
        fn cmp(&self, o: &Self) -> Ordering { o.pri.cmp(&self.pri).then(self.name.cmp(o.name)) }
    }
    impl PartialOrd for Task { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
    let mut v = vec![Task { pri: 1, name: "b" }, Task { pri: 5, name: "a" }, Task { pri: 1, name: "a" }];
    v.sort();
    println!("{:?}", v.iter().map(|t| t.name.to_string() + &t.pri.to_string()).collect::<Vec<_>>());
}

fn ex289() {
    // Structs as HashMap keys (Hash + Eq)
    #[derive(Hash, PartialEq, Eq, Debug)]
    struct Pos(i32, i32);
    let mut m = HashMap::new();
    m.insert(Pos(0, 0), "origin");
    println!("{:?}", m.get(&Pos(0, 0)));
}

fn ex290() {
    // Strategy via trait objects and closures; Display for enum
    #[derive(Clone, Copy)]
    enum Op { Add, Mul }
    impl fmt::Display for Op {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str(match self { Op::Add => "+", Op::Mul => "*" })
        }
    }
    let ops: [(Op, Box<dyn Fn(i32, i32) -> i32>); 2] = [(Op::Add, Box::new(|a, b| a + b)), (Op::Mul, Box::new(|a, b| a * b))];
    for (op, f) in &ops { println!("3 {op} 4 = {}", f(3, 4)); }
}

fn main() {
    ex281(); ex282(); ex283(); ex284(); ex285();
    ex286(); ex287(); ex288(); ex289(); ex290();
}
