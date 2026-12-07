// Topic 2: Scalar & compound types
// Run: cargo run --example t02_types

fn ex011() {
    // Integer types and their ranges
    println!("i8: {}..={}", i8::MIN, i8::MAX);
    println!("u16 max: {}", u16::MAX);
    println!("i64 max: {}", i64::MAX);
}

fn ex012() {
    // Integer literals in different bases
    let dec = 98_222;
    let hex = 0xff;
    let oct = 0o77;
    let bin = 0b1111_0000;
    let byte = b'A';
    println!("{dec} {hex} {oct} {bin} {byte}");
}

fn ex013() {
    // Floating point
    let x = 2.0; // f64 by default
    let y: f32 = 3.0;
    println!("{} {}", x * 2.0, y / 2.0);
}

fn ex014() {
    // Arithmetic operators
    println!("{} {} {} {} {}", 5 + 3, 5 - 3, 5 * 3, 5 / 3, 5 % 3);
    println!("{}", 5.0 / 3.0); // float division
}

fn ex015() {
    // Booleans and logical operators
    let t = true;
    let f = false;
    println!("{} {} {}", t && f, t || f, !t);
}

fn ex016() {
    // char is 4 bytes and holds any Unicode scalar value
    let a = 'a';
    let heart = '♥';
    let crab = '🦀';
    println!("{a} {heart} {crab} {}", crab.len_utf8());
}

fn ex017() {
    // Tuples group different types; access with .0 .1
    let t: (i32, f64, &str) = (500, 6.4, "hi");
    println!("{} {} {}", t.0, t.1, t.2);
    let (x, y, z) = t; // destructuring
    println!("{x} {y} {z}");
}

fn ex018() {
    // Arrays: fixed length, same type, stored on the stack
    let a = [1, 2, 3, 4, 5];
    let zeros = [0; 5]; // [value; length]
    println!("{} {} {:?}", a[0], a.len(), zeros);
}

fn ex019() {
    // Explicit conversion with `as`
    let f = 3.99_f64;
    let i = f as i32; // truncates
    let big = 300_i32 as u8; // wraps: 300 % 256
    println!("{i} {big} {}", 65u8 as char);
}

fn ex020() {
    // The unit type () is "nothing"
    let unit = ();
    println!("{:?}", unit);
}

fn main() {
    ex011(); ex012(); ex013(); ex014(); ex015();
    ex016(); ex017(); ex018(); ex019(); ex020();
}
