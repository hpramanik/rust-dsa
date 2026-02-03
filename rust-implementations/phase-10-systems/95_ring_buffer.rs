/// Ring Buffer - Lock-free (conceptual)
use std::sync::atomic::{AtomicUsize, Ordering};

struct RingBuffer<T, const N: usize> {
    buffer: [std::mem::MaybeUninit<T>; N],
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl<T: Copy, const N: usize> RingBuffer<T, N> {
    fn new() -> Self {
        RingBuffer {
            buffer: unsafe { std::mem::MaybeUninit::uninit().assume_init() },
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    fn push(&self, val: T) -> bool {
        let tail = self.tail.load(Ordering::Acquire);
        let next_tail = (tail + 1) % N;
        if next_tail == self.head.load(Ordering::Acquire) {
            return false;
        }

        unsafe {
            let ptr = self.buffer.as_ptr() as *mut T;
            std::ptr::write(ptr.add(tail), val);
        }
        self.tail.store(next_tail, Ordering::Release);
        true
    }

    fn pop(&self) -> Option<T> {
        let head = self.head.load(Ordering::Acquire);
        if head == self.tail.load(Ordering::Acquire) {
            return None;
        }

        let val = unsafe {
            let ptr = self.buffer.as_ptr() as *const T;
            std::ptr::read(ptr.add(head))
        };
        self.head.store((head + 1) % N, Ordering::Release);
        Some(val)
    }
}

fn main() {
    let rb: RingBuffer<i32, 8> = RingBuffer::new();
    rb.push(1);
    rb.push(2);
    println!("Pop: {:?}", rb.pop());
    println!("Pop: {:?}", rb.pop());
}
