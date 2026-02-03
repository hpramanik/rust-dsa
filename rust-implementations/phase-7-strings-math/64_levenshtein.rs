/// Levenshtein Distance - Edit distance with 2D DP
fn levenshtein(s1: &str, s2: &str) -> usize {
    let (b1, b2) = (s1.as_bytes(), s2.as_bytes());
    let (m, n) = (b1.len(), b2.len());
    let mut dp = vec![vec![0; n + 1]; m + 1];

    for i in 0..=m {
        dp[i][0] = i;
    }
    for j in 0..=n {
        dp[0][j] = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            if b1[i - 1] == b2[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
            }
        }
    }
    dp[m][n]
}

fn main() {
    println!(
        "Distance 'kitten' to 'sitting': {}",
        levenshtein("kitten", "sitting")
    );
    println!("Distance 'flaw' to 'lawn': {}", levenshtein("flaw", "lawn"));
}
