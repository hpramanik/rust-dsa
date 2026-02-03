/// Attention Mechanism - Focus on Relevant Parts
/// Implements scaled dot-product attention as used in Transformers

fn main() {
    println!("Attention Mechanism");
    println!("===================\n");

    // Sample sequence of embeddings (4 tokens, 8-dim each)
    let query = vec![
        vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0],
        vec![0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0],
        vec![1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0],
        vec![0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0],
    ];
    let key = query.clone();
    let value = query.clone();

    println!("Self-Attention (Q=K=V):");
    let (output, weights) = scaled_dot_product_attention(&query, &key, &value);

    println!("\nAttention Weights (who attends to whom):");
    for (i, row) in weights.iter().enumerate() {
        print!("Token {}: ", i);
        for w in row {
            print!("{:.3} ", w);
        }
        println!();
    }

    println!("\nOutput (context-aware representations):");
    for (i, row) in output.iter().enumerate() {
        println!("Token {}: [{:.3}, {:.3}, ...]", i, row[0], row[1]);
    }

    // Multi-head attention
    println!("\n--- Multi-Head Attention ---");
    let mha = MultiHeadAttention::new(8, 2); // 8 dims, 2 heads
    let mha_output = mha.forward(&query, &key, &value);
    println!(
        "Multi-head output shape: {}x{}",
        mha_output.len(),
        mha_output[0].len()
    );
}

/// Scaled Dot-Product Attention: softmax(QK^T / √d_k) × V
fn scaled_dot_product_attention(
    query: &[Vec<f64>],
    key: &[Vec<f64>],
    value: &[Vec<f64>],
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let seq_len = query.len();
    let d_k = key[0].len() as f64;

    // Compute attention scores: QK^T
    let mut scores = vec![vec![0.0; seq_len]; seq_len];
    for i in 0..seq_len {
        for j in 0..seq_len {
            let dot: f64 = query[i].iter().zip(&key[j]).map(|(q, k)| q * k).sum();
            scores[i][j] = dot / d_k.sqrt();
        }
    }

    // Apply softmax to each row
    let weights = softmax_2d(&scores);

    // Compute weighted sum of values
    let d_v = value[0].len();
    let mut output = vec![vec![0.0; d_v]; seq_len];
    for i in 0..seq_len {
        for j in 0..seq_len {
            for k in 0..d_v {
                output[i][k] += weights[i][j] * value[j][k];
            }
        }
    }

    (output, weights)
}

/// Softmax over rows
fn softmax_2d(scores: &[Vec<f64>]) -> Vec<Vec<f64>> {
    scores
        .iter()
        .map(|row| {
            let max = row.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let exp: Vec<f64> = row.iter().map(|&x| (x - max).exp()).collect();
            let sum: f64 = exp.iter().sum();
            exp.iter().map(|e| e / sum).collect()
        })
        .collect()
}

/// Multi-Head Attention
struct MultiHeadAttention {
    n_heads: usize,
    d_k: usize,              // Dimension per head
    w_q: Vec<Vec<Vec<f64>>>, // [n_heads][d_model][d_k]
    w_k: Vec<Vec<Vec<f64>>>,
    w_v: Vec<Vec<Vec<f64>>>,
    w_o: Vec<Vec<f64>>, // Output projection [d_model][d_model]
}

impl MultiHeadAttention {
    fn new(d_model: usize, n_heads: usize) -> Self {
        assert!(
            d_model % n_heads == 0,
            "d_model must be divisible by n_heads"
        );
        let d_k = d_model / n_heads;

        let init_head = |seed: usize| -> Vec<Vec<f64>> {
            (0..d_model)
                .map(|i| {
                    (0..d_k)
                        .map(|j| ((i * 17 + j * 31 + seed) as f64 % 100.0 / 100.0 - 0.5) * 0.1)
                        .collect()
                })
                .collect()
        };

        MultiHeadAttention {
            n_heads,
            d_k,
            w_q: (0..n_heads).map(|h| init_head(h * 100)).collect(),
            w_k: (0..n_heads).map(|h| init_head(h * 200)).collect(),
            w_v: (0..n_heads).map(|h| init_head(h * 300)).collect(),
            w_o: (0..d_model)
                .map(|i| {
                    (0..d_model)
                        .map(|j| if i == j { 1.0 } else { 0.0 })
                        .collect()
                })
                .collect(),
        }
    }

    fn forward(&self, query: &[Vec<f64>], key: &[Vec<f64>], value: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let seq_len = query.len();
        let d_model = query[0].len();

        // Compute attention for each head
        let mut head_outputs: Vec<Vec<Vec<f64>>> = Vec::new();

        for h in 0..self.n_heads {
            // Project Q, K, V for this head
            let q_h = self.project(query, &self.w_q[h]);
            let k_h = self.project(key, &self.w_k[h]);
            let v_h = self.project(value, &self.w_v[h]);

            // Apply attention
            let (out_h, _) = scaled_dot_product_attention(&q_h, &k_h, &v_h);
            head_outputs.push(out_h);
        }

        // Concatenate heads
        let mut concat = vec![vec![0.0; d_model]; seq_len];
        for i in 0..seq_len {
            for (h, head) in head_outputs.iter().enumerate() {
                for (j, &val) in head[i].iter().enumerate() {
                    concat[i][h * self.d_k + j] = val;
                }
            }
        }

        // Final projection
        self.project(&concat, &self.w_o)
    }

    fn project(&self, input: &[Vec<f64>], weights: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let out_dim = weights[0].len();
        input
            .iter()
            .map(|row| {
                (0..out_dim)
                    .map(|j| row.iter().zip(weights.iter()).map(|(x, w)| x * w[j]).sum())
                    .collect()
            })
            .collect()
    }
}

/// Masked attention for autoregressive models
fn masked_attention(query: &[Vec<f64>], key: &[Vec<f64>], value: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let seq_len = query.len();
    let d_k = key[0].len() as f64;

    // Compute scores with causal mask
    let mut scores = vec![vec![f64::NEG_INFINITY; seq_len]; seq_len];
    for i in 0..seq_len {
        for j in 0..=i {
            // Only attend to previous positions
            let dot: f64 = query[i].iter().zip(&key[j]).map(|(q, k)| q * k).sum();
            scores[i][j] = dot / d_k.sqrt();
        }
    }

    let weights = softmax_2d(&scores);

    let d_v = value[0].len();
    let mut output = vec![vec![0.0; d_v]; seq_len];
    for i in 0..seq_len {
        for j in 0..seq_len {
            for k in 0..d_v {
                output[i][k] += weights[i][j] * value[j][k];
            }
        }
    }

    output
}

/// Cross-attention for encoder-decoder models
fn cross_attention(
    query: &[Vec<f64>], // From decoder
    key: &[Vec<f64>],   // From encoder
    value: &[Vec<f64>], // From encoder
) -> Vec<Vec<f64>> {
    let (output, _) = scaled_dot_product_attention(query, key, value);
    output
}

/// Positional Encoding (sinusoidal)
fn positional_encoding(seq_len: usize, d_model: usize) -> Vec<Vec<f64>> {
    (0..seq_len)
        .map(|pos| {
            (0..d_model)
                .map(|i| {
                    let angle = pos as f64 / 10000_f64.powf(2.0 * (i / 2) as f64 / d_model as f64);
                    if i % 2 == 0 {
                        angle.sin()
                    } else {
                        angle.cos()
                    }
                })
                .collect()
        })
        .collect()
}
