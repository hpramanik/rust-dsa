/// RPN Calculator (Reverse Polish Notation)
fn rpn(tokens: &[&str]) -> i32 {
    let mut stack = Vec::new();
    for t in tokens {
        match *t {
            "+" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
            }
            "-" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
            }
            "*" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
            }
            "/" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a / b);
            }
            n => stack.push(n.parse().unwrap()),
        }
    }
    stack.pop().unwrap()
}

fn main() {
    println!("RPN: 2 3 + 4 * = {}", rpn(&["2", "3", "+", "4", "*"])); // (2+3)*4 = 20
    println!(
        "RPN: 5 1 2 + 4 * + 3 - = {}",
        rpn(&["5", "1", "2", "+", "4", "*", "+", "3", "-"])
    ); // 14
}
