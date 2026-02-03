/// Word Break - Can string be segmented
use std::collections::HashSet;

fn word_break(s: &str, dict: &HashSet<&str>) -> bool {
    let n = s.len();
    let mut dp = vec![false; n + 1];
    dp[0] = true;

    for i in 1..=n {
        for j in 0..i {
            if dp[j] && dict.contains(&s[j..i]) {
                dp[i] = true;
                break;
            }
        }
    }
    dp[n]
}

fn main() {
    let dict: HashSet<&str> = ["leet", "code"].into_iter().collect();
    println!("'leetcode' breakable: {}", word_break("leetcode", &dict));

    let dict2: HashSet<&str> = ["apple", "pen"].into_iter().collect();
    println!("'applepenpoet': {}", word_break("applepenpoet", &dict2));
}
