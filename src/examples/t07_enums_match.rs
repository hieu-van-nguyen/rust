// Topic 7: Enums and pattern matching
// Run: cargo run --example t07_enums_match

#[derive(Debug)]
enum Direction { North, South, East, West }

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Point,
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rect { w, h } => w * h,
            Shape::Point => 0.0,
        }
    }
}

fn ex061() {
    // Simple enum
    let d = Direction::North;
    println!("{:?}", d);
}

fn ex062() {
    // match on an enum (must be exhaustive)
    let d = Direction::East;
    let s = match d {
        Direction::North => "up",
        Direction::South => "down",
        Direction::East => "right",
        Direction::West => "left",
    };
    println!("{s}");
}

fn ex063() {
    // Enums carrying data
    let shapes = [Shape::Circle(1.0), Shape::Rect { w: 2.0, h: 3.0 }, Shape::Point];
    for s in &shapes {
        println!("{:?} -> {:.2}", s, s.area());
    }
}

fn ex064() {
    // match on integers with ranges and `_`
    let n = 42;
    match n {
        0 => println!("zero"),
        1..=9 => println!("single digit"),
        10 | 20 | 30 => println!("round"),
        _ => println!("other"),
    }
}

fn ex065() {
    // Match guards
    let n = -4;
    match n {
        x if x < 0 => println!("negative"),
        x if x % 2 == 0 => println!("even"),
        _ => println!("odd"),
    }
}

fn ex066() {
    // Binding with @
    let age = 15;
    match age {
        a @ 0..=12 => println!("child {a}"),
        a @ 13..=19 => println!("teen {a}"),
        a => println!("adult {a}"),
    }
}

fn ex067() {
    // `if let` for a single pattern
    let opt = Some(3);
    if let Some(v) = opt {
        println!("got {v}");
    }
}

fn ex068() {
    // `let else` for early exit
    fn parse(s: &str) -> i32 {
        let Ok(n) = s.parse::<i32>() else { return -1; };
        n
    }
    println!("{} {}", parse("12"), parse("x"));
}

fn ex069() {
    // `while let`
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
}

fn ex070() {
    // `matches!` macro; destructuring tuples and structs
    let d = Direction::South;
    println!("{}", matches!(d, Direction::South | Direction::North));
    match (1, -1) {
        (0, y) => println!("on y axis {y}"),
        (x, 0) => println!("on x axis {x}"),
        (x, y) => println!("at {x},{y}"),
    }
    let _ = Direction::West;
}

fn main() {
    ex061(); ex062(); ex063(); ex064(); ex065();
    ex066(); ex067(); ex068(); ex069(); ex070();
}
