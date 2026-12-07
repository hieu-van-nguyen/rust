// Topic 13: Traits
// Run: cargo run --example t13_traits

use std::fmt;

trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat;

impl Speak for Dog { fn speak(&self) -> String { "Woof".into() } }
impl Speak for Cat { fn speak(&self) -> String { "Meow".into() } }

fn ex121() {
    // Define and implement a trait
    println!("{} {}", Dog.speak(), Cat.speak());
}

fn ex122() {
    // Default method implementations
    trait Greet {
        fn name(&self) -> String;
        fn hello(&self) -> String { format!("Hello, {}!", self.name()) }
    }
    struct P;
    impl Greet for P { fn name(&self) -> String { "Pat".into() } }
    println!("{}", P.hello());
}

fn ex123() {
    // Trait as parameter (static dispatch)
    fn talk(x: &impl Speak) { println!("{}", x.speak()); }
    talk(&Dog);
    talk(&Cat);
}

fn ex124() {
    // Trait bound syntax
    fn talk_twice<T: Speak>(x: &T) { println!("{0} {0}", x.speak()); }
    talk_twice(&Dog);
}

fn ex125() {
    // where clauses
    fn show<T, U>(t: T, u: U) -> String
    where
        T: fmt::Display,
        U: fmt::Debug,
    {
        format!("{t} / {u:?}")
    }
    println!("{}", show(1, "x"));
}

fn ex126() {
    // Trait objects: dynamic dispatch with Box<dyn Trait>
    let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    for a in &zoo { println!("{}", a.speak()); }
}

fn ex127() {
    // Returning impl Trait
    fn make() -> impl Speak { Dog }
    println!("{}", make().speak());
}

fn ex128() {
    // Implement Display for your type
    struct Point { x: i32, y: i32 }
    impl fmt::Display for Point {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "({}, {})", self.x, self.y)
        }
    }
    let p = Point { x: 1, y: 2 };
    println!("{p} {}", p.to_string());
}

fn ex129() {
    // Derive common traits
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
    struct Id(u32);
    let a = Id(1);
    let b = a; // Copy
    println!("{:?} {} {} {:?}", a, a == b, a < Id(2), Id::default());
}

fn ex130() {
    // Operator overloading with std::ops::Add; From/Into
    use std::ops::Add;
    #[derive(Debug, Clone, Copy)]
    struct V(i32, i32);
    impl Add for V {
        type Output = V;
        fn add(self, o: V) -> V { V(self.0 + o.0, self.1 + o.1) }
    }
    println!("{:?}", V(1, 2) + V(3, 4));
    struct Meters(f64);
    impl From<f64> for Meters { fn from(x: f64) -> Self { Meters(x) } }
    let m: Meters = 2.5.into();
    println!("{}", m.0);
}

fn main() {
    ex121(); ex122(); ex123(); ex124(); ex125();
    ex126(); ex127(); ex128(); ex129(); ex130();
}
