/// Support Vector Machine (SVM) - Linear Classification
/// Implements soft-margin SVM with gradient descent optimization

fn main() {
    // Linearly separable data
    let features = vec![
        vec![1.0, 2.0],
        vec![2.0, 3.0],
        vec![3.0, 3.0], // Class +1
        vec![6.0, 5.0],
        vec![7.0, 8.0],
        vec![8.0, 8.0], // Class -1
        vec![2.0, 1.0],
        vec![3.0, 2.0], // Class +1
        vec![7.0, 6.0],
        vec![8.0, 7.0], // Class -1
    ];
    let labels = vec![1.0, 1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0];

    println!("Support Vector Machine (SVM)");
    println!("============================\n");

    let mut svm = SVM::new(2, 0.01, 0.1); // 2 features, C=0.01, lr=0.1
    svm.train(&features, &labels, 1000);

    println!("\nLearned Parameters:");
    println!("Weights: {:?}", svm.weights);
    println!("Bias: {:.4}", svm.bias);

    println!("\nPredictions:");
    for (feat, label) in features.iter().zip(labels.iter()) {
        let score = svm.decision_function(feat);
        let pred = svm.predict(feat);
        println!(
            "{:?} -> score: {:.3}, pred: {:+}, actual: {:+} {}",
            feat,
            score,
            pred as i32,
            *label as i32,
            if pred == *label { "✓" } else { "✗" }
        );
    }

    // Test with new points
    println!("\nNew predictions:");
    let test = vec![vec![4.0, 4.0], vec![1.0, 1.0], vec![9.0, 9.0]];
    for t in &test {
        let pred = svm.predict(t);
        println!("{:?} -> {:+}", t, pred as i32);
    }
}

/// Linear SVM with soft-margin
struct SVM {
    weights: Vec<f64>,
    bias: f64,
    c: f64, // Regularization parameter
    learning_rate: f64,
}

impl SVM {
    fn new(n_features: usize, c: f64, learning_rate: f64) -> Self {
        SVM {
            weights: vec![0.0; n_features],
            bias: 0.0,
            c,
            learning_rate,
        }
    }

    /// Decision function: w·x + b
    fn decision_function(&self, x: &[f64]) -> f64 {
        self.weights
            .iter()
            .zip(x.iter())
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + self.bias
    }

    /// Predict class (+1 or -1)
    fn predict(&self, x: &[f64]) -> f64 {
        if self.decision_function(x) >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// Train using sub-gradient descent on hinge loss
    fn train(&mut self, features: &[Vec<f64>], labels: &[f64], epochs: usize) {
        let n = features.len() as f64;

        for epoch in 0..epochs {
            let mut total_loss = 0.0;

            for (x, &y) in features.iter().zip(labels.iter()) {
                let margin = y * self.decision_function(x);

                if margin < 1.0 {
                    // Misclassified or within margin - update towards correct side
                    for (w, xi) in self.weights.iter_mut().zip(x.iter()) {
                        *w -= self.learning_rate * (2.0 * self.c * *w - y * xi);
                    }
                    self.bias -= self.learning_rate * (-y);
                    total_loss += 1.0 - margin;
                } else {
                    // Correctly classified outside margin - only regularize
                    for w in self.weights.iter_mut() {
                        *w -= self.learning_rate * 2.0 * self.c * *w;
                    }
                }
            }

            // Hinge loss + regularization
            let reg_term: f64 = self.c * self.weights.iter().map(|w| w * w).sum::<f64>();
            let loss = total_loss / n + reg_term;

            if epoch % 200 == 0 {
                println!("Epoch {}: Loss = {:.6}", epoch, loss);
            }
        }
    }

    /// Compute accuracy
    #[allow(dead_code)]
    fn accuracy(&self, features: &[Vec<f64>], labels: &[f64]) -> f64 {
        let correct = features
            .iter()
            .zip(labels.iter())
            .filter(|(x, &y)| self.predict(x) == y)
            .count();
        correct as f64 / features.len() as f64
    }
}

/// RBF Kernel: K(x, y) = exp(-γ||x-y||²)
#[allow(dead_code)]
fn rbf_kernel(x: &[f64], y: &[f64], gamma: f64) -> f64 {
    let sq_dist: f64 = x.iter().zip(y.iter()).map(|(a, b)| (a - b).powi(2)).sum();
    (-gamma * sq_dist).exp()
}

/// Polynomial Kernel: K(x, y) = (x·y + c)^d
#[allow(dead_code)]
fn polynomial_kernel(x: &[f64], y: &[f64], degree: i32, c: f64) -> f64 {
    let dot: f64 = x.iter().zip(y.iter()).map(|(a, b)| a * b).sum();
    (dot + c).powi(degree)
}

/// Linear Kernel: K(x, y) = x·y
#[allow(dead_code)]
fn linear_kernel(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y.iter()).map(|(a, b)| a * b).sum()
}

/// Kernel SVM using the kernel trick
#[allow(dead_code)]
struct KernelSVM<K: Fn(&[f64], &[f64]) -> f64> {
    support_vectors: Vec<Vec<f64>>,
    alphas: Vec<f64>,
    labels: Vec<f64>,
    kernel: K,
    bias: f64,
}

#[allow(dead_code)]
impl<K: Fn(&[f64], &[f64]) -> f64> KernelSVM<K> {
    fn decision_function(&self, x: &[f64]) -> f64 {
        let sum: f64 = self
            .support_vectors
            .iter()
            .zip(self.alphas.iter())
            .zip(self.labels.iter())
            .map(|((sv, alpha), y)| alpha * y * (self.kernel)(sv, x))
            .sum();
        sum + self.bias
    }

    fn predict(&self, x: &[f64]) -> f64 {
        if self.decision_function(x) >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }
}
