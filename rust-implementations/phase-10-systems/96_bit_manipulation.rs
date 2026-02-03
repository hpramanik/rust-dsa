/// Bit Manipulation - Low-level operations
fn count_ones(n: u32) -> u32 {
    n.count_ones()
}
fn count_zeros(n: u32) -> u32 {
    n.count_zeros()
}
fn leading_zeros(n: u32) -> u32 {
    n.leading_zeros()
}
fn trailing_zeros(n: u32) -> u32 {
    n.trailing_zeros()
}
fn is_power_of_two(n: u32) -> bool {
    n > 0 && (n & (n - 1)) == 0
}
fn next_power_of_two(n: u32) -> u32 {
    n.next_power_of_two()
}
fn set_bit(n: u32, pos: u32) -> u32 {
    n | (1 << pos)
}
fn clear_bit(n: u32, pos: u32) -> u32 {
    n & !(1 << pos)
}
fn toggle_bit(n: u32, pos: u32) -> u32 {
    n ^ (1 << pos)
}
fn get_bit(n: u32, pos: u32) -> bool {
    (n >> pos) & 1 == 1
}

fn main() {
    let n = 0b1010_1100u32;
    println!("Number: {:08b} ({})", n, n);
    println!("Count ones: {}", count_ones(n));
    println!("Is power of 2: {}", is_power_of_two(n));
    println!("Set bit 0: {:08b}", set_bit(n, 0));
    println!("Clear bit 2: {:08b}", clear_bit(n, 2));
}
