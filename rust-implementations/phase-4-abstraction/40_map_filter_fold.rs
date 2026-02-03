/// Generic Map/Filter/Fold - Iterator Traits
fn map_vec<T, U, F: Fn(T) -> U>(input: Vec<T>, f: F) -> Vec<U> {
    input.into_iter().map(f).collect()
}

fn filter_vec<T, F: Fn(&T) -> bool>(input: Vec<T>, f: F) -> Vec<T> {
    input.into_iter().filter(f).collect()
}

fn fold_vec<T, U, F: Fn(U, T) -> U>(input: Vec<T>, init: U, f: F) -> U {
    input.into_iter().fold(init, f)
}

fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    println!("Squared: {:?}", map_vec(nums.clone(), |x| x * x));
    println!("Even: {:?}", filter_vec(nums.clone(), |x| x % 2 == 0));
    println!("Sum: {}", fold_vec(nums, 0, |acc, x| acc + x));
}
