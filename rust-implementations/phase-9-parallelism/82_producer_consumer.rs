/// Producer-Consumer - Using channels
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn producer_consumer() {
    let (tx, rx) = mpsc::channel();

    // Producer
    let producer = thread::spawn(move || {
        for i in 0..5 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    // Consumer
    let consumer = thread::spawn(move || {
        for received in rx {
            println!("Received: {}", received);
        }
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}

fn main() {
    producer_consumer();
}
