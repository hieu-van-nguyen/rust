// Topic 11: HashMap and HashSet
// Run: cargo run --example t11_hashmap

use std::collections::{HashMap, HashSet};

fn ex101() {
    // Create and insert
    let mut m = HashMap::new();
    m.insert("a", 1);
    m.insert("b", 2);
    println!("{}", m.len());
}

fn ex102() {
    // get returns Option<&V>
    let mut m = HashMap::new();
    m.insert("x", 10);
    println!("{:?} {:?}", m.get("x"), m.get("y"));
}

fn ex103() {
    // insert overwrites; returns the old value
    let mut m = HashMap::new();
    m.insert("k", 1);
    let old = m.insert("k", 2);
    println!("{:?} {:?}", old, m["k"]);
}

fn ex104() {
    // entry().or_insert only inserts if missing
    let mut m = HashMap::new();
    m.insert("k", 1);
    m.entry("k").or_insert(99);
    m.entry("z").or_insert(5);
    let mut keys: Vec<_> = m.iter().collect();
    keys.sort();
    println!("{:?}", keys);
}

fn ex105() {
    // Word count with entry
    let text = "the cat the dog the end";
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort();
    println!("{:?}", v);
}

fn ex106() {
    // remove, contains_key
    let mut m = HashMap::from([("a", 1), ("b", 2)]);
    println!("{:?} {}", m.remove("a"), m.contains_key("a"));
}

fn ex107() {
    // Iterating (order is arbitrary, so sort for stable output)
    let m = HashMap::from([(1, "one"), (2, "two"), (3, "three")]);
    let mut keys: Vec<_> = m.keys().copied().collect();
    keys.sort();
    for k in keys { println!("{k} -> {}", m[&k]); }
}

fn ex108() {
    // Build a map from two iterators
    let names = ["a", "b", "c"];
    let nums = [1, 2, 3];
    let m: HashMap<_, _> = names.iter().zip(nums.iter()).collect();
    println!("{}", m[&"b"]);
}

fn ex109() {
    // HashSet: unique values
    let mut s = HashSet::new();
    s.insert(1);
    s.insert(2);
    let dup = s.insert(1);
    println!("{} {} {}", s.len(), dup, s.contains(&2));
}

fn ex110() {
    // Set operations
    let a: HashSet<i32> = [1, 2, 3].into();
    let b: HashSet<i32> = [2, 3, 4].into();
    let mut i: Vec<_> = a.intersection(&b).copied().collect();
    let mut u: Vec<_> = a.union(&b).copied().collect();
    let mut d: Vec<_> = a.difference(&b).copied().collect();
    i.sort(); u.sort(); d.sort();
    println!("{:?} {:?} {:?}", i, u, d);
}

fn main() {
    ex101(); ex102(); ex103(); ex104(); ex105();
    ex106(); ex107(); ex108(); ex109(); ex110();
}
