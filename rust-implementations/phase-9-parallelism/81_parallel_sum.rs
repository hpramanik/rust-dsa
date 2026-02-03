/// Parallel Sum - Using std::thread
use std::thread;

fn parallel_sum(nums: Vec<i32>, num_threads: usize) -> i32 {
    let chunk_size = (nums.len() + num_threads - 1) / num_threads;
    let mut handles = Vec::new();

    for chunk in nums.chunks(chunk_size).map(|c| c.to_vec()) {
        handles.push(thread::spawn(move || chunk.iter().sum::<i32>()));
    }

    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

fn main() {
    let nums: Vec<i32> = (1..=100).collect();
    println!("Sum 1-100: {}", parallel_sum(nums, 4));
}
