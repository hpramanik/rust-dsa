/// Backpropagation - Gradient Computation for Neural Networks
/// Demonstrates chain rule applied to compute gradients layer by layer

fn main() {
    println!("Backpropagation Algorithm");
    println!("=========================\n");

    // Simple network: 2 -> 2 -> 1
    let mut network = SimpleNetwork::new();

    // XOR training data
    let data = vec![
        (vec![0.0, 0.0], 0.0),
        (vec![0.0, 1.0], 1.0),
        (vec![1.0, 0.0], 1.0),
        (vec![1.0, 1.0], 0.0),
    ];

    println!("Training XOR with backpropagation...\n");

    let lr = 0.5;
    for epoch in 0..10000 {
        let mut total_loss = 0.0;

        for (input, target) in &data {
            // Forward pass with caching
            let (hidden, output) = network.forward(input);

            // Compute loss
            total_loss += (output - target).powi(2) / 2.0;

            // Backward pass - compute and apply gradients
            network.backward(input, &hidden, output, *target, lr);
        }

        if epoch % 2000 == 0 {
            println!(
                "Epoch {}: Loss = {:.6}",
                epoch,
                total_loss / data.len() as f64
            );
        }
    }

    println!("\nResults:");
    for (input, target) in &data {
        let (_, output) = network.forward(input);
        println!("{:?} -> {:.4} (target: {})", input, output, target);
    }

    // Show gradients for explanation
    println!("\n--- Gradient Computation Example ---");
    demonstrate_gradients();
}

/// Simple 2-layer network for demonstration
struct SimpleNetwork {
    // Hidden layer: 2 inputs -> 2 hidden
    w1: [[f64; 2]; 2], // weights
    b1: [f64; 2],      // biases

    // Output layer: 2 hidden -> 1 output
    w2: [f64; 2], // weights
    b2: f64,      // bias
}

impl SimpleNetwork {
    fn new() -> Self {
        SimpleNetwork {
            w1: [[0.15, 0.20], [0.25, 0.30]],
            b1: [0.35, 0.35],
            w2: [0.40, 0.45],
            b2: 0.60,
        }
    }

    fn sigmoid(x: f64) -> f64 {
        1.0 / (1.0 + (-x).exp())
    }

    fn forward(&self, input: &[f64]) -> (Vec<f64>, f64) {
        // Hidden layer
        let mut hidden = vec![0.0; 2];
        for i in 0..2 {
            let z = self.w1[i][0] * input[0] + self.w1[i][1] * input[1] + self.b1[i];
            hidden[i] = Self::sigmoid(z);
        }

        // Output layer
        let z_out = self.w2[0] * hidden[0] + self.w2[1] * hidden[1] + self.b2;
        let output = Self::sigmoid(z_out);

        (hidden, output)
    }

    fn backward(&mut self, input: &[f64], hidden: &[f64], output: f64, target: f64, lr: f64) {
        // Output layer gradient
        // ∂L/∂o = (o - t)
        // ∂o/∂z = o(1-o) (sigmoid derivative)
        let d_output = (output - target) * output * (1.0 - output);

        // Gradients for output layer weights
        // ∂L/∂w2[i] = d_output * hidden[i]
        let d_w2: Vec<f64> = hidden.iter().map(|&h| d_output * h).collect();
        let d_b2 = d_output;

        // Hidden layer gradients (chain rule)
        // ∂L/∂h[i] = d_output * w2[i]
        // ∂L/∂z1[i] = ∂L/∂h[i] * h[i](1-h[i])
        let d_hidden: Vec<f64> = (0..2)
            .map(|i| d_output * self.w2[i] * hidden[i] * (1.0 - hidden[i]))
            .collect();

        // Gradients for hidden layer weights
        // ∂L/∂w1[i][j] = d_hidden[i] * input[j]
        let mut d_w1 = [[0.0; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                d_w1[i][j] = d_hidden[i] * input[j];
            }
        }
        let d_b1: Vec<f64> = d_hidden.clone();

        // Update weights (gradient descent)
        for i in 0..2 {
            self.w2[i] -= lr * d_w2[i];
            self.b1[i] -= lr * d_b1[i];
            for j in 0..2 {
                self.w1[i][j] -= lr * d_w1[i][j];
            }
        }
        self.b2 -= lr * d_b2;
    }
}

