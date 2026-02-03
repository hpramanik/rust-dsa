/// Multi-Layer Perceptron (MLP) - Feedforward Neural Network
/// Implements forward pass with configurable layers and activations

fn main() {
    println!("Multi-Layer Perceptron");
    println!("======================\n");

    // Create a simple MLP: 2 inputs -> 3 hidden -> 1 output
    let mut mlp = MLP::new(vec![2, 3, 1]);

    // XOR problem
    let inputs = vec![
        vec![0.0, 0.0],
        vec![0.0, 1.0],
        vec![1.0, 0.0],
        vec![1.0, 1.0],
    ];
    let targets = vec![vec![0.0], vec![1.0], vec![1.0], vec![0.0]];

    println!("Training on XOR problem...\n");
    mlp.train(&inputs, &targets, 0.5, 5000);

    println!("\nPredictions:");
    for (x, t) in inputs.iter().zip(targets.iter()) {
        let output = mlp.forward(x);
        println!("{:?} -> {:.4} (target: {})", x, output[0], t[0]);
    }
}

/// Activation functions
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

fn sigmoid_derivative(output: f64) -> f64 {
    output * (1.0 - output)
}

fn relu(x: f64) -> f64 {
    x.max(0.0)
}

fn relu_derivative(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else {
        0.0
    }
}

fn tanh_activation(x: f64) -> f64 {
    x.tanh()
}

fn tanh_derivative(output: f64) -> f64 {
    1.0 - output * output
}

/// Layer in the neural network
struct Layer {
    weights: Vec<Vec<f64>>, // [output_size][input_size]
    biases: Vec<f64>,       // [output_size]
    outputs: Vec<f64>,      // Cached outputs for backprop
    inputs: Vec<f64>,       // Cached inputs for backprop
}

impl Layer {
    fn new(input_size: usize, output_size: usize) -> Self {
        // Xavier initialization
        let scale = (2.0 / (input_size + output_size) as f64).sqrt();
        let mut weights = vec![vec![0.0; input_size]; output_size];

        // Simple deterministic initialization (use rand crate in production)
        for (i, row) in weights.iter_mut().enumerate() {
            for (j, w) in row.iter_mut().enumerate() {
                *w = ((i * 17 + j * 31) as f64 % 100.0 / 100.0 - 0.5) * scale;
            }
        }

        Layer {
            weights,
            biases: vec![0.0; output_size],
            outputs: vec![0.0; output_size],
            inputs: Vec::new(),
        }
    }

    fn forward(&mut self, inputs: &[f64]) -> Vec<f64> {
        self.inputs = inputs.to_vec();

        for (i, (row, bias)) in self.weights.iter().zip(&self.biases).enumerate() {
            let weighted_sum: f64 = row
                .iter()
                .zip(inputs.iter())
                .map(|(w, x)| w * x)
                .sum::<f64>()
                + bias;
            self.outputs[i] = sigmoid(weighted_sum);
        }

        self.outputs.clone()
    }
}

/// Multi-Layer Perceptron
struct MLP {
    layers: Vec<Layer>,
}

impl MLP {
    fn new(layer_sizes: Vec<usize>) -> Self {
        let mut layers = Vec::new();

        for i in 0..layer_sizes.len() - 1 {
            layers.push(Layer::new(layer_sizes[i], layer_sizes[i + 1]));
        }

        MLP { layers }
    }

    fn forward(&mut self, input: &[f64]) -> Vec<f64> {
        let mut current = input.to_vec();

        for layer in &mut self.layers {
            current = layer.forward(&current);
        }

        current
    }

    fn train(
        &mut self,
        inputs: &[Vec<f64>],
        targets: &[Vec<f64>],
        learning_rate: f64,
        epochs: usize,
    ) {
        for epoch in 0..epochs {
            let mut total_loss = 0.0;

            for (input, target) in inputs.iter().zip(targets.iter()) {
                // Forward pass
                let output = self.forward(input);

                // Compute loss
                let loss: f64 = output
                    .iter()
                    .zip(target.iter())
                    .map(|(o, t)| (o - t).powi(2))
                    .sum::<f64>()
                    / 2.0;
                total_loss += loss;

                // Backward pass
                self.backward(target, learning_rate);
            }

            if epoch % 1000 == 0 {
                println!(
                    "Epoch {}: Loss = {:.6}",
                    epoch,
                    total_loss / inputs.len() as f64
                );
            }
        }
    }

    fn backward(&mut self, target: &[f64], learning_rate: f64) {
        let n_layers = self.layers.len();

        // Compute output layer error
        let mut deltas: Vec<Vec<f64>> = vec![Vec::new(); n_layers];

        // Output layer deltas
        let output_layer = &self.layers[n_layers - 1];
        deltas[n_layers - 1] = output_layer
            .outputs
            .iter()
            .zip(target.iter())
            .map(|(o, t)| (o - t) * sigmoid_derivative(*o))
            .collect();

        // Hidden layer deltas (backpropagate)
        for l in (0..n_layers - 1).rev() {
            let next_layer = &self.layers[l + 1];
            let current_layer = &self.layers[l];

            deltas[l] = (0..current_layer.outputs.len())
                .map(|i| {
                    let error: f64 = next_layer
                        .weights
                        .iter()
                        .zip(&deltas[l + 1])
                        .map(|(weights, delta)| weights[i] * delta)
                        .sum();
                    error * sigmoid_derivative(current_layer.outputs[i])
                })
                .collect();
        }

        // Update weights and biases
        for (l, layer) in self.layers.iter_mut().enumerate() {
            for i in 0..layer.weights.len() {
                for j in 0..layer.weights[i].len() {
                    layer.weights[i][j] -= learning_rate * deltas[l][i] * layer.inputs[j];
                }
                layer.biases[i] -= learning_rate * deltas[l][i];
            }
        }
    }

    /// Predict class (for classification)
    fn predict_class(&mut self, input: &[f64]) -> usize {
        let output = self.forward(input);
        output
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(i, _)| i)
            .unwrap_or(0)
    }
}

/// Deep neural network with dropout
#[allow(dead_code)]
struct DeepMLP {
    layers: Vec<Layer>,
    dropout_rate: f64,
    training: bool,
}

#[allow(dead_code)]
impl DeepMLP {
    fn apply_dropout(&self, values: &mut [f64], seed: usize) {
        if self.training {
            for (i, v) in values.iter_mut().enumerate() {
                // Simple deterministic "random" for demonstration
                if ((i * 7 + seed * 13) % 100) as f64 / 100.0 < self.dropout_rate {
                    *v = 0.0;
                } else {
                    *v /= 1.0 - self.dropout_rate; // Scale remaining
                }
            }
        }
    }
}
