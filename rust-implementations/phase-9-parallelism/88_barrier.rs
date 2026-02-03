/// Barrier - Synchronization point for threads
use std::sync::{Arc, Barrier};
use std::thread;

fn barrier_demo() {
    let barrier = Arc::new(Barrier::new(4));
    let mut handles = vec![];

    for i in 0..4 {
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            println!("Thread {} before barrier", i);
            b.wait();
            println!("Thread {} after barrier", i);
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
}

fn main() {
    barrier_demo();
}
