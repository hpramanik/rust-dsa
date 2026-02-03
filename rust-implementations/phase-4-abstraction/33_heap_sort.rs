/// Heap Sort - Using BinaryHeap::from for O(N) heapify
use std::collections::BinaryHeap;

fn heap_sort(arr: &mut [i32]) {
    let mut heap = BinaryHeap::from(arr.to_vec());
    for i in (0..arr.len()).rev() {
        arr[i] = heap.pop().unwrap();
    }
}

fn main() {
    let mut arr = [12, 11, 13, 5, 6, 7];
    println!("Before: {:?}", arr);
    heap_sort(&mut arr);
    println!("After:  {:?}", arr);
}
