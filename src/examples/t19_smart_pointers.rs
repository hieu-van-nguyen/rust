// Topic 19: Box, Rc, Arc, Deref, Drop
// Run: cargo run --example t19_smart_pointers

use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;

fn ex181() {
    // Box<T> stores data on the heap
    let b = Box::new(5);
    println!("{} {}", b, *b + 1);
}

fn ex182() {
    // Recursive type needs Box
    #[derive(Debug)]
    #[allow(dead_code)]
    enum List { Cons(i32, Box<List>), Nil }
    use List::{Cons, Nil};
    let l = Cons(1, Box::new(Cons(2, Box::new(Nil))));
    println!("{:?}", l);
}

fn ex183() {
    // Binary tree with Option<Box<Node>>
    struct Node { val: i32, left: Option<Box<Node>>, right: Option<Box<Node>> }
    fn sum(n: &Option<Box<Node>>) -> i32 {
        match n {
            None => 0,
            Some(b) => b.val + sum(&b.left) + sum(&b.right),
        }
    }
    let tree = Some(Box::new(Node {
        val: 1,
        left: Some(Box::new(Node { val: 2, left: None, right: None })),
        right: Some(Box::new(Node { val: 3, left: None, right: None })),
    }));
    println!("{}", sum(&tree));
}

fn ex184() {
    // Rc<T>: shared ownership (single thread)
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("{} {} count={}", a, b, Rc::strong_count(&a));
}

fn ex185() {
    // Reference count drops with scope
    let a = Rc::new(1);
    println!("{}", Rc::strong_count(&a));
    {
        let _b = Rc::clone(&a);
        println!("{}", Rc::strong_count(&a));
    }
    println!("{}", Rc::strong_count(&a));
}

fn ex186() {
    // Arc<T>: thread-safe Rc
    let a = Arc::new(vec![1, 2, 3]);
    let b = Arc::clone(&a);
    let h = std::thread::spawn(move || b.iter().sum::<i32>());
    println!("{} {}", h.join().unwrap(), Arc::strong_count(&a));
}

fn ex187() {
    // Implement Deref for a custom smart pointer
    struct MyBox<T>(T);
    impl<T> Deref for MyBox<T> {
        type Target = T;
        fn deref(&self) -> &T { &self.0 }
    }
    let b = MyBox(String::from("deref"));
    println!("{} {}", *b, b.len()); // auto-deref for methods
}

fn ex188() {
    // Deref coercion: &MyBox<String> -> &String -> &str
    struct MyBox<T>(T);
    impl<T> Deref for MyBox<T> {
        type Target = T;
        fn deref(&self) -> &T { &self.0 }
    }
    fn hello(s: &str) { println!("Hello, {s}"); }
    hello(&MyBox(String::from("Rust")));
}

fn ex189() {
    // Drop: runs when a value goes out of scope
    struct Noisy(&'static str);
    impl Drop for Noisy {
        fn drop(&mut self) { println!("dropping {}", self.0); }
    }
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
    }
    println!("end of function");
}

fn ex190() {
    // Early drop with std::mem::drop; Box<dyn Trait>
    struct Noisy;
    impl Drop for Noisy { fn drop(&mut self) { println!("dropped early"); } }
    let n = Noisy;
    drop(n);
    println!("after drop");
    trait T { fn id(&self) -> i32; }
    struct A;
    impl T for A { fn id(&self) -> i32 { 7 } }
    let b: Box<dyn T> = Box::new(A);
    println!("{}", b.id());
}

fn main() {
    ex181(); ex182(); ex183(); ex184(); ex185();
    ex186(); ex187(); ex188(); ex189(); ex190();
}
