/// Unique Paths - Grid DP
fn unique_paths(m: usize, n: usize) -> usize {
    let mut dp = vec![vec![1; n]; m];
    for i in 1..m {
        for j in 1..n {
            dp[i][j] = dp[i - 1][j] + dp[i][j - 1];
        }
    }
    dp[m - 1][n - 1]
}

// Space optimized
fn unique_paths_1d(m: usize, n: usize) -> usize {
    let mut dp = vec![1; n];
    for _ in 1..m {
        for j in 1..n {
            dp[j] += dp[j - 1];
        }
    }
    dp[n - 1]
}

fn main() {
    println!("Paths in 3x7 grid: {}", unique_paths(3, 7));
    println!("Paths in 3x2 grid: {}", unique_paths(3, 2));
}
