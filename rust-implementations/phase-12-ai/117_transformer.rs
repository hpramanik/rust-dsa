/// Transformer Block - Core Building Block of Modern LLMs
/// Implements self-attention + feedforward with layer normalization

fn main() {
    println!("Transformer Block");
    println!("=================\n");

    let d_model = 8;
    let n_heads = 2;
    let d_ff = 32;

    let transformer = TransformerBlock::new(d_model, n_heads, d_ff);

    // Sample input: 4 tokens, 8-dim embeddings
    let input = vec![
        vec![1.0, 0.5, 0.0, 0.5, 1.0, 0.5, 0.0, 0.5],
        vec![0.5, 1.0, 0.5, 0.0, 0.5, 1.0, 0.5, 0.0],
        vec![0.0, 0.5, 1.0, 0.5, 0.0, 0.5, 1.0, 0.5],
        vec![0.5, 0.0, 0.5, 1.0, 0.5, 0.0, 0.5, 1.0],
    ];

    println!("Input shape: {}x{}", input.len(), input[0].len());

    let output = transformer.forward(&input);

    println!("Output shape: {}x{}", output.len(), output[0].len());
    println!("\nFirst token transformed:");
    println!("Before: {:?}", &input[0][..4]);
    println!(
        "After:  [{:.3}, {:.3}, {:.3}, {:.3}, ...]",
        output[0][0], output[0][1], output[0][2], output[0][3]
    );

    // Full transformer stack
    println!("\n--- Transformer Encoder Stack ---");
    let encoder = TransformerEncoder::new(d_model, n_heads, d_ff, 3);
    let encoded = encoder.forward(&input);
    println!("Encoded shape: {}x{}", encoded.len(), encoded[0].len());
}

/// Layer Normalization
struct LayerNorm {
    gamma: Vec<f64>,
    beta: Vec<f64>,
    eps: f64,
}

impl LayerNorm {
    fn new(d_model: usize) -> Self {
        LayerNorm {
            gamma: vec![1.0; d_model],
            beta: vec![0.0; d_model],
            eps: 1e-6,
        }
    }

    fn forward(&self, x: &[Vec<f64>]) -> Vec<Vec<f64>> {
        x.iter()
            .map(|row| {
                let mean: f64 = row.iter().sum::<f64>() / row.len() as f64;
                let var: f64 =
                    row.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / row.len() as f64;
                let std = (var + self.eps).sqrt();

                row.iter()
                    .zip(&self.gamma)
                    .zip(&self.beta)
                    .map(|((&x, &g), &b)| g * (x - mean) / std + b)
                    .collect()
            })
            .collect()
    }
}

/// Feed-Forward Network
struct FeedForward {
    w1: Vec<Vec<f64>>, // [d_ff, d_model]
    b1: Vec<f64>,
    w2: Vec<Vec<f64>>, // [d_model, d_ff]
    b2: Vec<f64>,
}

impl FeedForward {
    fn new(d_model: usize, d_ff: usize) -> Self {
        FeedForward {
            w1: init_matrix(d_ff, d_model, 0.1),
            b1: vec![0.0; d_ff],
            w2: init_matrix(d_model, d_ff, 0.1),
            b2: vec![0.0; d_model],
        }
    }

    /// FFN(x) = ReLU(xW₁ + b₁)W₂ + b₂
    fn forward(&self, x: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let d_ff = self.b1.len();
        let d_model = self.b2.len();

        x.iter()
            .map(|row| {
                // First layer with ReLU
                let hidden: Vec<f64> = (0..d_ff)
                    .map(|i| {
                        let z: f64 = row.iter().zip(&self.w1[i]).map(|(x, w)| x * w).sum::<f64>()
                            + self.b1[i];
                        z.max(0.0) // ReLU
                    })
                    .collect();

                // Second layer
                (0..d_model)
                    .map(|i| {
                        hidden
                            .iter()
                            .zip(&self.w2[i])
                            .map(|(h, w)| h * w)
                            .sum::<f64>()
                            + self.b2[i]
                    })
                    .collect()
            })
            .collect()
    }
}

/// Multi-Head Self-Attention (simplified)
struct MultiHeadSelfAttention {
    n_heads: usize,
    d_k: usize,
    d_model: usize,
}

impl MultiHeadSelfAttention {
    fn new(d_model: usize, n_heads: usize) -> Self {
        MultiHeadSelfAttention {
            n_heads,
            d_k: d_model / n_heads,
            d_model,
        }
    }

    fn forward(&self, x: &[Vec<f64>]) -> Vec<Vec<f64>> {
        // Simplified: just compute self-attention
        let (output, _) = scaled_dot_product_attention(x, x, x);
        output
    }
}

/// Transformer Block: LayerNorm -> Attention -> Residual -> LayerNorm -> FFN -> Residual
struct TransformerBlock {
    attention: MultiHeadSelfAttention,
    ff: FeedForward,
    norm1: LayerNorm,
    norm2: LayerNorm,
}

impl TransformerBlock {
    fn new(d_model: usize, n_heads: usize, d_ff: usize) -> Self {
        TransformerBlock {
            attention: MultiHeadSelfAttention::new(d_model, n_heads),
            ff: FeedForward::new(d_model, d_ff),
            norm1: LayerNorm::new(d_model),
            norm2: LayerNorm::new(d_model),
        }
    }

