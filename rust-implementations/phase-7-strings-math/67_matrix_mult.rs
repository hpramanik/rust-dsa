/// Matrix Multiplication - Cache-friendly row-major iteration
fn matrix_mult(a: &[Vec<i32>], b: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let (m, n, p) = (a.len(), a[0].len(), b[0].len());
    let mut c = vec![vec![0; p]; m];
    for i in 0..m {
        for k in 0..n {
            for j in 0..p {
                c[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    c
}

fn main() {
    let a = vec![vec![1, 2], vec![3, 4]];
    let b = vec![vec![5, 6], vec![7, 8]];
    let c = matrix_mult(&a, &b);
    println!("Result: {:?}", c);
}
