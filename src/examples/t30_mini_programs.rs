// Topic 30: Mini programs that combine everything
// Run: cargo run --example t30_mini_programs
#![allow(dead_code)] // fields are only shown via Debug

use std::collections::HashMap;

fn ex291() {
    // Temperature conversion table
    for c in (-10..=30).step_by(10) {
        println!("{c:>4}C = {:>5.1}F", c as f64 * 9.0 / 5.0 + 32.0);
    }
}

fn ex292() {
    // Stack-based balanced parentheses checker
    fn balanced(s: &str) -> bool {
        let mut st = Vec::new();
        for c in s.chars() {
            match c {
                '(' | '[' | '{' => st.push(c),
                ')' => if st.pop() != Some('(') { return false },
                ']' => if st.pop() != Some('[') { return false },
                '}' => if st.pop() != Some('{') { return false },
                _ => {}
            }
        }
        st.is_empty()
    }
    println!("{} {} {}", balanced("{[()]}"), balanced("(]"), balanced("(("));
}

fn ex293() {
    // Caesar cipher
    fn caesar(s: &str, k: u8) -> String {
        s.chars().map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + k) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + k) % 26 + b'A') as char,
            _ => c,
        }).collect()
    }
    let enc = caesar("Hello, World!", 3);
    println!("{enc} -> {}", caesar(&enc, 23));
}

fn ex294() {
    // Roman numerals
    fn roman(mut n: u32) -> String {
        let table = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"),
                     (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
        let mut out = String::new();
        for (v, s) in table { while n >= v { out.push_str(s); n -= v; } }
        out
    }
    println!("{} {} {}", roman(4), roman(1994), roman(2026));
}

fn ex295() {
    // Reverse Polish notation calculator
    fn rpn(expr: &str) -> Result<f64, String> {
        let mut st: Vec<f64> = Vec::new();
        for tok in expr.split_whitespace() {
            if let Ok(n) = tok.parse::<f64>() { st.push(n); continue; }
            let (b, a) = (st.pop().ok_or("stack empty")?, st.pop().ok_or("stack empty")?);
            st.push(match tok {
                "+" => a + b, "-" => a - b, "*" => a * b, "/" => a / b,
                _ => return Err(format!("bad token {tok}")),
            });
        }
        st.pop().ok_or("empty".to_string())
    }
    println!("{:?} {:?}", rpn("3 4 + 2 *"), rpn("1 +"));
}

fn ex296() {
    // Bank account with Result-based errors
    #[derive(Debug)]
    enum TxError { Insufficient { need: u64, have: u64 } }
    struct Account { balance: u64 }
    impl Account {
        fn withdraw(&mut self, n: u64) -> Result<u64, TxError> {
            if n > self.balance { return Err(TxError::Insufficient { need: n, have: self.balance }); }
            self.balance -= n;
            Ok(self.balance)
        }
    }
    let mut a = Account { balance: 100 };
    println!("{:?}", a.withdraw(30));
    println!("{:?}", a.withdraw(100));
}

fn ex297() {
    // Todo list with a HashMap and enum status
    #[derive(Debug, PartialEq)]
    enum Status { Todo, Done }
    let mut tasks: HashMap<&str, Status> = HashMap::new();
    tasks.insert("write code", Status::Todo);
    tasks.insert("test code", Status::Todo);
    tasks.insert("write code", Status::Done);
    let mut done: Vec<_> = tasks.iter().filter(|(_, s)| **s == Status::Done).map(|(k, _)| *k).collect();
    done.sort();
    println!("{:?}", done);
}

fn ex298() {
    // Word frequency, top-N, sorted by count then word
    let text = "the quick brown fox jumps over the lazy dog the fox";
    let mut freq: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() { *freq.entry(w).or_default() += 1; }
    let mut pairs: Vec<_> = freq.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (w, c) in pairs.iter().take(3) { println!("{w}: {c}"); }
}

fn ex299() {
    // Tic-tac-toe winner check
    fn winner(b: &[[char; 3]; 3]) -> Option<char> {
        let lines = [
            [(0, 0), (0, 1), (0, 2)], [(1, 0), (1, 1), (1, 2)], [(2, 0), (2, 1), (2, 2)],
            [(0, 0), (1, 0), (2, 0)], [(0, 1), (1, 1), (2, 1)], [(0, 2), (1, 2), (2, 2)],
            [(0, 0), (1, 1), (2, 2)], [(0, 2), (1, 1), (2, 0)],
        ];
        for l in lines {
            let [a, b2, c] = l.map(|(r, c)| b[r][c]);
            if a != ' ' && a == b2 && b2 == c { return Some(a); }
        }
        None
    }
    let board = [['X', 'O', 'O'], [' ', 'X', ' '], ['O', ' ', 'X']];
    println!("{:?}", winner(&board));
}

fn ex300() {
    // Simple generic Stack<T> + a trait for summarizing, tying it all together
    trait Summary { fn summary(&self) -> String; }
    struct Stack<T> { items: Vec<T> }
    impl<T> Stack<T> {
        fn new() -> Self { Stack { items: Vec::new() } }
        fn push(&mut self, t: T) -> &mut Self { self.items.push(t); self }
        fn pop(&mut self) -> Option<T> { self.items.pop() }
        fn peek(&self) -> Option<&T> { self.items.last() }
    }
    impl<T: std::fmt::Debug> Summary for Stack<T> {
        fn summary(&self) -> String { format!("Stack({} items, top={:?})", self.items.len(), self.peek()) }
    }
    let mut s = Stack::new();
    s.push(1).push(2).push(3);
    println!("{}", s.summary());
    println!("{:?} {}", s.pop(), s.summary());
    println!("Congratulations, you finished 300 examples!");
}

fn main() {
    ex291(); ex292(); ex293(); ex294(); ex295();
    ex296(); ex297(); ex298(); ex299(); ex300();
}
