/// Valid Parentheses - Check if brackets are balanced
fn is_valid(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' => stack.push(')'),
            '{' => stack.push('}'),
            '[' => stack.push(']'),
            c => {
                if stack.pop() != Some(c) {
                    return false;
                }
            }
        }
    }
    stack.is_empty()
}

fn main() {
    let tests = ["()", "()[]{}", "(]", "([)]", "{[]}", "((()))"];
    for s in tests {
        println!(
            "\"{}\" → {}",
            s,
            if is_valid(s) { "valid" } else { "invalid" }
        );
    }
}
