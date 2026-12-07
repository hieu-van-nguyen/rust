// Topic 9: Strings
// Run: cargo run --example t09_strings

fn ex081() {
    // &str vs String
    let literal: &str = "hello";
    let owned: String = String::from("hello");
    let also: String = "hello".to_string();
    println!("{} {} {}", literal, owned, also);
}

fn ex082() {
    // push and push_str
    let mut s = String::new();
    s.push('R');
    s.push_str("ust");
    println!("{s}");
}

fn ex083() {
    // Concatenation with + and format!
    let a = String::from("Hello, ");
    let b = String::from("world");
    let c = a + &b; // a is moved
    let d = format!("{c}!{}", 1);
    println!("{d}");
}

fn ex084() {
    // len (bytes), is_empty, chars().count()
    let s = "héllo";
    println!("{} {} {}", s.len(), s.chars().count(), s.is_empty());
}

fn ex085() {
    // Iterating chars and bytes
    let s = "abc";
    for c in s.chars() { print!("{c} "); }
    for b in s.bytes() { print!("{b} "); }
    println!();
}

fn ex086() {
    // Case conversion and trim
    let s = "  Rust Lang  ";
    println!("[{}] [{}] [{}]", s.trim(), s.to_uppercase(), s.to_lowercase());
}

fn ex087() {
    // contains, starts_with, ends_with, find
    let s = "hello world";
    println!("{} {} {} {:?}", s.contains("lo w"), s.starts_with("he"), s.ends_with("x"), s.find("world"));
}

fn ex088() {
    // replace, split, join
    let s = "a,b,c";
    println!("{}", s.replace(",", "-"));
    let parts: Vec<&str> = s.split(',').collect();
    println!("{:?} {}", parts, parts.join("+"));
}

fn ex089() {
    // split_whitespace, lines
    let text = "one two  three\nfour";
    println!("{:?}", text.split_whitespace().collect::<Vec<_>>());
    for (i, line) in text.lines().enumerate() { println!("{i}: {line}"); }
}

fn ex090() {
    // Parsing, reversing, repeat, char methods
    let n: i32 = "123".parse().unwrap();
    let rev: String = "stressed".chars().rev().collect();
    println!("{n} {rev} {}", "ab".repeat(3));
    println!("{} {} {:?}", 'a'.is_alphabetic(), '9'.is_ascii_digit(), '7'.to_digit(10));
}

fn main() {
    ex081(); ex082(); ex083(); ex084(); ex085();
    ex086(); ex087(); ex088(); ex089(); ex090();
}
