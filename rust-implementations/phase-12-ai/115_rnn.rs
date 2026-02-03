/// Recurrent Neural Network (RNN) - Sequence Processing
/// Implements vanilla RNN cell with hidden state propagation

fn main() {
    println!("Recurrent Neural Network (RNN)");
    println!("==============================\n");

    // Simple sequence: predict next value in pattern
    let sequences = vec![
        vec![1.0, 2.0, 3.0, 4.0, 5.0],
        vec![2.0, 4.0, 6.0, 8.0, 10.0],
        vec![1.0, 1.0, 2.0, 3.0, 5.0], // Fibonacci-ish
    ];

    let input_size = 1;
    let hidden_size = 5;
    let output_size = 1;

    let rnn = RNN::new(input_size, hidden_size, output_size);

    println!("Processing sequences through RNN:");
    for seq in &sequences {
        let outputs = rnn.forward_sequence(seq);
        println!("\nSequence: {:?}", seq);
        println!("Hidden states shape: [{}, {}]", outputs.len(), hidden_size);
        println!(
            "Final output: {:.4}",
            outputs.last().map(|h| h[0]).unwrap_or(0.0)
        );
    }

    // Demonstrate BPTT concept
    println!("\n--- Backpropagation Through Time (BPTT) ---");
    demonstrate_bptt();
}

/// Vanilla RNN Cell
struct RNNCell {
    w_xh: Vec<Vec<f64>>, // Input to hidden weights [hidden_size, input_size]
    w_hh: Vec<Vec<f64>>, // Hidden to hidden weights [hidden_size, hidden_size]
    b_h: Vec<f64>,       // Hidden bias [hidden_size]
}

impl RNNCell {
    fn new(input_size: usize, hidden_size: usize) -> Self {
        let scale = (2.0 / (input_size + hidden_size) as f64).sqrt();

        RNNCell {
            w_xh: init_matrix(hidden_size, input_size, scale),
            w_hh: init_matrix(hidden_size, hidden_size, scale),
            b_h: vec![0.0; hidden_size],
        }
    }

    /// Single timestep: h_t = tanh(W_xh * x_t + W_hh * h_{t-1} + b)
    fn forward(&self, x: &[f64], h_prev: &[f64]) -> Vec<f64> {
        let hidden_size = self.b_h.len();
        let mut h_new = vec![0.0; hidden_size];

        for i in 0..hidden_size {
            // W_xh * x
            let wx: f64 = self.w_xh[i]
                .iter()
                .zip(x.iter())
                .map(|(w, xi)| w * xi)
                .sum();
            // W_hh * h_prev
            let wh: f64 = self.w_hh[i]
                .iter()
                .zip(h_prev.iter())
                .map(|(w, hi)| w * hi)
                .sum();
            // tanh activation
            h_new[i] = (wx + wh + self.b_h[i]).tanh();
        }

        h_new
    }
}

/// Full RNN with output layer
struct RNN {
    cell: RNNCell,
    w_hy: Vec<Vec<f64>>, // Hidden to output weights [output_size, hidden_size]
    b_y: Vec<f64>,       // Output bias [output_size]
    hidden_size: usize,
}

impl RNN {
    fn new(input_size: usize, hidden_size: usize, output_size: usize) -> Self {
        RNN {
            cell: RNNCell::new(input_size, hidden_size),
            w_hy: init_matrix(output_size, hidden_size, 0.1),
            b_y: vec![0.0; output_size],
            hidden_size,
        }
    }

    fn forward_sequence(&self, sequence: &[f64]) -> Vec<Vec<f64>> {
        let mut h = vec![0.0; self.hidden_size];
        let mut outputs = Vec::new();

        for &x in sequence {
            // Pack single value as input vector
            let input = vec![x];
            h = self.cell.forward(&input, &h);

            // Compute output
            let mut y = vec![0.0; self.b_y.len()];
            for i in 0..y.len() {
                y[i] = self.w_hy[i]
                    .iter()
                    .zip(&h)
                    .map(|(w, hi)| w * hi)
                    .sum::<f64>()
                    + self.b_y[i];
            }

            outputs.push(y);
        }

        outputs
    }

    /// Process sequence and return final hidden state
    fn encode(&self, sequence: &[f64]) -> Vec<f64> {
        let mut h = vec![0.0; self.hidden_size];

        for &x in sequence {
            let input = vec![x];
            h = self.cell.forward(&input, &h);
        }

        h
    }
}

/// LSTM Cell - Long Short-Term Memory
struct LSTMCell {
    // Gates: forget, input, output, cell candidate
    w_f: Vec<Vec<f64>>, // Forget gate weights
    w_i: Vec<Vec<f64>>, // Input gate weights
    w_o: Vec<Vec<f64>>, // Output gate weights
    w_c: Vec<Vec<f64>>, // Cell candidate weights
    b_f: Vec<f64>,
    b_i: Vec<f64>,
    b_o: Vec<f64>,
    b_c: Vec<f64>,
    hidden_size: usize,
}

impl LSTMCell {
    fn new(input_size: usize, hidden_size: usize) -> Self {
        let combined = input_size + hidden_size;
        let scale = (2.0 / combined as f64).sqrt();

        LSTMCell {
            w_f: init_matrix(hidden_size, combined, scale),
            w_i: init_matrix(hidden_size, combined, scale),
            w_o: init_matrix(hidden_size, combined, scale),
            w_c: init_matrix(hidden_size, combined, scale),
            b_f: vec![1.0; hidden_size], // Forget gate bias initialized to 1
            b_i: vec![0.0; hidden_size],
            b_o: vec![0.0; hidden_size],
            b_c: vec![0.0; hidden_size],
            hidden_size,
        }
    }

