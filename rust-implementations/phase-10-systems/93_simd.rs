/// SIMD-like Operations (conceptual) - Using arrays
fn simd_add(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn simd_mul(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn dot_product(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let mul = simd_mul(a, b);
    mul[0] + mul[1] + mul[2] + mul[3]
}

fn main() {
    let a = [1.0, 2.0, 3.0, 4.0];
    let b = [5.0, 6.0, 7.0, 8.0];
    println!("Add: {:?}", simd_add(&a, &b));
    println!("Mul: {:?}", simd_mul(&a, &b));
    println!("Dot: {}", dot_product(&a, &b));
}
