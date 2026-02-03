/// Generic Binary Search - Using Standard Library
fn search<T: Ord>(arr: &[T], target: &T) -> Result<usize, usize> {
    arr.binary_search(target)
}

fn main() {
    let arr = [1, 3, 5, 7, 9, 11];
    match search(&arr, &5) {
        Ok(idx) => println!("Found at index {}", idx),
        Err(idx) => println!("Not found, would insert at {}", idx),
    }
}