/// Demonstrates gradient computation step by step
fn demonstrate_gradients() {
    println!("\nChain Rule in Backpropagation:");
    println!("L = (1/2)(output - target)²");
    println!("");
    println!("For output layer weights:");
    println!("∂L/∂w = ∂L/∂output × ∂output/∂z × ∂z/∂w");
    println!("     = (output - target) × σ'(z) × hidden");
    println!("");
    println!("For hidden layer weights:");
    println!("∂L/∂w = ∂L/∂output × ∂output/∂hidden × ∂hidden/∂z × ∂z/∂w");
    println!("     = (output - target) × σ'(z_out) × w_out × σ'(z_hidden) × input");

    // Numerical gradient check
    println!("\n--- Numerical Gradient Check ---");
    numerical_gradient_check();
}

/// Verify gradients numerically
fn numerical_gradient_check() {
    let mut net = SimpleNetwork::new();
    let input = vec![0.5, 0.5];
    let target = 1.0;
    let epsilon = 1e-5;

    // Compute analytical gradient for w2[0]
    let (hidden, output) = net.forward(&input);
    let d_output = (output - target) * output * (1.0 - output);
    let analytical_grad = d_output * hidden[0];

    // Compute numerical gradient
    let original_w = net.w2[0];

    net.w2[0] = original_w + epsilon;
    let (_, out_plus) = net.forward(&input);
    let loss_plus = (out_plus - target).powi(2) / 2.0;

    net.w2[0] = original_w - epsilon;
    let (_, out_minus) = net.forward(&input);
    let loss_minus = (out_minus - target).powi(2) / 2.0;

    let numerical_grad = (loss_plus - loss_minus) / (2.0 * epsilon);

    net.w2[0] = original_w;

    println!("Gradient for w2[0]:");
    println!("  Analytical: {:.8}", analytical_grad);
    println!("  Numerical:  {:.8}", numerical_grad);
    println!(
        "  Difference: {:.10}",
        (analytical_grad - numerical_grad).abs()
    );
}

/// Automatic differentiation using computational graph (simplified)
#[allow(dead_code)]
enum Op {
    Add,
    Mul,
    Sigmoid,
}

#[allow(dead_code)]
struct ComputeNode {
    value: f64,
    grad: f64,
    op: Option<Op>,
    inputs: Vec<usize>, // Indices of input nodes
}

/// Simple autograd tape
#[allow(dead_code)]
struct Tape {
    nodes: Vec<ComputeNode>,
}

#[allow(dead_code)]
impl Tape {
    fn new() -> Self {
        Tape { nodes: Vec::new() }
    }

    fn variable(&mut self, value: f64) -> usize {
        self.nodes.push(ComputeNode {
            value,
            grad: 0.0,
            op: None,
            inputs: vec![],
        });
        self.nodes.len() - 1
    }

    fn backward(&mut self, output_idx: usize) {
        self.nodes[output_idx].grad = 1.0;

        for i in (0..=output_idx).rev() {
            let node = &self.nodes[i];
            let grad = node.grad;
            let inputs = node.inputs.clone();

            if let Some(ref op) = node.op {
                match op {
                    Op::Add => {
                        self.nodes[inputs[0]].grad += grad;
                        self.nodes[inputs[1]].grad += grad;
                    }
                    Op::Mul => {
                        let v0 = self.nodes[inputs[0]].value;
                        let v1 = self.nodes[inputs[1]].value;
                        self.nodes[inputs[0]].grad += grad * v1;
                        self.nodes[inputs[1]].grad += grad * v0;
                    }
                    Op::Sigmoid => {
                        let v = self.nodes[i].value;
                        self.nodes[inputs[0]].grad += grad * v * (1.0 - v);
                    }
                }
            }
        }
    }
}
