// Topic 18: Iterators advanced - custom iterators, collect targets, partition, etc.
// Run: cargo run --example t18_iterators_adv

use std::collections::{HashMap, HashSet};

fn ex171() {
    // Implement Iterator for your own type
    struct Counter { n: u32 }
    impl Iterator for Counter {
        type Item = u32;
        fn next(&mut self) -> Option<u32> {
            if self.n < 5 { self.n += 1; Some(self.n) } else { None }
        }
    }
    println!("{:?}", Counter { n: 0 }.collect::<Vec<_>>());
}

fn ex172() {
    // Custom iterators get all adapters for free
    struct Fib { a: u64, b: u64 }
    impl Iterator for Fib {
        type Item = u64;
        fn next(&mut self) -> Option<u64> {
            let r = self.a;
            self.a = self.b;
            self.b += r;
            Some(r)
        }
    }
    let v: Vec<_> = Fib { a: 0, b: 1 }.take(10).collect();
    println!("{:?}", v);
}

fn ex173() {
    // collect into different collections
    let set: HashSet<_> = [1, 2, 2, 3].into_iter().collect();
    let s: String = vec!['a', 'b'].into_iter().collect();
    let m: HashMap<_, _> = [("a", 1)].into_iter().collect();
    println!("{} {} {:?}", set.len(), s, m);
}

fn ex174() {
    // collect Results: stops at first error
    let ok: Result<Vec<i32>, _> = ["1", "2"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{:?} {}", ok, bad.is_err());
}

fn ex175() {
    // collect Options
    let all: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
    let none: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    println!("{:?} {:?}", all, none);
}

fn ex176() {
    // partition and unzip
    let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);
    println!("{:?} {:?}", even, odd);
    let (a, b): (Vec<i32>, Vec<char>) = [(1, 'a'), (2, 'b')].into_iter().unzip();
    println!("{:?} {:?}", a, b);
}

fn ex177() {
    // into_iter vs iter vs iter_mut
    let mut v = vec![1, 2, 3];
    v.iter_mut().for_each(|x| *x += 1);
    let borrowed: i32 = v.iter().sum();
    let owned: Vec<i32> = v.into_iter().map(|x| x * 10).collect();
    println!("{borrowed} {:?}", owned);
}

fn ex178() {
    // windows/scan/cumulative sum
    let running: Vec<i32> = [1, 2, 3, 4].iter().scan(0, |acc, &x| { *acc += x; Some(*acc) }).collect();
    println!("{:?}", running);
    let diffs: Vec<i32> = [1, 4, 9].windows(2).map(|w| w[1] - w[0]).collect();
    println!("{:?}", diffs);
}

fn ex179() {
    // Lazy evaluation: nothing runs until consumed
    let it = (1..4).map(|x| { println!("mapping {x}"); x * 2 });
    println!("created");
    let v: Vec<_> = it.collect();
    println!("{:?}", v);
}

fn ex180() {
    // sort_by with floats, dedup_by_key, last, nth, cycle, repeat, once, successors
    let mut f = vec![2.5, -1.0, 9.1];
    f.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{:?}", f);
    println!("{:?} {:?}", (1..5).last(), (1..5).nth(2));
    println!("{:?}", [1, 2].iter().cycle().take(5).collect::<Vec<_>>());
    println!("{:?}", std::iter::repeat("ab").take(2).collect::<String>());
    println!("{:?}", std::iter::successors(Some(1), |&x| if x < 50 { Some(x * 3) } else { None }).collect::<Vec<_>>());
}

fn main() {
    ex171(); ex172(); ex173(); ex174(); ex175();
    ex176(); ex177(); ex178(); ex179(); ex180();
}
