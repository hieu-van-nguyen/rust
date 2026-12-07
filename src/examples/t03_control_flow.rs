// Topic 3: Control flow
// Run: cargo run --example t03_control_flow

fn ex021() {
    // if / else if / else
    let n = 7;
    if n < 5 {
        println!("small");
    } else if n < 10 {
        println!("medium");
    } else {
        println!("large");
    }
}

fn ex022() {
    // `if` is an expression
    let n = 3;
    let label = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {label}");
}

fn ex023() {
    // loop + break (with a value)
    let mut i = 0;
    let result = loop {
        i += 1;
        if i == 5 {
            break i * 10;
        }
    };
    println!("result = {result}");
}

fn ex024() {
    // while loop
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff!");
}

fn ex025() {
    // for over a range (exclusive end)
    for i in 0..3 {
        print!("{i} ");
    }
    println!();
}

fn ex026() {
    // inclusive range and rev()
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!();
}

fn ex027() {
    // for over an array/collection
    let fruits = ["apple", "banana", "cherry"];
    for f in fruits {
        println!("{f}");
    }
}

fn ex028() {
    // enumerate gives (index, value)
    for (i, c) in "abc".chars().enumerate() {
        println!("{i}: {c}");
    }
}

fn ex029() {
    // continue and break
    for i in 1..10 {
        if i % 2 == 0 { continue; }
        if i > 7 { break; }
        print!("{i} ");
    }
    println!();
}

fn ex030() {
    // Labeled loops: break an outer loop
    'outer: for i in 0..5 {
        for j in 0..5 {
            if i * j == 6 {
                println!("found {i}*{j}");
                break 'outer;
            }
        }
    }
}

fn main() {
    ex021(); ex022(); ex023(); ex024(); ex025();
    ex026(); ex027(); ex028(); ex029(); ex030();
}
