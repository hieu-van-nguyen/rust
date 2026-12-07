// Topic 28: Classic algorithms
// Run: cargo run --example t28_algorithms

fn ex271() {
    // Fibonacci (iterative)
    fn fib(n: u32) -> u64 {
        let (mut a, mut b) = (0u64, 1u64);
        for _ in 0..n { (a, b) = (b, a + b); }
        a
    }
    println!("{:?}", (0..10).map(fib).collect::<Vec<_>>());
}

fn ex272() {
    // Primality test and sieve
    fn is_prime(n: u32) -> bool {
        n >= 2 && (2..).take_while(|i| i * i <= n).all(|i| n % i != 0)
    }
    println!("{:?}", (1..30).filter(|&n| is_prime(n)).collect::<Vec<_>>());
}

fn ex273() {
    // Sieve of Eratosthenes
    let n = 30;
    let mut sieve = vec![true; n + 1];
    sieve[0] = false;
    sieve[1] = false;
    let mut i = 2;
    while i * i <= n {
        if sieve[i] {
            let mut j = i * i;
            while j <= n { sieve[j] = false; j += i; }
        }
        i += 1;
    }
    let primes: Vec<_> = sieve.iter().enumerate().filter(|(_, p)| **p).map(|(i, _)| i).collect();
    println!("{:?}", primes);
}

fn ex274() {
    // GCD (Euclid) and LCM
    fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }
    fn lcm(a: u64, b: u64) -> u64 { a / gcd(a, b) * b }
    println!("{} {}", gcd(48, 18), lcm(4, 6));
}

fn ex275() {
    // Binary search
    fn bsearch(v: &[i32], target: i32) -> Option<usize> {
        let (mut lo, mut hi) = (0, v.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if v[mid] == target { return Some(mid); }
            if v[mid] < target { lo = mid + 1 } else { hi = mid }
        }
        None
    }
    let v = [1, 3, 5, 7, 9];
    println!("{:?} {:?}", bsearch(&v, 7), bsearch(&v, 4));
    println!("{:?}", v.binary_search(&5));
}

fn ex276() {
    // Bubble sort
    fn bubble(v: &mut [i32]) {
        for i in 0..v.len() {
            for j in 0..v.len() - 1 - i {
                if v[j] > v[j + 1] { v.swap(j, j + 1); }
            }
        }
    }
    let mut v = [5, 2, 9, 1, 3];
    bubble(&mut v);
    println!("{:?}", v);
}

fn ex277() {
    // Quicksort (functional style)
    fn qs(v: Vec<i32>) -> Vec<i32> {
        if v.len() <= 1 { return v; }
        let pivot = v[0];
        let less: Vec<_> = v[1..].iter().copied().filter(|&x| x < pivot).collect();
        let more: Vec<_> = v[1..].iter().copied().filter(|&x| x >= pivot).collect();
        let mut out = qs(less);
        out.push(pivot);
        out.extend(qs(more));
        out
    }
    println!("{:?}", qs(vec![3, 6, 1, 8, 2, 9, 2]));
}

fn ex278() {
    // Merge sort
    fn merge_sort(v: &[i32]) -> Vec<i32> {
        if v.len() <= 1 { return v.to_vec(); }
        let (l, r) = v.split_at(v.len() / 2);
        let (l, r) = (merge_sort(l), merge_sort(r));
        let (mut i, mut j, mut out) = (0, 0, Vec::new());
        while i < l.len() && j < r.len() {
            if l[i] <= r[j] { out.push(l[i]); i += 1 } else { out.push(r[j]); j += 1 }
        }
        out.extend_from_slice(&l[i..]);
        out.extend_from_slice(&r[j..]);
        out
    }
    println!("{:?}", merge_sort(&[5, 1, 4, 2, 3]));
}

fn ex279() {
    // Palindrome and anagram checks
    fn is_pal(s: &str) -> bool {
        let c: Vec<char> = s.chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
        c.iter().eq(c.iter().rev())
    }
    fn anagram(a: &str, b: &str) -> bool {
        let mut x: Vec<char> = a.chars().collect();
        let mut y: Vec<char> = b.chars().collect();
        x.sort_unstable();
        y.sort_unstable();
        x == y
    }
    println!("{} {}", is_pal("A man, a plan, a canal: Panama"), anagram("listen", "silent"));
}

fn ex280() {
    // Matrix multiply, number to binary, collatz
    let a = [[1, 2], [3, 4]];
    let b = [[5, 6], [7, 8]];
    let mut c = [[0; 2]; 2];
    for i in 0..2 { for j in 0..2 { for k in 0..2 { c[i][j] += a[i][k] * b[k][j]; } } }
    println!("{:?}", c);
    println!("{:b}", 37);
    let mut n = 6u32;
    let mut steps = 0;
    while n != 1 { n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 }; steps += 1; }
    println!("collatz steps {steps}");
}

fn main() {
    ex271(); ex272(); ex273(); ex274(); ex275();
    ex276(); ex277(); ex278(); ex279(); ex280();
}
