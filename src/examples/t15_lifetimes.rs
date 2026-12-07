// Topic 15: Lifetimes
// Run: cargo run --example t15_lifetimes

fn ex141() {
    // Lifetimes ensure references don't outlive their data
    let r;
    {
        let x = 5;
        r = x; // copying is fine; `r = &x` would fail: `x` does not live long enough
    }
    println!("{r}");
}

fn ex142() {
    // Explicit lifetime annotation on a function
    fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
        if a.len() >= b.len() { a } else { b }
    }
    println!("{}", longest("hello", "hi"));
}

fn ex143() {
    // Different lifetimes for different params
    fn first<'a, 'b>(a: &'a str, _b: &'b str) -> &'a str { a }
    println!("{}", first("x", "y"));
}

fn ex144() {
    // Struct holding a reference
    struct Excerpt<'a> { part: &'a str }
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().unwrap();
    let e = Excerpt { part: first };
    println!("{}", e.part);
}

fn ex145() {
    // Methods on a struct with lifetimes
    struct Holder<'a> { s: &'a str }
    impl<'a> Holder<'a> {
        fn len(&self) -> usize { self.s.len() }
        fn get(&self) -> &'a str { self.s }
    }
    let h = Holder { s: "abc" };
    println!("{} {}", h.len(), h.get());
}

fn ex146() {
    // Lifetime elision: compiler infers simple cases
    fn first_word(s: &str) -> &str {
        s.split_whitespace().next().unwrap_or("")
    }
    println!("{}", first_word("hello world"));
}

fn ex147() {
    // 'static: lives for the whole program
    let s: &'static str = "string literals are static";
    println!("{s}");
}

fn ex148() {
    // Returning a reference to input data
    fn pick<'a>(v: &'a [i32], i: usize) -> Option<&'a i32> { v.get(i) }
    let v = vec![1, 2, 3];
    println!("{:?}", pick(&v, 1));
}

fn ex149() {
    // Dangling reference: rejected by the compiler (shown as a comment)
    // fn dangle() -> &String { let s = String::new(); &s }  // ERROR: missing lifetime / returns ref to local
    fn no_dangle() -> String { String::from("owned") }
    println!("{}", no_dangle());
}

fn ex150() {
    // Lifetime bounds with generics
    fn print_ref<'a, T: std::fmt::Debug + 'a>(t: &'a T) { println!("{:?}", t); }
    print_ref(&vec![1, 2]);
}

fn main() {
    ex141(); ex142(); ex143(); ex144(); ex145();
    ex146(); ex147(); ex148(); ex149(); ex150();
}
