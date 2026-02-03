/// Custom Allocator (concept) - Using unsafe Rust
use std::alloc::{alloc, dealloc, Layout};
use std::ptr::NonNull;

struct SimpleVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
}

impl<T> SimpleVec<T> {
    fn new() -> Self {
        SimpleVec {
            ptr: NonNull::dangling(),
            len: 0,
            cap: 0,
        }
    }

    fn push(&mut self, val: T) {
        if self.len == self.cap {
            self.grow();
        }
        unsafe {
            std::ptr::write(self.ptr.as_ptr().add(self.len), val);
        }
        self.len += 1;
    }

    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 1 } else { self.cap * 2 };
        let layout = Layout::array::<T>(new_cap).unwrap();

        let new_ptr = unsafe { alloc(layout) as *mut T };
        let new_ptr = NonNull::new(new_ptr).unwrap();

        if self.cap > 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(self.ptr.as_ptr(), new_ptr.as_ptr(), self.len);
                let old_layout = Layout::array::<T>(self.cap).unwrap();
                dealloc(self.ptr.as_ptr() as *mut u8, old_layout);
            }
        }
        self.ptr = new_ptr;
        self.cap = new_cap;
    }
}

impl<T> Drop for SimpleVec<T> {
    fn drop(&mut self) {
        if self.cap > 0 {
            while self.len > 0 {
                self.len -= 1;
                unsafe {
                    std::ptr::drop_in_place(self.ptr.as_ptr().add(self.len));
                }
            }
            let layout = Layout::array::<T>(self.cap).unwrap();
            unsafe {
                dealloc(self.ptr.as_ptr() as *mut u8, layout);
            }
        }
    }
}

fn main() {
    let mut v = SimpleVec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("Custom Vec created with {} elements", 3);
}
