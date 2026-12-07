// Topic 20: Cell, RefCell, Rc<RefCell>, Weak
// Run: cargo run --example t20_interior_mutability

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

fn ex191() {
    // Cell<T>: interior mutability for Copy types
    let c = Cell::new(5);
    c.set(c.get() + 1);
    println!("{}", c.get());
}

fn ex192() {
    // RefCell<T>: borrow rules checked at runtime
    let r = RefCell::new(vec![1, 2]);
    r.borrow_mut().push(3);
    println!("{:?}", r.borrow());
}

fn ex193() {
    // try_borrow_mut avoids a panic on conflicts
    let r = RefCell::new(1);
    let _b1 = r.borrow();
    println!("{}", r.try_borrow_mut().is_err());
}

fn ex194() {
    // Rc<RefCell<T>>: shared + mutable
    let shared = Rc::new(RefCell::new(0));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);
    *a.borrow_mut() += 5;
    *b.borrow_mut() += 10;
    println!("{}", shared.borrow());
}

fn ex195() {
    // Mutating through &self with RefCell
    struct Counter { hits: RefCell<u32> }
    impl Counter {
        fn hit(&self) { *self.hits.borrow_mut() += 1; }
    }
    let c = Counter { hits: RefCell::new(0) };
    c.hit();
    c.hit();
    println!("{}", c.hits.borrow());
}

fn ex196() {
    // Weak<T>: non-owning reference, avoids cycles
    let strong = Rc::new(10);
    let weak: Weak<i32> = Rc::downgrade(&strong);
    println!("{:?}", weak.upgrade());
    drop(strong);
    println!("{:?}", weak.upgrade());
}

fn ex197() {
    // Strong and weak counts
    let a = Rc::new(1);
    let _w = Rc::downgrade(&a);
    println!("{} {}", Rc::strong_count(&a), Rc::weak_count(&a));
}

fn ex198() {
    // Tree with parent Weak pointers
    struct Node {
        val: i32,
        parent: RefCell<Weak<Node>>,
        children: RefCell<Vec<Rc<Node>>>,
    }
    let leaf = Rc::new(Node { val: 3, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) });
    let branch = Rc::new(Node { val: 5, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![Rc::clone(&leaf)]) });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!("{:?} {}", leaf.parent.borrow().upgrade().map(|p| p.val), branch.children.borrow().len());
}

fn ex199() {
    // Rc::try_unwrap and Rc::make_mut (clone-on-write)
    let a = Rc::new(String::from("x"));
    println!("{:?}", Rc::try_unwrap(a));
    let mut b = Rc::new(vec![1]);
    let c = Rc::clone(&b);
    Rc::make_mut(&mut b).push(2);
    println!("{:?} {:?}", b, c);
}

fn ex200() {
    // OnceCell / lazy init; std::mem::take, replace, swap
    use std::cell::OnceCell;
    let cell: OnceCell<i32> = OnceCell::new();
    println!("{} {}", cell.get_or_init(|| 42), cell.get_or_init(|| 99));
    let mut s = String::from("old");
    let taken = std::mem::take(&mut s);
    let prev = std::mem::replace(&mut s, "new".into());
    println!("{taken} [{prev}] {s}");
    let (mut a, mut b) = (1, 2);
    std::mem::swap(&mut a, &mut b);
    println!("{a} {b}");
}

fn main() {
    ex191(); ex192(); ex193(); ex194(); ex195();
    ex196(); ex197(); ex198(); ex199(); ex200();
}
