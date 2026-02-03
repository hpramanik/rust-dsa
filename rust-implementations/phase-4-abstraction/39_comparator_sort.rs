/// Comparator Sorting - Using closures: F: Fn(&T, &T) -> Ordering
use std::cmp::Ordering;

fn sort_by<T, F>(arr: &mut [T], compare: F)
where
    F: Fn(&T, &T) -> Ordering,
{
    arr.sort_by(compare);
}

fn main() {
    let mut nums = [3, 1, 4, 1, 5, 9, 2, 6];
    sort_by(&mut nums, |a, b| b.cmp(a)); // Descending
    println!("Descending: {:?}", nums);

    let mut words = ["banana", "apple", "cherry"];
    sort_by(&mut words, |a, b| a.len().cmp(&b.len())); // By length
    println!("By length: {:?}", words);
}
