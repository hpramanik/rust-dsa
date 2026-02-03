/// Group Anagrams using HashMap Entry API
use std::collections::HashMap;

fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<Vec<char>, Vec<String>> = HashMap::new();
    for s in strs {
        let mut key: Vec<char> = s.chars().collect();
        key.sort();
        map.entry(key).or_default().push(s);
    }
    map.into_values().collect()
}

fn main() {
    let words = vec!["eat", "tea", "tan", "ate", "nat", "bat"]
        .into_iter()
        .map(String::from)
        .collect();
    for group in group_anagrams(words) {
        println!("{:?}", group);
    }
}
