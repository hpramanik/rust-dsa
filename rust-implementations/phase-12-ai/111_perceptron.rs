/// Perceptron - The Simplest Neural Network
/// A single neuron that learns a linear decision boundary

fn main() {
    // AND gate training data
    let train_x = vec![
        vec![0.0, 0.0],
        vec![0.0, 1.0],
        vec![1.0, 0.0],
        vec![1.0, 1.0],
    ];
    let train_y = vec![-1, -1, -1, 1]; // AND: only (1,1) -> 1

    println!("Perceptron Learning Algorithm");
    println!("==============================\n");

    let mut perceptron = Perceptron::new(2, 0.1);
    perceptron.train(&train_x, &train_y, 100);

    println!("\nLearned Parameters:");
    println!("Weights: {:?}", perceptron.weights);
    println!("Bias: {:.4}", perceptron.bias);

    println!("\nAND Gate Predictions:");
    for (x, y) in train_x.iter().zip(train_y.iter()) {
        let pred = perceptron.predict(x);
        let out = perceptron.output(x);
        println!(
            "{:?} -> output: {:.4}, pred: {:+}, actual: {:+} {}",
            x,
            out,
            pred,
            y,
            if pred == *y { "✓" } else { "✗" }
        );
    }

    // OR gate
    println!("\n--- Training OR Gate ---");
    let or_y = vec![-1, 1, 1, 1];
    let mut or_perceptron = Perceptron::new(2, 0.1);
    or_perceptron.train(&train_x, &or_y, 100);

    println!("OR Gate Predictions:");
    for (x, y) in train_x.iter().zip(or_y.iter()) {
        let pred = or_perceptron.predict(x);
        println!(
            "{:?} -> pred: {:+}, actual: {:+} {}",
            x,
            pred,
            y,
            if pred == *y { "✓" } else { "✗" }
        );
    }
}

struct Perceptron {
    weights: Vec<f64>,
    bias: f64,
    learning_rate: f64,
}

impl Perceptron {
    fn new(n_features: usize, learning_rate: f64) -> Self {
        Perceptron {
            weights: vec![0.0; n_features],
            bias: 0.0,
            learning_rate,
        }
    }

    /// Weighted sum: w·x + b
    fn output(&self, x: &[f64]) -> f64 {
        self.weights
            .iter()
            .zip(x.iter())
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + self.bias
    }

    /// Activation: sign(output)
    fn predict(&self, x: &[f64]) -> i32 {
        if self.output(x) > 0.0 {
            1
        } else {
            -1
        }
    }

    /// Train using perceptron learning rule
    fn train(&mut self, x: &[Vec<f64>], y: &[i32], epochs: usize) {
        for epoch in 0..epochs {
            let mut errors = 0;

            for (xi, &yi) in x.iter().zip(y.iter()) {
                let prediction = self.predict(xi);

                if prediction != yi {
                    errors += 1;
                    let update = self.learning_rate * (yi - prediction) as f64;

                    // Update weights: w = w + lr * (y - pred) * x
                    for (w, &xij) in self.weights.iter_mut().zip(xi.iter()) {
                        *w += update * xij;
                    }

                    // Update bias: b = b + lr * (y - pred)
                    self.bias += update;
                }
            }

            if epoch % 20 == 0 && epoch > 0 {
                println!("Epoch {}: {} errors", epoch, errors);
            }

            // Early stopping if no errors
            if errors == 0 {
                println!("Converged at epoch {}", epoch);
                break;
            }
        }
    }

    /// Compute accuracy
    fn accuracy(&self, x: &[Vec<f64>], y: &[i32]) -> f64 {
        let correct = x
            .iter()
            .zip(y.iter())
            .filter(|(xi, &yi)| self.predict(xi) == yi)
            .count();
        correct as f64 / x.len() as f64
    }
}

/// Multi-class Perceptron using one-vs-all
struct MultiClassPerceptron {
    perceptrons: Vec<Perceptron>,
    n_classes: usize,
}

impl MultiClassPerceptron {
    fn new(n_features: usize, n_classes: usize, learning_rate: f64) -> Self {
        let perceptrons = (0..n_classes)
            .map(|_| Perceptron::new(n_features, learning_rate))
            .collect();
        MultiClassPerceptron {
            perceptrons,
            n_classes,
        }
    }

    fn train(&mut self, x: &[Vec<f64>], y: &[usize], epochs: usize) {
        for class in 0..self.n_classes {
            // Convert to binary labels for this class
            let binary_y: Vec<i32> = y
                .iter()
                .map(|&yi| if yi == class { 1 } else { -1 })
                .collect();
            self.perceptrons[class].train(x, &binary_y, epochs);
        }
    }

    fn predict(&self, x: &[f64]) -> usize {
        self.perceptrons
            .iter()
            .enumerate()
            .map(|(i, p)| (i, p.output(x)))
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(i, _)| i)
            .unwrap_or(0)
    }
}

/// Averaged Perceptron - More stable predictions
#[allow(dead_code)]
struct AveragedPerceptron {
    weights: Vec<f64>,
    bias: f64,
    cached_weights: Vec<f64>,
    cached_bias: f64,
    counter: usize,
    learning_rate: f64,
}

#[allow(dead_code)]
impl AveragedPerceptron {
    fn new(n_features: usize, learning_rate: f64) -> Self {
        AveragedPerceptron {
            weights: vec![0.0; n_features],
            bias: 0.0,
            cached_weights: vec![0.0; n_features],
            cached_bias: 0.0,
            counter: 1,
            learning_rate,
        }
    }

    fn predict_train(&self, x: &[f64]) -> i32 {
        let output: f64 = self
            .weights
            .iter()
            .zip(x.iter())
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + self.bias;
        if output > 0.0 {
            1
        } else {
            -1
        }
    }

    fn predict(&self, x: &[f64]) -> i32 {
        let avg_weights: Vec<f64> = self
            .weights
            .iter()
            .zip(&self.cached_weights)
            .map(|(w, cw)| w - cw / self.counter as f64)
            .collect();
        let avg_bias = self.bias - self.cached_bias / self.counter as f64;

        let output: f64 = avg_weights
            .iter()
            .zip(x.iter())
            .map(|(w, xi)| w * xi)
            .sum::<f64>()
            + avg_bias;
        if output > 0.0 {
            1
        } else {
            -1
        }
    }

    fn train(&mut self, x: &[Vec<f64>], y: &[i32], epochs: usize) {
        for _ in 0..epochs {
            for (xi, &yi) in x.iter().zip(y.iter()) {
                if self.predict_train(xi) != yi {
                    let update = self.learning_rate * yi as f64;
                    for (j, &xij) in xi.iter().enumerate() {
                        self.weights[j] += update * xij;
                        self.cached_weights[j] += self.counter as f64 * update * xij;
                    }
                    self.bias += update;
                    self.cached_bias += self.counter as f64 * update;
                }
                self.counter += 1;
            }
        }
    }
}
