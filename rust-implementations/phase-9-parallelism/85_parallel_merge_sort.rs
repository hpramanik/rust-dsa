/// Parallel Merge Sort - Divide and conquer with threads
use std::thread;

fn parallel_merge_sort(arr: Vec<i32>) -> Vec<i32> {
    if arr.len() <= 1 {
        return arr;
    }

    let mid = arr.len() / 2;
    let (left, right) = arr.split_at(mid);
    let left = left.to_vec();
    let right = right.to_vec();

    let (sorted_left, sorted_right) = if arr.len() > 1000 {
        thread::scope(|s| {
            let left_h = s.spawn(|| parallel_merge_sort(left));
            let right_h = s.spawn(|| parallel_merge_sort(right));
            (left_h.join().unwrap(), right_h.join().unwrap())
        })
    } else {
        (parallel_merge_sort(left), parallel_merge_sort(right))
    };

    merge(&sorted_left, &sorted_right)
}

fn merge(left: &[i32], right: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }
    result.extend_from_slice(&left[i..]);
    result.extend_from_slice(&right[j..]);
    result
}

fn main() {
    let arr: Vec<i32> = (0..100).rev().collect();
    let sorted = parallel_merge_sort(arr);
    println!("First 10: {:?}", &sorted[..10]);
}
