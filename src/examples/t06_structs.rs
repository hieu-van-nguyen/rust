// Topic 6: Structs and methods
// Run: cargo run --example t06_structs

#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
    active: bool,
}

#[derive(Debug)]
struct Rect {
    w: u32,
    h: u32,
}

impl Rect {
    fn new(w: u32, h: u32) -> Self { Self { w, h } }
    fn square(s: u32) -> Self { Self { w: s, h: s } }
    fn area(&self) -> u32 { self.w * self.h }
    fn scale(&mut self, k: u32) { self.w *= k; self.h *= k; }
    fn can_hold(&self, other: &Rect) -> bool { self.w > other.w && self.h > other.h }
    fn into_tuple(self) -> (u32, u32) { (self.w, self.h) }
}

fn ex051() {
    // Define and instantiate a struct
    let u = User { name: "Ann".to_string(), age: 30, active: true };
    println!("{} {} {}", u.name, u.age, u.active);
}

fn ex052() {
    // Mutable struct fields
    let mut u = User { name: "Bob".into(), age: 20, active: false };
    u.age += 1;
    u.active = true;
    println!("{:?}", u);
}

fn ex053() {
    // Field init shorthand
    let name = String::from("Cy");
    let age = 40;
    let u = User { name, age, active: true };
    println!("{:?}", u);
}

fn ex054() {
    // Struct update syntax
    let a = User { name: "Di".into(), age: 25, active: true };
    let b = User { name: "Ed".into(), ..a.clone() };
    println!("{:?}", b);
}

fn ex055() {
    // Tuple structs
    struct Color(u8, u8, u8);
    let red = Color(255, 0, 0);
    println!("{} {} {}", red.0, red.1, red.2);
}

fn ex056() {
    // Unit-like struct
    struct Marker;
    let _m = Marker;
    println!("unit struct has no fields");
}

fn ex057() {
    // Methods with &self
    let r = Rect::new(3, 4);
    println!("area = {}", r.area());
}

fn ex058() {
    // Associated function (no self) called with ::
    let s = Rect::square(5);
    println!("{:#?}", s);
}

fn ex059() {
    // &mut self method and consuming self method
    let mut r = Rect::new(2, 3);
    r.scale(2);
    println!("{:?}", r.into_tuple());
}

fn ex060() {
    // Comparing structs, can_hold, derive PartialEq
    let big = Rect::new(10, 10);
    let small = Rect::new(2, 2);
    println!("{} {}", big.can_hold(&small), small.can_hold(&big));
    let u1 = User { name: "A".into(), age: 1, active: true };
    println!("{}", u1 == u1.clone());
}

fn main() {
    ex051(); ex052(); ex053(); ex054(); ex055();
    ex056(); ex057(); ex058(); ex059(); ex060();
}