    fn forward(&self, x: &[f64], h_prev: &[f64], c_prev: &[f64]) -> (Vec<f64>, Vec<f64>) {
        // Concatenate input and previous hidden state
        let mut combined = x.to_vec();
        combined.extend(h_prev);

        // Compute gates
        let f_t = self.gate_forward(&self.w_f, &self.b_f, &combined, true); // Forget gate
        let i_t = self.gate_forward(&self.w_i, &self.b_i, &combined, true); // Input gate
        let o_t = self.gate_forward(&self.w_o, &self.b_o, &combined, true); // Output gate
        let c_tilde = self.gate_forward(&self.w_c, &self.b_c, &combined, false); // Candidate (tanh)

        // Update cell state: c_t = f_t * c_{t-1} + i_t * c_tilde
        let c_t: Vec<f64> = (0..self.hidden_size)
            .map(|i| f_t[i] * c_prev[i] + i_t[i] * c_tilde[i])
            .collect();

        // Update hidden state: h_t = o_t * tanh(c_t)
        let h_t: Vec<f64> = (0..self.hidden_size)
            .map(|i| o_t[i] * c_t[i].tanh())
            .collect();

        (h_t, c_t)
    }

    fn gate_forward(&self, w: &[Vec<f64>], b: &[f64], x: &[f64], sigmoid: bool) -> Vec<f64> {
        (0..self.hidden_size)
            .map(|i| {
                let z: f64 = w[i]
                    .iter()
                    .zip(x.iter())
                    .map(|(wi, xi)| wi * xi)
                    .sum::<f64>()
                    + b[i];
                if sigmoid {
                    1.0 / (1.0 + (-z).exp())
                } else {
                    z.tanh()
                }
            })
            .collect()
    }
}

/// GRU Cell - Gated Recurrent Unit
struct GRUCell {
    w_z: Vec<Vec<f64>>, // Update gate
    w_r: Vec<Vec<f64>>, // Reset gate
    w_h: Vec<Vec<f64>>, // Candidate hidden
    b_z: Vec<f64>,
    b_r: Vec<f64>,
    b_h: Vec<f64>,
    hidden_size: usize,
}

impl GRUCell {
    fn new(input_size: usize, hidden_size: usize) -> Self {
        let combined = input_size + hidden_size;
        let scale = (2.0 / combined as f64).sqrt();

        GRUCell {
            w_z: init_matrix(hidden_size, combined, scale),
            w_r: init_matrix(hidden_size, combined, scale),
            w_h: init_matrix(hidden_size, combined, scale),
            b_z: vec![0.0; hidden_size],
            b_r: vec![0.0; hidden_size],
            b_h: vec![0.0; hidden_size],
            hidden_size,
        }
    }

    fn forward(&self, x: &[f64], h_prev: &[f64]) -> Vec<f64> {
        let mut combined = x.to_vec();
        combined.extend(h_prev);

        // Update and reset gates
        let z_t = self.sigmoid_gate(&self.w_z, &self.b_z, &combined);
        let r_t = self.sigmoid_gate(&self.w_r, &self.b_r, &combined);

        // Candidate hidden with reset gate
        let mut reset_combined = x.to_vec();
        reset_combined.extend(r_t.iter().zip(h_prev.iter()).map(|(r, h)| r * h));
        let h_tilde = self.tanh_gate(&self.w_h, &self.b_h, &reset_combined);

        // Final hidden state
        (0..self.hidden_size)
            .map(|i| (1.0 - z_t[i]) * h_prev[i] + z_t[i] * h_tilde[i])
            .collect()
    }

    fn sigmoid_gate(&self, w: &[Vec<f64>], b: &[f64], x: &[f64]) -> Vec<f64> {
        (0..self.hidden_size)
            .map(|i| {
                let z: f64 = w[i].iter().zip(x).map(|(wi, xi)| wi * xi).sum::<f64>() + b[i];
                1.0 / (1.0 + (-z).exp())
            })
            .collect()
    }

    fn tanh_gate(&self, w: &[Vec<f64>], b: &[f64], x: &[f64]) -> Vec<f64> {
        (0..self.hidden_size)
            .map(|i| {
                let z: f64 = w[i].iter().zip(x).map(|(wi, xi)| wi * xi).sum::<f64>() + b[i];
                z.tanh()
            })
            .collect()
    }
}

fn init_matrix(rows: usize, cols: usize, scale: f64) -> Vec<Vec<f64>> {
    (0..rows)
        .map(|i| {
            (0..cols)
                .map(|j| ((i * 17 + j * 31) as f64 % 100.0 / 100.0 - 0.5) * scale)
                .collect()
        })
        .collect()
}

fn demonstrate_bptt() {
    println!("\nBackpropagation Through Time (BPTT):");
    println!("1. Forward pass: Unfold RNN for T timesteps");
    println!("2. Compute loss at each timestep (or final)");
    println!("3. Backward pass: Propagate gradients back through time");
    println!("4. Gradient clipping to prevent exploding gradients");
    println!("5. Truncated BPTT: Limit backprop to k timesteps");

    println!("\nGradient flow challenges:");
    println!("- Vanishing gradients: Use LSTM/GRU");
    println!("- Exploding gradients: Gradient clipping");
}
