/// FFT - Fast Fourier Transform (simplified DFT)
fn dft(input: &[f64]) -> Vec<(f64, f64)> {
    let n = input.len();
    let mut output = Vec::with_capacity(n);
    use std::f64::consts::PI;

    for k in 0..n {
        let mut re = 0.0;
        let mut im = 0.0;
        for (t, &x) in input.iter().enumerate() {
            let angle = -2.0 * PI * (k * t) as f64 / n as f64;
            re += x * angle.cos();
            im += x * angle.sin();
        }
        output.push((re, im));
    }
    output
}

fn main() {
    let signal = vec![1.0, 0.0, 1.0, 0.0];
    let freq = dft(&signal);
    println!("DFT: {:?}", freq);
}
