// Topic 10: Vec
// Run: cargo run --example t10_vec

fn ex091() {
    // Creating vectors
    let a: Vec<i32> = Vec::new();
    let b = vec![1, 2, 3];
    let c = vec![0; 4];
    println!("{:?} {:?} {:?}", a, b, c);
}

fn ex092() {
    // push, pop
    let mut v = vec![1, 2];
    v.push(3);
    let last = v.pop();
    println!("{:?} {:?}", v, last);
}

fn ex093() {
    // Indexing vs get()
    let v = vec![10, 20, 30];
    println!("{} {:?} {:?}", v[0], v.get(2), v.get(10));
}

fn ex094() {
    // Iterate by reference, by mutable reference, by value
    let mut v = vec![1, 2, 3];
    for x in &v { print!("{x} "); }
    for x in &mut v { *x *= 10; }
    println!("{:?}", v);
    for x in v { print!("{x} "); } // v moved
    println!();
}

fn ex095() {
    // insert, remove, len, clear
    let mut v = vec![1, 2, 4];
    v.insert(2, 3);
    let removed = v.remove(0);
    println!("{:?} removed={} len={}", v, removed, v.len());
    v.clear();
    println!("{}", v.is_empty());
}

fn ex096() {
    // sort, reverse, dedup
    let mut v = vec![3, 1, 2, 3, 1];
    v.sort();
    v.dedup();
    println!("{:?}", v);
    v.reverse();
    println!("{:?}", v);
}

fn ex097() {
    // contains, first, last, iter().position
    let v = vec![5, 6, 7];
    println!("{} {:?} {:?} {:?}", v.contains(&6), v.first(), v.last(), v.iter().position(|&x| x == 7));
}

fn ex098() {
    // extend, append, concat
    let mut a = vec![1, 2];
    a.extend([3, 4]);
    let mut b = vec![5];
    a.append(&mut b);
    println!("{:?} {:?}", a, b);
    println!("{:?}", [vec![1], vec![2, 3]].concat());
}

fn ex099() {
    // Slices, windows, chunks
    let v = vec![1, 2, 3, 4, 5];
    println!("{:?}", &v[1..3]);
    for w in v.windows(2) { print!("{:?} ", w); }
    println!();
    for c in v.chunks(2) { print!("{:?} ", c); }
    println!();
}

fn ex100() {
    // Vec of different types via an enum; retain, drain
    #[derive(Debug)]
    #[allow(dead_code)]
    enum Cell { Int(i32), Text(String) }
    let row = vec![Cell::Int(3), Cell::Text("hi".into())];
    println!("{:?}", row);
    let mut v = vec![1, 2, 3, 4, 5, 6];
    v.retain(|x| x % 2 == 0);
    println!("{:?}", v);
    let drained: Vec<i32> = v.drain(..2).collect();
    println!("{:?} {:?}", drained, v);
}

fn main() {
    ex091(); ex092(); ex093(); ex094(); ex095();
    ex096(); ex097(); ex098(); ex099(); ex100();
}
