/// Convolution Operation - Core of CNNs
/// 2D convolution for image processing and feature extraction

fn main() {
    println!("2D Convolution Operation");
    println!("========================\n");

    // Sample 5x5 image
    let image = vec![
        vec![1.0, 2.0, 3.0, 0.0, 1.0],
        vec![0.0, 1.0, 2.0, 3.0, 1.0],
        vec![1.0, 2.0, 1.0, 0.0, 0.0],
        vec![0.0, 1.0, 1.0, 2.0, 3.0],
        vec![2.0, 1.0, 0.0, 1.0, 1.0],
    ];

    // Edge detection kernel (Sobel-like)
    let edge_kernel = vec![
        vec![-1.0, 0.0, 1.0],
        vec![-2.0, 0.0, 2.0],
        vec![-1.0, 0.0, 1.0],
    ];

    println!("Input Image:");
    print_matrix(&image);

    println!("\nEdge Detection Kernel:");
    print_matrix(&edge_kernel);

    let result = convolve2d(&image, &edge_kernel);
    println!("\nConvolution Result:");
    print_matrix(&result);

    // Demonstrate different kernels
    println!("\n--- Different Kernels ---");

    // Blur kernel
    let blur_kernel = vec![
        vec![1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
        vec![1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
        vec![1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
    ];
    let blurred = convolve2d(&image, &blur_kernel);
    println!("\nBlurred (3x3 average):");
    print_matrix(&blurred);

    // Sharpen kernel
    let sharpen_kernel = vec![
        vec![0.0, -1.0, 0.0],
        vec![-1.0, 5.0, -1.0],
        vec![0.0, -1.0, 0.0],
    ];
    let sharpened = convolve2d(&image, &sharpen_kernel);
    println!("\nSharpened:");
    print_matrix(&sharpened);

    // With padding
    println!("\n--- Convolution with Padding ---");
    let padded_result = convolve2d_padded(&image, &edge_kernel, 1);
    println!("Same-size output with padding=1:");
    print_matrix(&padded_result);
}

/// 2D Convolution (valid padding - output is smaller)
fn convolve2d(input: &[Vec<f64>], kernel: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let (h, w) = (input.len(), input[0].len());
    let (kh, kw) = (kernel.len(), kernel[0].len());

    let out_h = h - kh + 1;
    let out_w = w - kw + 1;

    let mut output = vec![vec![0.0; out_w]; out_h];

    for i in 0..out_h {
        for j in 0..out_w {
            let mut sum = 0.0;
            for ki in 0..kh {
                for kj in 0..kw {
                    sum += input[i + ki][j + kj] * kernel[ki][kj];
                }
            }
            output[i][j] = sum;
        }
    }

    output
}

/// 2D Convolution with zero padding
fn convolve2d_padded(input: &[Vec<f64>], kernel: &[Vec<f64>], padding: usize) -> Vec<Vec<f64>> {
    let (h, w) = (input.len(), input[0].len());

    // Create padded input
    let padded_h = h + 2 * padding;
    let padded_w = w + 2 * padding;
    let mut padded = vec![vec![0.0; padded_w]; padded_h];

    for i in 0..h {
        for j in 0..w {
            padded[i + padding][j + padding] = input[i][j];
        }
    }

    convolve2d(&padded, kernel)
}

/// 2D Convolution with stride
fn convolve2d_strided(input: &[Vec<f64>], kernel: &[Vec<f64>], stride: usize) -> Vec<Vec<f64>> {
    let (h, w) = (input.len(), input[0].len());
    let (kh, kw) = (kernel.len(), kernel[0].len());

    let out_h = (h - kh) / stride + 1;
    let out_w = (w - kw) / stride + 1;

    let mut output = vec![vec![0.0; out_w]; out_h];

    for i in 0..out_h {
        for j in 0..out_w {
            let mut sum = 0.0;
            for ki in 0..kh {
                for kj in 0..kw {
                    sum += input[i * stride + ki][j * stride + kj] * kernel[ki][kj];
                }
            }
            output[i][j] = sum;
        }
    }

    output
}

/// Max Pooling operation
fn max_pool2d(input: &[Vec<f64>], pool_size: usize, stride: usize) -> Vec<Vec<f64>> {
    let (h, w) = (input.len(), input[0].len());
    let out_h = (h - pool_size) / stride + 1;
    let out_w = (w - pool_size) / stride + 1;

    let mut output = vec![vec![0.0; out_w]; out_h];

    for i in 0..out_h {
        for j in 0..out_w {
            let mut max_val = f64::NEG_INFINITY;
            for pi in 0..pool_size {
                for pj in 0..pool_size {
                    max_val = max_val.max(input[i * stride + pi][j * stride + pj]);
                }
            }
            output[i][j] = max_val;
        }
    }

    output
}

/// Average Pooling operation
fn avg_pool2d(input: &[Vec<f64>], pool_size: usize, stride: usize) -> Vec<Vec<f64>> {
    let (h, w) = (input.len(), input[0].len());
    let out_h = (h - pool_size) / stride + 1;
    let out_w = (w - pool_size) / stride + 1;

    let mut output = vec![vec![0.0; out_w]; out_h];
    let pool_area = (pool_size * pool_size) as f64;

    for i in 0..out_h {
        for j in 0..out_w {
            let mut sum = 0.0;
            for pi in 0..pool_size {
                for pj in 0..pool_size {
                    sum += input[i * stride + pi][j * stride + pj];
                }
            }
            output[i][j] = sum / pool_area;
        }
    }

    output
}

/// ReLU activation for feature maps
fn relu_2d(input: &[Vec<f64>]) -> Vec<Vec<f64>> {
    input
        .iter()
        .map(|row| row.iter().map(|&x| x.max(0.0)).collect())
        .collect()
}

/// Simple CNN layer
struct ConvLayer {
    kernels: Vec<Vec<Vec<f64>>>, // [n_filters][kh][kw]
    biases: Vec<f64>,
}

impl ConvLayer {
    fn new(n_filters: usize, kernel_size: usize) -> Self {
        // Initialize with simple patterns
        let mut kernels = vec![vec![vec![0.0; kernel_size]; kernel_size]; n_filters];
        for (f, kernel) in kernels.iter_mut().enumerate() {
            for (i, row) in kernel.iter_mut().enumerate() {
                for (j, w) in row.iter_mut().enumerate() {
                    *w = ((f * 17 + i * 7 + j * 3) as f64 % 100.0 / 100.0 - 0.5) * 0.1;
                }
            }
        }

        ConvLayer {
            kernels,
            biases: vec![0.0; n_filters],
        }
    }

    fn forward(&self, input: &[Vec<f64>]) -> Vec<Vec<Vec<f64>>> {
        self.kernels
            .iter()
            .zip(&self.biases)
            .map(|(kernel, &bias)| {
                let conv = convolve2d(input, kernel);
                conv.iter()
                    .map(|row| row.iter().map(|&x| (x + bias).max(0.0)).collect())
                    .collect()
            })
            .collect()
    }
}

fn print_matrix(matrix: &[Vec<f64>]) {
    for row in matrix {
        print!("  ");
        for val in row {
            print!("{:7.2} ", val);
        }
        println!();
    }
}