    fn forward(&self, x: &[Vec<f64>]) -> Vec<Vec<f64>> {
        // Pre-norm architecture (more stable training)

        // 1. Self-attention with residual
        let normed1 = self.norm1.forward(x);
        let attended = self.attention.forward(&normed1);
        let residual1 = add_tensors(x, &attended);

        // 2. Feed-forward with residual
        let normed2 = self.norm2.forward(&residual1);
        let ff_out = self.ff.forward(&normed2);
        let output = add_tensors(&residual1, &ff_out);

        output
    }
}

/// Transformer Encoder (stack of blocks)
struct TransformerEncoder {
    blocks: Vec<TransformerBlock>,
    final_norm: LayerNorm,
}

impl TransformerEncoder {
    fn new(d_model: usize, n_heads: usize, d_ff: usize, n_layers: usize) -> Self {
        TransformerEncoder {
            blocks: (0..n_layers)
                .map(|_| TransformerBlock::new(d_model, n_heads, d_ff))
                .collect(),
            final_norm: LayerNorm::new(d_model),
        }
    }

    fn forward(&self, x: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let mut hidden = x.to_vec();
        for block in &self.blocks {
            hidden = block.forward(&hidden);
        }
        self.final_norm.forward(&hidden)
    }
}

/// Transformer Decoder Block (with causal mask)
struct TransformerDecoderBlock {
    self_attention: MultiHeadSelfAttention,
    cross_attention: MultiHeadSelfAttention,
    ff: FeedForward,
    norm1: LayerNorm,
    norm2: LayerNorm,
    norm3: LayerNorm,
}

impl TransformerDecoderBlock {
    fn new(d_model: usize, n_heads: usize, d_ff: usize) -> Self {
        TransformerDecoderBlock {
            self_attention: MultiHeadSelfAttention::new(d_model, n_heads),
            cross_attention: MultiHeadSelfAttention::new(d_model, n_heads),
            ff: FeedForward::new(d_model, d_ff),
            norm1: LayerNorm::new(d_model),
            norm2: LayerNorm::new(d_model),
            norm3: LayerNorm::new(d_model),
        }
    }

    fn forward(&self, x: &[Vec<f64>], encoder_output: &[Vec<f64>]) -> Vec<Vec<f64>> {
        // Masked self-attention
        let normed1 = self.norm1.forward(x);
        let self_attn = masked_attention(&normed1, &normed1, &normed1);
        let residual1 = add_tensors(x, &self_attn);

        // Cross-attention with encoder output
        let normed2 = self.norm2.forward(&residual1);
        let (cross_attn, _) =
            scaled_dot_product_attention(&normed2, encoder_output, encoder_output);
        let residual2 = add_tensors(&residual1, &cross_attn);

        // Feed-forward
        let normed3 = self.norm3.forward(&residual2);
        let ff_out = self.ff.forward(&normed3);
        add_tensors(&residual2, &ff_out)
    }
}

// Helper functions
fn add_tensors(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    a.iter()
        .zip(b.iter())
        .map(|(ra, rb)| ra.iter().zip(rb.iter()).map(|(x, y)| x + y).collect())
        .collect()
}

fn scaled_dot_product_attention(
    q: &[Vec<f64>],
    k: &[Vec<f64>],
    v: &[Vec<f64>],
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let seq_len = q.len();
    let d_k = k[0].len() as f64;

    let mut scores = vec![vec![0.0; seq_len]; seq_len];
    for i in 0..seq_len {
        for j in 0..seq_len {
            scores[i][j] = q[i].iter().zip(&k[j]).map(|(a, b)| a * b).sum::<f64>() / d_k.sqrt();
        }
    }

    let weights = softmax_2d(&scores);
    let output = mat_mul_weights(&weights, v);
    (output, weights)
}

fn masked_attention(q: &[Vec<f64>], k: &[Vec<f64>], v: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let seq_len = q.len();
    let d_k = k[0].len() as f64;

    let mut scores = vec![vec![f64::NEG_INFINITY; seq_len]; seq_len];
    for i in 0..seq_len {
        for j in 0..=i {
            scores[i][j] = q[i].iter().zip(&k[j]).map(|(a, b)| a * b).sum::<f64>() / d_k.sqrt();
        }
    }

    let weights = softmax_2d(&scores);
    mat_mul_weights(&weights, v)
}

fn softmax_2d(x: &[Vec<f64>]) -> Vec<Vec<f64>> {
    x.iter()
        .map(|row| {
            let max = row.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let exp: Vec<f64> = row.iter().map(|v| (v - max).exp()).collect();
            let sum: f64 = exp.iter().sum();
            exp.iter().map(|e| e / sum).collect()
        })
        .collect()
}

fn mat_mul_weights(weights: &[Vec<f64>], v: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d = v[0].len();
    weights
        .iter()
        .map(|w_row| {
            (0..d)
                .map(|k| w_row.iter().zip(v.iter()).map(|(w, vi)| w * vi[k]).sum())
                .collect()
        })
        .collect()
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
