/// Quick Sort (Generic) - Trait Bounds: T: Ord + Copy
fn quick_sort<T: Ord + Copy>(arr: &mut [T]) {
    if arr.len() <= 1 {
        return;
    }
    let p = partition(arr);
    quick_sort(&mut arr[..p]);
    quick_sort(&mut arr[p + 1..]);
}

fn partition<T: Ord + Copy>(arr: &mut [T]) -> usize {
    let pivot = arr[arr.len() - 1];
    let mut i = 0;
    for j in 0..arr.len() - 1 {
        if arr[j] <= pivot {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, arr.len() - 1);
    i
}

fn main() {
    let mut arr = [64, 34, 25, 12, 22, 11, 90];
    println!("Before: {:?}", arr);
    quick_sort(&mut arr);
    println!("After:  {:?}", arr);

    // Works with any Ord + Copy type
    let mut strings = ["banana", "apple", "cherry"];
    quick_sort(&mut strings);
    println!("Strings: {:?}", strings);
}
