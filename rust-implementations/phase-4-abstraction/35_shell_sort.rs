/// Shell Sort - Insertion sort with decreasing gaps
fn shell_sort<T: Ord + Copy>(arr: &mut [T]) {
    let mut gap = arr.len() / 2;
    while gap > 0 {
        for i in gap..arr.len() {
            let temp = arr[i];
            let mut j = i;
            while j >= gap && arr[j - gap] > temp {
                arr[j] = arr[j - gap];
                j -= gap;
            }
            arr[j] = temp;
        }
        gap /= 2;
    }
}

fn main() {
    let mut arr = [12, 34, 54, 2, 3];
    println!("Before: {:?}", arr);
    shell_sort(&mut arr);
    println!("After:  {:?}", arr);
}
