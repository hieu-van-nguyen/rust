// Topic 24: Pattern matching in depth
// Run: cargo run --example t24_patterns

#[derive(Debug)]
struct Point { x: i32, y: i32 }

fn ex231() {
    // Destructure a struct
    let p = Point { x: 1, y: 2 };
    let Point { x, y } = p;
    println!("{x} {y}");
}

fn ex232() {
    // Rename fields and ignore the rest with ..
    let p = Point { x: 5, y: 9 };
    let Point { x: a, .. } = p;
    println!("{a}");
}

fn ex233() {
    // Match on struct fields with literals
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("on y axis at {y}"),
        Point { x, y: 0 } => println!("on x axis at {x}"),
        Point { x, y } => println!("{x},{y}"),
    }
}

fn ex234() {
    // Slice patterns
    let v = [1, 2, 3, 4, 5];
    match v {
        [first, .., last] => println!("{first} {last}"),
    }
    if let [a, b, rest @ ..] = &v[..] {
        println!("{a} {b} {:?}", rest);
    }
}

fn ex235() {
    // Match on slices of unknown length
    fn describe(s: &[i32]) -> &str {
        match s {
            [] => "empty",
            [_] => "one",
            [_, _] => "two",
            _ => "many",
        }
    }
    println!("{} {} {}", describe(&[]), describe(&[1]), describe(&[1, 2, 3]));
}

fn ex236() {
    // Nested enums
    enum Color { Rgb(u8, u8, u8), Named(&'static str) }
    enum Msg { Paint(Color), Quit }
    let m = Msg::Paint(Color::Rgb(1, 2, 3));
    match m {
        Msg::Paint(Color::Rgb(r, g, b)) => println!("{r} {g} {b}"),
        Msg::Paint(Color::Named(n)) => println!("{n}"),
        Msg::Quit => println!("quit"),
    }
    let _ = Msg::Quit;
    let _ = Color::Named("red");
}

fn ex237() {
    // Ignore parts with _ and ..
    let t = (1, 2, 3, 4);
    let (first, .., last) = t;
    let (_, second, ..) = t;
    println!("{first} {last} {second}");
}

fn ex238() {
    // ref and ref mut in patterns
    let mut pair = (String::from("a"), 1);
    let (ref mut s, n) = pair;
    s.push('!');
    println!("{} {}", pair.0, n);
}

fn ex239() {
    // Matching references and Option<&T>
    let v = vec![Some(1), None, Some(3)];
    for item in &v {
        match item {
            Some(n) if *n > 2 => println!("big {n}"),
            Some(n) => println!("small {n}"),
            None => println!("none"),
        }
    }
}

fn ex240() {
    // Or-patterns, chars, and tuple matching (fizzbuzz)
    for i in 1..=15 {
        let s = match (i % 3, i % 5) {
            (0, 0) => "FizzBuzz".to_string(),
            (0, _) => "Fizz".to_string(),
            (_, 0) => "Buzz".to_string(),
            _ => i.to_string(),
        };
        print!("{s} ");
    }
    println!();
    for c in ['a', 'Z', '5', '!'] {
        let kind = match c {
            'a'..='z' => "lower",
            'A'..='Z' => "upper",
            '0'..='9' => "digit",
            _ => "other",
        };
        print!("{kind} ");
    }
    println!();
}

fn main() {
    ex231(); ex232(); ex233(); ex234(); ex235();
    ex236(); ex237(); ex238(); ex239(); ex240();
}
