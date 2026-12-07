// Topic 5: Ownership, borrowing, slices
// Run: cargo run --example t05_ownership

fn ex041() {
    // Move: ownership transfers; the old variable is invalid
    let s1 = String::from("hi");
    let s2 = s1;
    // println!("{s1}"); // ERROR: borrow of moved value
    println!("{s2}");
}

fn ex042() {
    // clone() makes a deep copy
    let s1 = String::from("hi");
    let s2 = s1.clone();
    println!("{s1} {s2}");
}

fn ex043() {
    // Copy types (integers, bool, char...) are copied, not moved
    let a = 5;
    let b = a;
    println!("{a} {b}");
}

fn ex044() {
    // Passing a value to a function moves it
    fn take(s: String) { println!("took {s}"); }
    let s = String::from("data");
    take(s);
    // println!("{s}"); // ERROR: value moved
}

fn ex045() {
    // Returning ownership back
    fn give() -> String { String::from("gift") }
    fn pass(s: String) -> String { s }
    let s = pass(give());
    println!("{s}");
}

fn ex046() {
    // Immutable borrow with &
    fn len(s: &String) -> usize { s.len() }
    let s = String::from("hello");
    println!("{} {}", len(&s), s); // s still usable
}

fn ex047() {
    // Mutable borrow with &mut
    fn append(s: &mut String) { s.push_str(" world"); }
    let mut s = String::from("hello");
    append(&mut s);
    println!("{s}");
}

fn ex048() {
    // Only one &mut at a time (or many & but not both)
    let mut s = String::from("x");
    let r1 = &mut s;
    r1.push('1');
    let r2 = &mut s; // OK: r1 is no longer used
    r2.push('2');
    println!("{s}");
}

fn ex049() {
    // String slices
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..];
    println!("{hello}|{world}");
}

fn ex050() {
    // Array slices
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..4];
    println!("{:?} len={}", slice, slice.len());
}

fn main() {
    ex041(); ex042(); ex043(); ex044(); ex045();
    ex046(); ex047(); ex048(); ex049(); ex050();
}
