/// RwLock - Multiple readers, single writer
use std::sync::{Arc, RwLock};
use std::thread;

fn rwlock_demo() {
    let data = Arc::new(RwLock::new(vec![1, 2, 3]));
    let mut handles = vec![];

    // Multiple readers
    for i in 0..3 {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let r = data.read().unwrap();
            println!("Reader {}: {:?}", i, *r);
        }));
    }

    // Single writer
    {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let mut w = data.write().unwrap();
            w.push(4);
            println!("Writer added 4");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Final: {:?}", *data.read().unwrap());
}

fn main() {
    rwlock_demo();
}
