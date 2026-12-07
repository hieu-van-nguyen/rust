// Topic 14: Generics
// Run: cargo run --example t14_generics
#![allow(dead_code)] // fields are only shown via Debug

use std::fmt::{Debug, Display};

fn ex131() {
    // Generic function
    fn first<T>(v: &[T]) -> &T { &v[0] }
    println!("{} {}", first(&[1, 2]), first(&["a", "b"]));
}

fn ex132() {
    // Generic struct
    #[derive(Debug)]
    struct Pair<T> { a: T, b: T }
    let p = Pair { a: 1, b: 2 };
    let q = Pair { a: "x", b: "y" };
    println!("{:?} {:?}", p, q);
}

fn ex133() {
    // Generic struct with two type params
    #[derive(Debug)]
    struct Kv<K, V> { key: K, val: V }
    let kv = Kv { key: "age", val: 30 };
    println!("{:?}", kv);
}

fn ex134() {
    // impl block for generic struct
    struct Wrapper<T>(T);
    impl<T: Display> Wrapper<T> {
        fn show(&self) -> String { format!("[{}]", self.0) }
    }
    println!("{}", Wrapper(5).show());
}

fn ex135() {
    // impl only for a specific concrete type
    struct P<T> { x: T }
    impl P<f64> {
        fn dist(&self) -> f64 { self.x.abs() }
    }
    println!("{}", P { x: -2.5 }.dist());
}

fn ex136() {
    // Trait bounds with multiple traits
    fn show<T: Display + Debug>(t: T) { println!("{t} {t:?}"); }
    show("hi");
}

fn ex137() {
    // Generic enum (like Option)
    #[derive(Debug)]
    enum Maybe<T> { Just(T), Nothing }
    let a = Maybe::Just(3);
    let b: Maybe<i32> = Maybe::Nothing;
    println!("{:?} {:?}", a, b);
}

fn ex138() {
    // Generic trait with associated type
    trait Container {
        type Item;
        fn get(&self, i: usize) -> Option<&Self::Item>;
    }
    struct Bag(Vec<i32>);
    impl Container for Bag {
        type Item = i32;
        fn get(&self, i: usize) -> Option<&i32> { self.0.get(i) }
    }
    println!("{:?}", Bag(vec![7, 8]).get(1));
}

fn ex139() {
    // Const generics: array length as a parameter
    fn sum<const N: usize>(a: [i32; N]) -> i32 { a.iter().sum() }
    println!("{} {}", sum([1, 2, 3]), sum([10; 5]));
}

fn ex140() {
    // PhantomData: a type parameter with no stored value
    use std::marker::PhantomData;
    struct Typed<T> { id: u32, _m: PhantomData<T> }
    struct User;
    let t: Typed<User> = Typed { id: 1, _m: PhantomData };
    println!("{}", t.id);
    let _ = User;
}

fn main() {
    ex131(); ex132(); ex133(); ex134(); ex135();
    ex136(); ex137(); ex138(); ex139(); ex140();
}
