// Topic 26: Numbers, math, and conversions
// Run: cargo run --example t26_numbers

use std::convert::TryFrom;

fn ex251() {
    // Overflow-safe arithmetic: checked, wrapping, saturating
    let x: u8 = 250;
    println!("{:?} {:?}", x.checked_add(5), x.checked_add(10));
    println!("{} {}", x.wrapping_add(10), x.saturating_add(10));
}

fn ex252() {
    // overflowing_add returns (value, did_overflow)
    println!("{:?}", 255u8.overflowing_add(1));
}

fn ex253() {
    // pow, abs, signum
    println!("{} {} {}", 2i32.pow(10), (-7i32).abs(), (-7i32).signum());
}

fn ex254() {
    // Float math
    let x = 2.0_f64;
    println!("{:.4} {:.4} {:.4}", x.sqrt(), x.powi(3), x.powf(0.5));
    println!("{} {} {} {}", 2.7_f64.floor(), 2.2_f64.ceil(), 2.5_f64.round(), 2.9_f64.trunc());
}

fn ex255() {
    // Constants and trig
    use std::f64::consts::PI;
    println!("{:.4} {:.4} {:.4}", PI, (PI / 2.0).sin(), (0.0_f64).cos());
}

fn ex256() {
    // min, max, clamp
    println!("{} {} {}", 3.min(8), 3.max(8), 15.clamp(0, 10));
    println!("{}", 1.5_f64.max(0.5));
}

fn ex257() {
    // Integer division, remainder, and rem_euclid for negatives
    println!("{} {} {}", -7 / 2, -7 % 2, (-7_i32).rem_euclid(2));
    println!("{}", 7_i32.div_euclid(2));
}

fn ex258() {
    // Parse numbers from text
    println!("{:?} {:?} {:?}", "42".parse::<i32>(), "3.5".parse::<f64>(), "x".parse::<i32>().is_err());
    println!("{:?}", i64::from_str_radix("ff", 16));
}

fn ex259() {
    // Safe conversions: From (lossless) and TryFrom (may fail)
    let a: i64 = i64::from(7i32);
    let b = u8::try_from(300i32);
    let c = u8::try_from(200i32);
    println!("{a} {:?} {:?}", b.is_err(), c);
}

fn ex260() {
    // NaN, infinity, and float comparison
    let nan = f64::NAN;
    #[allow(clippy::eq_op)]
    let same = nan == nan; // NaN is never equal to itself
    println!("{} {}", same, nan.is_nan());
    println!("{} {}", 1.0 / 0.0, (0.1 + 0.2 - 0.3_f64).abs() < f64::EPSILON);
    println!("{} {}", u32::MAX.count_ones(), 8u32.trailing_zeros());
}

fn main() {
    ex251(); ex252(); ex253(); ex254(); ex255();
    ex256(); ex257(); ex258(); ex259(); ex260();
}
