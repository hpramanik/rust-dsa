/// Logistic Regression - Binary Classification with Sigmoid
/// Uses gradient descent to minimize binary cross-entropy loss

fn main() {
    // Sample data: XOR-like pattern (not linearly separable, but demonstrates concept)
    let features = vec![
        vec![0.0, 0.0],
        vec![0.0, 1.0],
        vec![1.0, 0.0],
        vec![1.0, 1.0],
        vec![0.5, 0.5],
        vec![0.1, 0.9],
    ];
    let labels = vec![0, 1, 1, 0, 0, 1];

    let mut model = LogisticRegression::new(2);
    model.train(&features, &labels, 0.5, 1000);

    println!("Logistic Regression Results:");
    println!("Weights: {:?}", model.weights);
    println!("Bias: {:.4}", model.bias);

    println!("\nPredictions:");
    for (feat, label) in features.iter().zip(labels.iter()) {
        let prob = model.predict_proba(feat);
        let pred = model.predict(feat);
        println!(
            "Input: {:?} -> Prob: {:.4}, Pred: {}, Actual: {}",
            feat, prob, pred, label
        );
    }
}

/// Sigmoid activation function: σ(x) = 1 / (1 + e^(-x))
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Derivative of sigmoid: σ'(x) = σ(x) * (1 - σ(x))
#[allow(dead_code)]
fn sigmoid_derivative(x: f64) -> f64 {
    let s = sigmoid(x);
    s * (1.0 - s)
}

struct LogisticRegression {
    weights: Vec<f64>,
    bias: f64,
}

impl LogisticRegression {
    fn new(n_features: usize) -> Self {
        LogisticRegression {
            weights: vec![0.0; n_features],
            bias: 0.0,
        }
    }

    /// Computes probability P(y=1|x)
    fn predict_proba(&self, x: &[f64]) -> f64 {
        let z: f64 = self
            .weights
            .iter()
            .zip(x.iter())
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + self.bias;
        sigmoid(z)
    }

    /// Returns class prediction (0 or 1)
    fn predict(&self, x: &[f64]) -> usize {
        if self.predict_proba(x) >= 0.5 {
            1
        } else {
            0
        }
    }

    /// Trains the model using gradient descent
    fn train(&mut self, x: &[Vec<f64>], y: &[usize], learning_rate: f64, epochs: usize) {
        let n = x.len() as f64;

        for epoch in 0..epochs {
            let mut dw = vec![0.0; self.weights.len()];
            let mut db = 0.0;

            for (xi, &yi) in x.iter().zip(y.iter()) {
                let pred = self.predict_proba(xi);
                let error = pred - yi as f64;

                for (j, xij) in xi.iter().enumerate() {
                    dw[j] += error * xij;
                }
                db += error;
            }

            // Update weights
            for (w, dw_j) in self.weights.iter_mut().zip(dw.iter()) {
                *w -= learning_rate * dw_j / n;
            }
            self.bias -= learning_rate * db / n;

            // Print loss periodically
            if epoch % 200 == 0 {
                let loss = self.binary_cross_entropy(x, y);
                println!("Epoch {}: Loss = {:.6}", epoch, loss);
            }
        }
    }

    /// Binary Cross-Entropy Loss: -Σ[y*log(p) + (1-y)*log(1-p)]
    fn binary_cross_entropy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 {
        let eps = 1e-15; // Prevent log(0)
        x.iter()
            .zip(y.iter())
            .map(|(xi, &yi)| {
                let p = self.predict_proba(xi).clamp(eps, 1.0 - eps);
                let y = yi as f64;
                -(y * p.ln() + (1.0 - y) * (1.0 - p).ln())
            })
            .sum::<f64>()
            / x.len() as f64
    }

    /// Computes accuracy on a dataset
    #[allow(dead_code)]
    fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 {
        let correct = x
            .iter()
            .zip(y.iter())
            .filter(|(xi, &yi)| self.predict(xi) == yi)
            .count();
        correct as f64 / x.len() as f64
    }
}
