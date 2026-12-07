// Topic 22: Mutex, RwLock, atomics, shared state
// Run: cargo run --example t22_sync

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, Once, OnceLock, RwLock};
use std::thread;

fn ex211() {
    // Mutex<T> basics
    let m = Mutex::new(5);
    {
        let mut g = m.lock().unwrap();
        *g += 1;
    } // lock released here
    println!("{:?}", m.lock().unwrap());
}

fn ex212() {
    // Arc<Mutex<T>> shared across threads
    let counter = Arc::new(Mutex::new(0));
    let mut hs = vec![];
    for _ in 0..8 {
        let c = Arc::clone(&counter);
        hs.push(thread::spawn(move || { *c.lock().unwrap() += 1; }));
    }
    for h in hs { h.join().unwrap(); }
    println!("{}", *counter.lock().unwrap());
}

fn ex213() {
    // Share a Vec between threads
    let v = Arc::new(Mutex::new(Vec::new()));
    let hs: Vec<_> = (0..3).map(|i| {
        let v = Arc::clone(&v);
        thread::spawn(move || v.lock().unwrap().push(i))
    }).collect();
    for h in hs { h.join().unwrap(); }
    let mut out = v.lock().unwrap().clone();
    out.sort();
    println!("{:?}", out);
}

fn ex214() {
    // RwLock: many readers or one writer
    let l = RwLock::new(String::from("a"));
    {
        let r1 = l.read().unwrap();
        let r2 = l.read().unwrap();
        println!("{} {}", *r1, *r2);
    }
    l.write().unwrap().push('b');
    println!("{}", l.read().unwrap());
}

fn ex215() {
    // Atomic counter without a lock
    let n = Arc::new(AtomicUsize::new(0));
    let hs: Vec<_> = (0..4).map(|_| {
        let n = Arc::clone(&n);
        thread::spawn(move || { n.fetch_add(10, Ordering::SeqCst); })
    }).collect();
    for h in hs { h.join().unwrap(); }
    println!("{}", n.load(Ordering::SeqCst));
}

fn ex216() {
    // AtomicBool as a stop flag
    let stop = Arc::new(AtomicBool::new(false));
    let s2 = Arc::clone(&stop);
    let h = thread::spawn(move || {
        let mut spins = 0u64;
        while !s2.load(Ordering::Relaxed) { spins += 1; thread::yield_now(); }
        spins
    });
    stop.store(true, Ordering::Relaxed);
    let _spins: u64 = h.join().unwrap();
    println!("stopped");
}

fn ex217() {
    // Condvar: wait for a condition
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let p2 = Arc::clone(&pair);
    thread::spawn(move || {
        *p2.0.lock().unwrap() = true;
        p2.1.notify_one();
    });
    let (lock, cv) = &*pair;
    let mut ready = lock.lock().unwrap();
    while !*ready { ready = cv.wait(ready).unwrap(); }
    println!("ready = {}", *ready);
}

fn ex218() {
    // Once and OnceLock: one-time initialisation
    static INIT: Once = Once::new();
    static CONFIG: OnceLock<String> = OnceLock::new();
    INIT.call_once(|| println!("init once"));
    INIT.call_once(|| println!("never printed"));
    println!("{}", CONFIG.get_or_init(|| "cfg".to_string()));
}

fn ex219() {
    // Static atomic as a global counter (safe, unlike static mut)
    static HITS: AtomicUsize = AtomicUsize::new(0);
    HITS.fetch_add(1, Ordering::SeqCst);
    HITS.fetch_add(1, Ordering::SeqCst);
    println!("{}", HITS.load(Ordering::SeqCst));
}

fn ex220() {
    // Poisoned mutex: a panic while holding the lock
    let m = Arc::new(Mutex::new(1));
    let m2 = Arc::clone(&m);
    let _ = thread::spawn(move || {
        let _g = m2.lock().unwrap();
        panic!("oops");
    }).join(); // thread panics; the panic message goes to stderr
    println!("poisoned = {}", m.is_poisoned());
    let g = m.lock().unwrap_or_else(|e| e.into_inner());
    println!("{}", *g);
}

fn main() {
    ex211(); ex212(); ex213(); ex214(); ex215();
    ex216(); ex217(); ex218(); ex219(); ex220();
}
