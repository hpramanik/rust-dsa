/// Gradient Descent Variants - Optimization Algorithms
/// Implements SGD, Momentum, RMSprop, and Adam optimizers

fn main() {
    println!("Gradient Descent Variants");
    println!("=========================\n");

    // Optimize f(x) = x² (minimum at x=0)
    let start = 10.0;
    let lr = 0.1;
    let epochs = 50;

    // Simple gradient: df/dx = 2x
    let gradient = |x: f64| 2.0 * x;

    println!("Optimizing f(x) = x² starting from x = {}", start);
    println!("True minimum: x = 0.0\n");

    // Vanilla SGD
    let sgd_result = sgd(start, lr, epochs, &gradient);
    println!("SGD:      Final x = {:.6}", sgd_result);

    // Momentum
    let momentum_result = momentum_sgd(start, lr, 0.9, epochs, &gradient);
    println!("Momentum: Final x = {:.6}", momentum_result);

    // RMSprop
    let rmsprop_result = rmsprop(start, lr, 0.99, epochs, &gradient);
    println!("RMSprop:  Final x = {:.6}", rmsprop_result);

    // Adam
    let adam_result = adam(start, 0.1, 0.9, 0.999, epochs, &gradient);
    println!("Adam:     Final x = {:.6}", adam_result);

    // Now test on a neural network training scenario
    println!("\n--- Multi-dimensional Optimization ---");
    println!("Minimizing f(w) = w₁² + 2w₂² (ellipsoid)\n");

    let mut weights = vec![5.0, 5.0];
    let multi_gradient = |w: &[f64]| vec![2.0 * w[0], 4.0 * w[1]];

    // Use Adam optimizer
    let mut adam_opt = AdamOptimizer::new(0.5, 0.9, 0.999);
    for epoch in 0..100 {
        let grad = multi_gradient(&weights);
        adam_opt.step(&mut weights, &grad);

        if epoch % 20 == 0 {
            let loss = weights[0].powi(2) + 2.0 * weights[1].powi(2);
            println!(
                "Epoch {}: w = [{:.4}, {:.4}], loss = {:.6}",
                epoch, weights[0], weights[1], loss
            );
        }
    }
    println!("Final: w = [{:.6}, {:.6}]", weights[0], weights[1]);
}

/// Vanilla Stochastic Gradient Descent
fn sgd<F: Fn(f64) -> f64>(start: f64, lr: f64, epochs: usize, gradient: F) -> f64 {
    let mut x = start;
    for _ in 0..epochs {
        x -= lr * gradient(x);
    }
    x
}

/// SGD with Momentum: v = βv + (1-β)∇f, x = x - lr*v
fn momentum_sgd<F: Fn(f64) -> f64>(
    start: f64,
    lr: f64,
    beta: f64,
    epochs: usize,
    gradient: F,
) -> f64 {
    let mut x = start;
    let mut v = 0.0;

    for _ in 0..epochs {
        let g = gradient(x);
        v = beta * v + (1.0 - beta) * g;
        x -= lr * v;
    }
    x
}

/// RMSprop: s = βs + (1-β)g², x = x - lr*g/√(s+ε)
fn rmsprop<F: Fn(f64) -> f64>(start: f64, lr: f64, beta: f64, epochs: usize, gradient: F) -> f64 {
    let mut x = start;
    let mut s = 0.0;
    let eps = 1e-8;

    for _ in 0..epochs {
        let g = gradient(x);
        s = beta * s + (1.0 - beta) * g * g;
        x -= lr * g / (s.sqrt() + eps);
    }
    x
}

/// Adam: Adaptive Moment Estimation
fn adam<F: Fn(f64) -> f64>(
    start: f64,
    lr: f64,
    beta1: f64,
    beta2: f64,
    epochs: usize,
    gradient: F,
) -> f64 {
    let mut x = start;
    let mut m = 0.0; // First moment
    let mut v = 0.0; // Second moment
    let eps = 1e-8;

    for t in 1..=epochs {
        let g = gradient(x);

        // Update biased moments
        m = beta1 * m + (1.0 - beta1) * g;
        v = beta2 * v + (1.0 - beta2) * g * g;

        // Bias correction
        let m_hat = m / (1.0 - beta1.powi(t as i32));
        let v_hat = v / (1.0 - beta2.powi(t as i32));

        // Update
        x -= lr * m_hat / (v_hat.sqrt() + eps);
    }
    x
}

/// Adam Optimizer for multi-dimensional optimization
struct AdamOptimizer {
    lr: f64,
    beta1: f64,
    beta2: f64,
    eps: f64,
    m: Vec<f64>, // First moment estimates
    v: Vec<f64>, // Second moment estimates
    t: usize,    // Timestep
}

impl AdamOptimizer {
    fn new(lr: f64, beta1: f64, beta2: f64) -> Self {
        AdamOptimizer {
            lr,
            beta1,
            beta2,
            eps: 1e-8,
            m: Vec::new(),
            v: Vec::new(),
            t: 0,
        }
    }

    fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        // Initialize moment vectors if needed
        if self.m.is_empty() {
            self.m = vec![0.0; params.len()];
            self.v = vec![0.0; params.len()];
        }

        self.t += 1;

        for i in 0..params.len() {
            // Update biased first moment estimate
            self.m[i] = self.beta1 * self.m[i] + (1.0 - self.beta1) * grads[i];

            // Update biased second raw moment estimate
            self.v[i] = self.beta2 * self.v[i] + (1.0 - self.beta2) * grads[i].powi(2);

            // Compute bias-corrected estimates
            let m_hat = self.m[i] / (1.0 - self.beta1.powi(self.t as i32));
            let v_hat = self.v[i] / (1.0 - self.beta2.powi(self.t as i32));

            // Update parameters
            params[i] -= self.lr * m_hat / (v_hat.sqrt() + self.eps);
        }
    }
}

/// SGD Optimizer with optional momentum
struct SGDOptimizer {
    lr: f64,
    momentum: f64,
    velocity: Vec<f64>,
}

impl SGDOptimizer {
    fn new(lr: f64, momentum: f64) -> Self {
        SGDOptimizer {
            lr,
            momentum,
            velocity: Vec::new(),
        }
    }

    fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        if self.velocity.is_empty() {
            self.velocity = vec![0.0; params.len()];
        }

        for i in 0..params.len() {
            self.velocity[i] = self.momentum * self.velocity[i] + grads[i];
            params[i] -= self.lr * self.velocity[i];
        }
    }
}

/// Optimizer trait for generic usage
trait Optimizer {
    fn step(&mut self, params: &mut [f64], grads: &[f64]);
}

impl Optimizer for AdamOptimizer {
    fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        AdamOptimizer::step(self, params, grads);
    }
}

impl Optimizer for SGDOptimizer {
    fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        SGDOptimizer::step(self, params, grads);
    }
}

/// Learning rate scheduler: step decay
#[allow(dead_code)]
fn step_decay(initial_lr: f64, drop: f64, epochs_drop: usize, epoch: usize) -> f64 {
    initial_lr * drop.powi((epoch / epochs_drop) as i32)
}

/// Learning rate scheduler: exponential decay
#[allow(dead_code)]
fn exponential_decay(initial_lr: f64, decay_rate: f64, epoch: usize) -> f64 {
    initial_lr * (-decay_rate * epoch as f64).exp()
}
