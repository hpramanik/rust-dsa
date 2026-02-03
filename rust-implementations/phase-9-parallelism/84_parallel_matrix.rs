/// Parallel Matrix Multiplication - Scoped threads
use std::thread;

fn parallel_matrix_mult(a: &[Vec<i32>], b: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let m = a.len();
    let n = b[0].len();
    let k = b.len();
    let mut c = vec![vec![0; n]; m];

    thread::scope(|s| {
        for (i, row) in c.iter_mut().enumerate() {
            let a = &a;
            let b = &b;
            s.spawn(move || {
                for j in 0..n {
                    for kk in 0..k {
                        row[j] += a[i][kk] * b[kk][j];
                    }
                }
            });
        }
    });
    c
}

fn main() {
    let a = vec![vec![1, 2], vec![3, 4]];
    let b = vec![vec![5, 6], vec![7, 8]];
    let c = parallel_matrix_mult(&a, &b);
    println!("Result: {:?}", c);
}
