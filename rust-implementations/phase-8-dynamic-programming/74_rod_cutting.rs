/// Rod Cutting - Maximum profit from cutting rod
fn rod_cutting(prices: &[i32], n: usize) -> i32 {
    let mut dp = vec![0; n + 1];

    for i in 1..=n {
        for j in 1..=i.min(prices.len()) {
            dp[i] = dp[i].max(prices[j - 1] + dp[i - j]);
        }
    }
    dp[n]
}

fn main() {
    let prices = [1, 5, 8, 9, 10, 17, 17, 20];
    println!("Max profit for length 8: {}", rod_cutting(&prices, 8));
}
