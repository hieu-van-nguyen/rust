// Topic 21: Threads and message passing
// Run: cargo run --example t21_threads

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn ex201() {
    // Spawn a thread and join it
    let h = thread::spawn(|| println!("hello from thread"));
    h.join().unwrap();
}

fn ex202() {
    // Thread returns a value
    let h = thread::spawn(|| (1..=10).sum::<i32>());
    println!("{}", h.join().unwrap());
}

fn ex203() {
    // move closure gives the thread ownership of data
    let v = vec![1, 2, 3];
    let h = thread::spawn(move || v.len());
    println!("{}", h.join().unwrap());
}

fn ex204() {
    // Spawn many threads and collect results in order
    let handles: Vec<_> = (0..4).map(|i| thread::spawn(move || i * i)).collect();
    let results: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{:?}", results);
}

fn ex205() {
    // Scoped threads can borrow local data
    let data = vec![1, 2, 3, 4];
    let (a, b) = data.split_at(2);
    let (s1, s2) = thread::scope(|s| {
        let h1 = s.spawn(|| a.iter().sum::<i32>());
        let h2 = s.spawn(|| b.iter().sum::<i32>());
        (h1.join().unwrap(), h2.join().unwrap())
    });
    println!("{s1} {s2}");
}

fn ex206() {
    // Channel: one producer, one consumer
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send("ping").unwrap());
    println!("{}", rx.recv().unwrap());
}

fn ex207() {
    // Send many messages; iterate over the receiver
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for i in 0..3 { tx.send(i).unwrap(); }
    });
    for got in rx { print!("{got} "); }
    println!();
}

fn ex208() {
    // Multiple producers with cloned senders
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(id * 10).unwrap());
    }
    drop(tx); // close the original so rx ends
    let mut all: Vec<i32> = rx.iter().collect();
    all.sort();
    println!("{:?}", all);
}

fn ex209() {
    // try_recv and recv_timeout never block forever
    let (tx, rx) = mpsc::channel::<i32>();
    println!("{:?}", rx.try_recv().is_err());
    println!("{:?}", rx.recv_timeout(Duration::from_millis(10)).is_err());
    drop(tx);
}

fn ex210() {
    // sleep, thread::current, and a sync_channel (bounded)
    let (tx, rx) = mpsc::sync_channel(1);
    let h = thread::spawn(move || {
        thread::sleep(Duration::from_millis(10));
        tx.send("done").unwrap();
    });
    println!("{}", rx.recv().unwrap());
    h.join().unwrap();
    println!("{}", thread::current().name().unwrap_or("?"));
}

fn main() {
    ex201(); ex202(); ex203(); ex204(); ex205();
    ex206(); ex207(); ex208(); ex209(); ex210();
}
