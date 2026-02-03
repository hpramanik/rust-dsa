/// Principal Component Analysis (PCA) - Dimensionality Reduction
/// Projects data onto principal components that capture maximum variance

fn main() {
    // 2D data that we'll reduce to 1D
    let data = vec![
        vec![2.5, 2.4],
        vec![0.5, 0.7],
        vec![2.2, 2.9],
        vec![1.9, 2.2],
        vec![3.1, 3.0],
        vec![2.3, 2.7],
        vec![2.0, 1.6],
        vec![1.0, 1.1],
        vec![1.5, 1.6],
        vec![1.1, 0.9],
    ];

    println!("Principal Component Analysis (PCA)");
    println!("===================================\n");

    // Compute PCA
    let pca = PCA::fit(&data, 1); // Reduce to 1 component

    println!("Data Statistics:");
    println!("Mean: {:?}", pca.mean);
    println!("Principal Components:");
    for (i, pc) in pca.components.iter().enumerate() {
        println!("  PC{}: {:?}", i + 1, pc);
    }
    println!("Explained Variance: {:?}", pca.explained_variance);
    println!(
        "Explained Variance Ratio: {:.4}%",
        pca.explained_variance_ratio * 100.0
    );

    // Transform data
    let transformed = pca.transform(&data);
    println!("\nTransformed Data (1D):");
    for (orig, trans) in data.iter().zip(transformed.iter()) {
        println!("{:?} -> {:?}", orig, trans);
    }

    // Reconstruct
    let reconstructed = pca.inverse_transform(&transformed);
    println!("\nReconstructed Data:");
    for (orig, recon) in data.iter().zip(reconstructed.iter()) {
        let error: f64 = orig
            .iter()
            .zip(recon.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        println!("{:?} -> {:?} (error: {:.4})", orig, recon, error);
    }
}

struct PCA {
    mean: Vec<f64>,
    components: Vec<Vec<f64>>, // Principal components (eigenvectors)
    explained_variance: Vec<f64>,
    explained_variance_ratio: f64,
    n_components: usize,
}

impl PCA {
    fn fit(data: &[Vec<f64>], n_components: usize) -> Self {
        let n = data.len();
        let d = data[0].len();

        // Step 1: Compute mean
        let mean = compute_mean(data);

        // Step 2: Center the data
        let centered: Vec<Vec<f64>> = data
            .iter()
            .map(|row| row.iter().zip(&mean).map(|(x, m)| x - m).collect())
            .collect();

        // Step 3: Compute covariance matrix
        let cov = compute_covariance(&centered);

        // Step 4: Compute eigenvectors using power iteration
        let (eigenvalues, eigenvectors) = power_iteration(&cov, n_components);

        // Compute explained variance ratio
        let total_var: f64 = eigenvalues.iter().sum();
        let explained_ratio = if total_var > 0.0 {
            eigenvalues[0] / total_var
        } else {
            0.0
        };

        PCA {
            mean,
            components: eigenvectors,
            explained_variance: eigenvalues,
            explained_variance_ratio: explained_ratio,
            n_components,
        }
    }

    fn transform(&self, data: &[Vec<f64>]) -> Vec<Vec<f64>> {
        data.iter()
            .map(|row| {
                // Center the data
                let centered: Vec<f64> = row.iter().zip(&self.mean).map(|(x, m)| x - m).collect();

                // Project onto principal components
                self.components
                    .iter()
                    .map(|pc| dot_product(&centered, pc))
                    .collect()
            })
            .collect()
    }

    fn inverse_transform(&self, transformed: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let d = self.mean.len();

        transformed
            .iter()
            .map(|row| {
                let mut reconstructed = vec![0.0; d];

                for (coef, pc) in row.iter().zip(&self.components) {
                    for (i, &pc_val) in pc.iter().enumerate() {
                        reconstructed[i] += coef * pc_val;
                    }
                }

                // Add back mean
                for (i, &m) in self.mean.iter().enumerate() {
                    reconstructed[i] += m;
                }

                reconstructed
            })
            .collect()
    }
}

fn compute_mean(data: &[Vec<f64>]) -> Vec<f64> {
    let n = data.len() as f64;
    let d = data[0].len();

    let mut mean = vec![0.0; d];
    for row in data {
        for (i, &val) in row.iter().enumerate() {
            mean[i] += val;
        }
    }
    mean.iter_mut().for_each(|m| *m /= n);
    mean
}

fn compute_covariance(centered: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = centered.len() as f64;
    let d = centered[0].len();

    let mut cov = vec![vec![0.0; d]; d];

    for row in centered {
        for i in 0..d {
            for j in 0..d {
                cov[i][j] += row[i] * row[j];
            }
        }
    }

    for row in cov.iter_mut() {
        for val in row.iter_mut() {
            *val /= n - 1.0; // Bessel's correction
        }
    }

    cov
}

/// Power iteration to find dominant eigenvector
fn power_iteration(matrix: &[Vec<f64>], n_components: usize) -> (Vec<f64>, Vec<Vec<f64>>) {
    let d = matrix.len();
    let max_iter = 100;
    let tol = 1e-10;

    let mut eigenvalues = Vec::new();
    let mut eigenvectors = Vec::new();
    let mut deflated = matrix.to_vec();

    for _ in 0..n_components {
        // Initialize random vector
        let mut v: Vec<f64> = (0..d).map(|i| (i as f64 + 1.0) / d as f64).collect();
        normalize(&mut v);

        let mut eigenvalue = 0.0;

        for _ in 0..max_iter {
            let old_v = v.clone();

            // Matrix-vector multiplication
            v = mat_vec_mult(&deflated, &old_v);

            // Compute Rayleigh quotient (eigenvalue estimate)
            eigenvalue = dot_product(&old_v, &v);

            // Normalize
            normalize(&mut v);

            // Check convergence
            let diff: f64 = v
                .iter()
                .zip(&old_v)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                .sqrt();
            if diff < tol {
                break;
            }
        }

        eigenvalues.push(eigenvalue.abs());
        eigenvectors.push(v.clone());

        // Deflate matrix: A' = A - λvvᵀ
        for i in 0..d {
            for j in 0..d {
                deflated[i][j] -= eigenvalue * v[i] * v[j];
            }
        }
    }

    (eigenvalues, eigenvectors)
}

fn mat_vec_mult(mat: &[Vec<f64>], vec: &[f64]) -> Vec<f64> {
    mat.iter().map(|row| dot_product(row, vec)).collect()
}

fn dot_product(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn normalize(v: &mut [f64]) {
    let norm: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 0.0 {
        v.iter_mut().for_each(|x| *x /= norm);
    }
}
