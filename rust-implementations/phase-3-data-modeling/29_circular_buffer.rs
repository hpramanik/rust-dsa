/// Circular Buffer - Fixed size buffer that overwrites old data
struct CircularBuffer<T> {
    data: Vec<Option<T>>,
    head: usize,
    tail: usize,
    size: usize,
    capacity: usize,
}

impl<T: Clone> CircularBuffer<T> {
    fn new(capacity: usize) -> Self {
        CircularBuffer {
            data: vec![None; capacity],
            head: 0,
            tail: 0,
            size: 0,
            capacity,
        }
    }

    fn push(&mut self, val: T) {
        self.data[self.tail] = Some(val);
        self.tail = (self.tail + 1) % self.capacity;
        if self.size == self.capacity {
            self.head = (self.head + 1) % self.capacity;
        } else {
            self.size += 1;
        }
    }

    fn pop(&mut self) -> Option<T> {
        if self.size == 0 {
            return None;
        }
        let val = self.data[self.head].take();
        self.head = (self.head + 1) % self.capacity;
        self.size -= 1;
        val
    }
}

fn main() {
    let mut buf = CircularBuffer::new(3);
    for i in 1..=5 {
        buf.push(i);
        println!("Push {}", i);
    }
    while let Some(v) = buf.pop() {
        println!("Pop: {}", v);
    }
}
