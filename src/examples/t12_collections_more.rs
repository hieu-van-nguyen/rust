// Topic 12: Other collections (BTreeMap, VecDeque, BinaryHeap, etc.)
// Run: cargo run --example t12_collections_more

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

fn ex111() {
    // BTreeMap keeps keys sorted
    let mut m = BTreeMap::new();
    m.insert(3, "c");
    m.insert(1, "a");
    m.insert(2, "b");
    println!("{:?}", m);
}

fn ex112() {
    // BTreeMap range queries
    let m: BTreeMap<i32, &str> = [(1, "a"), (5, "e"), (9, "i")].into();
    for (k, v) in m.range(2..=9) { print!("{k}:{v} "); }
    println!();
}

fn ex113() {
    // first/last entries
    let m: BTreeMap<i32, &str> = [(1, "a"), (5, "e")].into();
    println!("{:?} {:?}", m.first_key_value(), m.last_key_value());
}

fn ex114() {
    // BTreeSet sorted unique values
    let s: BTreeSet<_> = [5, 1, 3, 1].into_iter().collect();
    println!("{:?}", s);
}

fn ex115() {
    // VecDeque as a queue
    let mut q = VecDeque::new();
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    let front = q.pop_front();
    println!("{:?} {:?}", q, front);
}

fn ex116() {
    // VecDeque as a ring: rotate
    let mut q: VecDeque<_> = (1..=5).collect();
    q.rotate_left(2);
    println!("{:?}", q);
}

fn ex117() {
    // BinaryHeap is a max-heap
    let mut h = BinaryHeap::new();
    h.push(3);
    h.push(9);
    h.push(1);
    println!("{:?} {:?}", h.pop(), h.peek());
}

fn ex118() {
    // Min-heap with Reverse
    let mut h = BinaryHeap::new();
    for n in [5, 2, 8] { h.push(Reverse(n)); }
    let Reverse(smallest) = h.pop().unwrap();
    println!("{smallest}");
}

fn ex119() {
    // into_sorted_vec
    let h: BinaryHeap<_> = [4, 1, 7].into_iter().collect();
    println!("{:?}", h.into_sorted_vec());
}

fn ex120() {
    // Fixed-size array of arrays (2D grid) and Vec<Vec<T>>
    let grid = [[1, 2, 3], [4, 5, 6]];
    println!("{}", grid[1][2]);
    let mut v = vec![vec![0; 3]; 2];
    v[0][1] = 7;
    println!("{:?}", v);
}

fn main() {
    ex111(); ex112(); ex113(); ex114(); ex115();
    ex116(); ex117(); ex118(); ex119(); ex120();
}
