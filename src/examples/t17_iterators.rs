// Topic 17: Iterators (basics and adapters)
// Run: cargo run --example t17_iterators

fn ex161() {
    // iter() yields references; next() steps manually
    let v = vec![1, 2, 3];
    let mut it = v.iter();
    println!("{:?} {:?} {:?} {:?}", it.next(), it.next(), it.next(), it.next());
}

fn ex162() {
    // map + collect
    let v: Vec<i32> = vec![1, 2, 3].iter().map(|x| x * 2).collect();
    println!("{:?}", v);
}

fn ex163() {
    // filter
    let evens: Vec<_> = (1..=10).filter(|n| n % 2 == 0).collect();
    println!("{:?}", evens);
}

fn ex164() {
    // sum, product, count
    let s: i32 = (1..=5).sum();
    let p: i32 = (1..=5).product();
    println!("{s} {p} {}", (1..10).count());
}

fn ex165() {
    // min, max, min_by_key, max_by
    let v = [3, 9, 2];
    println!("{:?} {:?}", v.iter().min(), v.iter().max());
    let words = ["aa", "b", "cccc"];
    println!("{:?}", words.iter().max_by_key(|w| w.len()));
}

fn ex166() {
    // fold: accumulate a value
    let total = [1, 2, 3, 4].iter().fold(0, |acc, x| acc + x);
    let s = ["a", "b", "c"].iter().fold(String::new(), |acc, x| acc + x);
    println!("{total} {s}");
}

fn ex167() {
    // zip, enumerate, rev
    let a = [1, 2, 3];
    let b = ["x", "y", "z"];
    for (n, s) in a.iter().zip(b.iter()) { print!("{n}{s} "); }
    println!();
    for (i, n) in a.iter().enumerate().rev() { print!("{i}:{n} "); }
    println!();
}

fn ex168() {
    // take, skip, step_by, chain
    println!("{:?}", (1..10).skip(2).take(3).collect::<Vec<_>>());
    println!("{:?}", (0..10).step_by(3).collect::<Vec<_>>());
    println!("{:?}", (1..3).chain(7..9).collect::<Vec<_>>());
}

fn ex169() {
    // any, all, find, position
    let v = [1, 3, 5, 6];
    println!("{} {}", v.iter().any(|x| x % 2 == 0), v.iter().all(|x| *x > 0));
    println!("{:?} {:?}", v.iter().find(|x| **x > 3), v.iter().position(|x| *x == 5));
}

fn ex170() {
    // flat_map, filter_map, take_while, skip_while, peekable
    let nested = vec![vec![1, 2], vec![3]];
    println!("{:?}", nested.iter().flatten().collect::<Vec<_>>());
    println!("{:?}", ["1", "x", "3"].iter().filter_map(|s| s.parse::<i32>().ok()).collect::<Vec<_>>());
    println!("{:?}", (1..10).take_while(|n| n * n < 30).collect::<Vec<_>>());
    println!("{:?}", "ab".chars().flat_map(|c| [c, c]).collect::<String>());
    let mut p = [1, 2].iter().peekable();
    println!("{:?}", p.peek());
    println!("{:?}", p.next());
}

fn main() {
    ex161(); ex162(); ex163(); ex164(); ex165();
    ex166(); ex167(); ex168(); ex169(); ex170();
}
