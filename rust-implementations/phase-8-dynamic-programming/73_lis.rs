/// Longest Increasing Subsequence (LIS)
fn lis(nums: &[i32]) -> usize {
    if nums.is_empty() {
        return 0;
    }
    let mut dp = vec![1; nums.len()];

    for i in 1..nums.len() {
        for j in 0..i {
            if nums[i] > nums[j] {
                dp[i] = dp[i].max(dp[j] + 1);
            }
        }
    }
    *dp.iter().max().unwrap()
}

// O(n log n) version using binary search
fn lis_fast(nums: &[i32]) -> usize {
    let mut tails = Vec::new();
    for &x in nums {
        match tails.binary_search(&x) {
            Ok(_) => {}
            Err(pos) => {
                if pos == tails.len() {
                    tails.push(x);
                } else {
                    tails[pos] = x;
                }
            }
        }
    }
    tails.len()
}

fn main() {
    let nums = [10, 9, 2, 5, 3, 7, 101, 18];
    println!("LIS length: {}", lis(&nums));
    println!("LIS fast: {}", lis_fast(&nums));
}
