// Topic 23: Modules, visibility, use, constants, statics
// Run: cargo run --example t23_modules

mod shapes {
    pub const PI: f64 = std::f64::consts::PI;

    pub fn circle_area(r: f64) -> f64 { PI * r * r }

    pub struct Square {
        pub side: f64,
        id: u32, // private field
    }

    impl Square {
        pub fn new(side: f64) -> Self { Square { side, id: 1 } }
        pub fn id(&self) -> u32 { self.id }
    }

    pub mod util {
        pub fn double(x: i32) -> i32 { x * 2 }
        pub fn call_parent() -> f64 { super::circle_area(1.0) }
    }

    pub enum Kind { A, B }
}

mod bank {
    pub struct Account { balance: i64 }
    impl Account {
        pub fn new() -> Self { Account { balance: 0 } }
        pub fn deposit(&mut self, n: i64) { self.balance += n; }
        pub fn balance(&self) -> i64 { self.balance }
    }
    fn secret() -> i32 { 42 }
    pub fn reveal() -> i32 { secret() }
}

fn ex221() {
    // Call a function in a module with a path
    println!("{:.2}", shapes::circle_area(2.0));
}

fn ex222() {
    // `use` brings names into scope
    use shapes::circle_area;
    println!("{:.1}", circle_area(1.0));
}

fn ex223() {
    // Nested module and `super`
    println!("{} {:.2}", shapes::util::double(4), shapes::util::call_parent());
}

fn ex224() {
    // Private fields: use a constructor/getter
    let s = shapes::Square::new(3.0);
    println!("{} {}", s.side, s.id());
    // println!("{}", s.id); // ERROR: field `id` is private
}

fn ex225() {
    // Encapsulation: private state, public API
    let mut a = bank::Account::new();
    a.deposit(50);
    println!("{}", a.balance());
}

fn ex226() {
    // Private function reachable only via a public wrapper
    println!("{}", bank::reveal());
    // bank::secret(); // ERROR: function `secret` is private
}

fn ex227() {
    // `use` with alias and grouping
    use std::collections::{HashMap as Map, HashSet};
    let mut m: Map<i32, i32> = Map::new();
    m.insert(1, 2);
    let s: HashSet<i32> = HashSet::new();
    println!("{} {}", m.len(), s.len());
}

fn ex228() {
    // Glob import and enum variants
    use shapes::Kind::*;
    let k = A;
    let name = match k { A => "A", B => "B" };
    println!("{name}");
    let _ = B;
}

fn ex229() {
    // const and static
    const LIMIT: usize = 3;
    static GREETING: &str = "hi";
    let arr = [0; LIMIT];
    println!("{} {}", arr.len(), GREETING);
}

fn ex230() {
    // const fn: evaluated at compile time
    const fn square(x: u32) -> u32 { x * x }
    const N: u32 = square(12);
    let table = [0u8; square(2) as usize];
    println!("{N} {}", table.len());
}

fn main() {
    ex221(); ex222(); ex223(); ex224(); ex225();
    ex226(); ex227(); ex228(); ex229(); ex230();
}
