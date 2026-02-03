/// House Robber - Can't rob adjacent houses
fn rob(nums: &[i32]) -> i32 {
    if nums.is_empty() {
        return 0;
    }
    if nums.len() == 1 {
        return nums[0];
    }

    let (mut prev, mut curr) = (nums[0], nums[0].max(nums[1]));
    for &n in &nums[2..] {
        let tmp = curr;
        curr = curr.max(prev + n);
        prev = tmp;
    }
    curr
}

fn main() {
    println!("Max loot [1,2,3,1]: {}", rob(&[1, 2, 3, 1]));
    println!("Max loot [2,7,9,3,1]: {}", rob(&[2, 7, 9, 3, 1]));
}
