/// LCS - Longest Common Subsequence
fn lcs(s1: &str, s2: &str) -> usize {
    let (c1, c2): (Vec<_>, Vec<_>) = (s1.chars().collect(), s2.chars().collect());
    let (m, n) = (c1.len(), c2.len());
    let mut dp = vec![vec![0; n + 1]; m + 1];

    for i in 1..=m {
        for j in 1..=n {
            dp[i][j] = if c1[i - 1] == c2[j - 1] {
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    dp[m][n]
}

fn main() {
    println!("LCS of 'ABCDGH' and 'AEDFHR': {}", lcs("ABCDGH", "AEDFHR"));
    println!(
        "LCS of 'AGGTAB' and 'GXTXAYB': {}",
        lcs("AGGTAB", "GXTXAYB")
    );
}
