import { Algorithm } from '@/lib/types';

export const phase12Algorithms: Algorithm[] = [
  { id: 'perceptron', number: 111, title: 'Perceptron',
    definition: `The Perceptron is the simplest neural network, a single neuron that learns a linear decision boundary through iterative weight updates.`,
    realWorldApplications: ['Binary classification', 'Edge detection in images', 'Simple logic gates'],
    problemStatement: 'Train a single neuron to classify linearly separable data.',
    logic: 'Update weights when prediction is wrong: w += lr * (y - pred) * x.', rustFocus: 'Dot Product with Iterators', rustFeatureDetails: 'Use iter().zip() for dot products. Clean functional style for forward pass.', visualizationType: 'custom', complexity: { time: 'O(n × d × epochs)', space: 'O(d)' },
    code: `struct Perceptron { weights: Vec<f64>, bias: f64, lr: f64 }

impl Perceptron {
    fn predict(&self, x: &[f64]) -> i32 {
        let sum: f64 = self.weights.iter().zip(x).map(|(w, xi)| w * xi).sum();
        if sum + self.bias > 0.0 { 1 } else { -1 }
    }
    
    fn train(&mut self, x: &[f64], y: i32) {
        let pred = self.predict(x);
        if pred != y {
            for (w, xi) in self.weights.iter_mut().zip(x) {
                *w += self.lr * (y - pred) as f64 * xi;
            }
            self.bias += self.lr * (y - pred) as f64;
        }
    }
}`,
    steps: [{ id: 's1', description: 'Update weights on misclassification', codeLineHighlight: [11, 12, 13], visualState: { data: { weights: [0.5, -0.3], bias: 0.1 } } }],
  },
  { id: 'mlp', number: 112, title: 'Multi-Layer Perceptron',
    definition: `MLP is a feedforward neural network with one or more hidden layers. Uses backpropagation to learn complex non-linear patterns.`,
    realWorldApplications: ['Digit recognition', 'Function approximation', 'Feature learning'],
    problemStatement: 'Build a neural network with hidden layers for complex classification.',
    logic: 'Forward pass through layers, backpropagate errors, update weights.', rustFocus: 'Matrix Operations', rustFeatureDetails: 'Use nalgebra or ndarray for matrix multiplication in layers.', visualizationType: 'custom', complexity: { time: 'O(n × layers × neurons²)', space: 'O(weights)' },
    code: `struct MLP {
    layers: Vec<DMatrix<f64>>,
    biases: Vec<DVector<f64>>,
}

impl MLP {
    fn forward(&self, mut x: DVector<f64>) -> DVector<f64> {
        for (weights, bias) in self.layers.iter().zip(&self.biases) {
            x = (weights * x + bias).map(|v| relu(v));
        }
        x
    }
}

fn relu(x: f64) -> f64 { x.max(0.0) }`,
    steps: [{ id: 's1', description: 'Forward pass with ReLU activation', codeLineHighlight: [7, 8, 9], visualState: { data: { layers: [784, 128, 10] } } }],
  },
  { id: 'backpropagation', number: 113, title: 'Backpropagation',
    definition: `Backpropagation computes gradients by applying chain rule backwards through the network. It's the key algorithm for training neural networks.`,
    realWorldApplications: ['Training deep networks', 'Gradient computation', 'Optimization'],
    problemStatement: 'Compute gradients for all weights in a neural network.',
    logic: 'Apply chain rule backwards: δ = δ_next × W^T ⊙ f\'(z).', rustFocus: 'Reversed Iteration', rustFeatureDetails: 'Use .rev() on iterators to process layers backwards.', visualizationType: 'custom', complexity: { time: 'O(n × weights)', space: 'O(activations)' },
    code: `fn backprop(&mut self, x: &[f64], target: &[f64]) -> Vec<Vec<f64>> {
    let activations = self.forward_with_cache(x);
    let mut gradients = Vec::new();
    let mut delta = output_error(&activations.last().unwrap(), target);
    
    for (i, (layer, act)) in self.layers.iter().zip(&activations).enumerate().rev() {
        gradients.push(compute_gradient(&delta, act));
        if i > 0 {
            delta = layer.transpose() * delta * derivative(&activations[i-1]);
        }
    }
    gradients.reverse();
    gradients
}`,
    steps: [{ id: 's1', description: 'Backward pass with .rev() iterator', codeLineHighlight: [6, 7, 8, 9], visualState: { data: { layer: 'hidden' } } }],
  },
  { id: 'cnn-convolution', number: 114, title: 'Convolution Operation',
    definition: `Convolution slides a kernel over input data, computing dot products at each position. It's the core operation in CNNs for detecting features.`,
    realWorldApplications: ['Image recognition', 'Object detection', 'Edge detection'],
    problemStatement: 'Apply a kernel to an image to extract features.',
    logic: 'Slide kernel over image, compute weighted sums at each position.', rustFocus: 'Nested Loops with Bounds', rustFeatureDetails: 'Careful index arithmetic for convolution. Use chunks() for row processing.', visualizationType: 'matrix', complexity: { time: 'O(n × m × k²)', space: 'O(output_size)' },
    code: `fn convolve2d(input: &[Vec<f64>], kernel: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let (h, w) = (input.len(), input[0].len());
    let (kh, kw) = (kernel.len(), kernel[0].len());
    let mut output = vec![vec![0.0; w - kw + 1]; h - kh + 1];
    
    for i in 0..output.len() {
        for j in 0..output[0].len() {
            output[i][j] = (0..kh).flat_map(|ki| (0..kw).map(move |kj| 
                input[i + ki][j + kj] * kernel[ki][kj]
            )).sum();
        }
    }
    output
}`,
    steps: [{ id: 's1', description: 'Nested iteration for convolution', codeLineHighlight: [6, 7, 8, 9, 10], visualState: { data: { kernel_size: 3 } } }],
  },
  { id: 'rnn-cell', number: 115, title: 'Recurrent Neural Network',
    definition: `RNNs process sequential data by maintaining hidden state that gets updated at each timestep. Useful for sequence modeling tasks.`,
    realWorldApplications: ['Language modeling', 'Time series prediction', 'Speech recognition'],
    problemStatement: 'Process sequences while maintaining memory of past inputs.',
    logic: 'h_t = tanh(W_hh × h_{t-1} + W_xh × x_t).', rustFocus: 'State Threading', rustFeatureDetails: 'Pass mutable hidden state through sequence. Use fold() for sequential processing.', visualizationType: 'custom', complexity: { time: 'O(seq_len × hidden²)', space: 'O(hidden)' },
    code: `struct RNNCell {
    w_xh: DMatrix<f64>,
    w_hh: DMatrix<f64>,
    b_h: DVector<f64>,
}

impl RNNCell {
    fn forward(&self, x: &DVector<f64>, h: &DVector<f64>) -> DVector<f64> {
        (&self.w_xh * x + &self.w_hh * h + &self.b_h).map(|v| v.tanh())
    }
}

fn process_sequence(cell: &RNNCell, inputs: &[DVector<f64>]) -> Vec<DVector<f64>> {
    inputs.iter().fold(
        (vec![], DVector::zeros(HIDDEN_SIZE)),
        |(mut outputs, h), x| {
            let new_h = cell.forward(x, &h);
            outputs.push(new_h.clone());
            (outputs, new_h)
        }
    ).0
}`,
    steps: [{ id: 's1', description: 'fold() for sequential state updates', codeLineHighlight: [13, 14, 15, 16, 17, 18, 19, 20], visualState: { data: { timesteps: 10 } } }],
  },
  { id: 'attention', number: 116, title: 'Attention Mechanism',
    definition: `Attention allows models to focus on relevant parts of input. It computes weighted sums where weights are based on query-key similarity.`,
    realWorldApplications: ['Machine translation', 'Image captioning', 'Question answering'],
    problemStatement: 'Compute context-aware representations using learned attention weights.',
    logic: 'Attention(Q,K,V) = softmax(QK^T / √d_k) × V.', rustFocus: 'Broadcasting with ndarray', rustFeatureDetails: 'Efficient matrix operations for QKV attention. Use softmax along axis.', visualizationType: 'matrix', complexity: { time: 'O(n² × d)', space: 'O(n²)' },
    code: `fn attention(q: &Array2<f64>, k: &Array2<f64>, v: &Array2<f64>) -> Array2<f64> {
    let d_k = k.ncols() as f64;
    let scores = q.dot(&k.t()) / d_k.sqrt();
    let weights = softmax_rows(&scores);
    weights.dot(v)
}

fn softmax_rows(x: &Array2<f64>) -> Array2<f64> {
    let max = x.map_axis(Axis(1), |row| row.iter().cloned().reduce(f64::max).unwrap());
    let exp = (x - &max.insert_axis(Axis(1))).mapv(f64::exp);
    let sum = exp.sum_axis(Axis(1)).insert_axis(Axis(1));
    exp / sum
}`,
    steps: [{ id: 's1', description: 'Scaled dot-product attention', codeLineHighlight: [2, 3, 4, 5], visualState: { data: { attention_heads: 8 } } }],
  },
  { id: 'transformer-block', number: 117, title: 'Transformer Block',
    definition: `A Transformer block combines multi-head attention with feedforward layers and layer normalization. It's the building block of modern LLMs.`,
    realWorldApplications: ['GPT/BERT models', 'Language translation', 'Text generation'],
    problemStatement: 'Build a self-attention block with residual connections.',
    logic: 'LayerNorm(x + MultiHeadAttention(x)) → FFN → LayerNorm.', rustFocus: 'Struct Composition', rustFeatureDetails: 'Compose layers as struct fields. Implement forward() method for the block.', visualizationType: 'custom', complexity: { time: 'O(n² × d)', space: 'O(n × d)' },
    code: `struct TransformerBlock {
    attention: MultiHeadAttention,
    ff: FeedForward,
    norm1: LayerNorm,
    norm2: LayerNorm,
}

impl TransformerBlock {
    fn forward(&self, x: &Array2<f64>) -> Array2<f64> {
        // Self-attention with residual
        let attended = self.norm1.forward(&(x + &self.attention.forward(x)));
        // Feedforward with residual
        self.norm2.forward(&(&attended + &self.ff.forward(&attended)))
    }
}`,
    steps: [{ id: 's1', description: 'Attention + FFN with residuals', codeLineHighlight: [9, 10, 11, 12, 13], visualState: { data: { d_model: 512 } } }],
  },
  { id: 'minimax', number: 118, title: 'Minimax Algorithm',
    definition: `Minimax is a decision algorithm for two-player games. It explores all possible moves, assuming the opponent plays optimally.`,
    realWorldApplications: ['Chess engines', 'Tic-tac-toe AI', 'Game playing'],
    problemStatement: 'Find the optimal move in a zero-sum game tree.',
    logic: 'Maximize your score, minimize opponent\'s. Recursively evaluate.', rustFocus: 'Recursive Game Trees', rustFeatureDetails: 'Use enum for game state. Pattern match for terminal conditions.', visualizationType: 'custom', complexity: { time: 'O(b^d)', space: 'O(d)' },
    code: `fn minimax(state: &GameState, depth: usize, is_max: bool) -> i32 {
    if depth == 0 || state.is_terminal() {
        return state.evaluate();
    }
    
    if is_max {
        state.get_moves().iter()
            .map(|m| minimax(&state.apply(m), depth - 1, false))
            .max().unwrap_or(i32::MIN)
    } else {
        state.get_moves().iter()
            .map(|m| minimax(&state.apply(m), depth - 1, true))
            .min().unwrap_or(i32::MAX)
    }
}`,
    steps: [{ id: 's1', description: 'Recursive max/min evaluation', codeLineHighlight: [6, 7, 8, 9, 10, 11, 12, 13], visualState: { data: { depth: 5, nodes_explored: 1000 } } }],
  },
  { id: 'alpha-beta', number: 119, title: 'Alpha-Beta Pruning',
    definition: `Alpha-Beta pruning optimizes Minimax by eliminating branches that cannot affect the final decision, dramatically reducing search space.`,
    realWorldApplications: ['Chess AI optimization', 'Game tree search', 'Decision making'],
    problemStatement: 'Prune the game tree to speed up minimax search.',
    logic: 'Prune when α ≥ β (no better move possible).', rustFocus: 'Early Return with ?', rustFeatureDetails: 'Use early returns for pruning. Track alpha/beta bounds through recursion.', visualizationType: 'custom', complexity: { time: 'O(b^(d/2)) best case', space: 'O(d)' },
    code: `fn alpha_beta(state: &GameState, depth: usize, mut alpha: i32, mut beta: i32, is_max: bool) -> i32 {
    if depth == 0 || state.is_terminal() {
        return state.evaluate();
    }
    
    for m in state.get_moves() {
        let score = alpha_beta(&state.apply(&m), depth - 1, alpha, beta, !is_max);
        if is_max {
            alpha = alpha.max(score);
            if alpha >= beta { return alpha; }  // β cutoff
        } else {
            beta = beta.min(score);
            if alpha >= beta { return beta; }   // α cutoff
        }
    }
    if is_max { alpha } else { beta }
}`,
    steps: [{ id: 's1', description: 'Prune when alpha >= beta', codeLineHighlight: [9, 10, 12, 13], visualState: { data: { pruned: 500 } } }],
  },
  { id: 'mcts', number: 120, title: 'Monte Carlo Tree Search',
    definition: `MCTS builds a game tree by random simulations, balancing exploration and exploitation. Used by AlphaGo and modern game AI.`,
    realWorldApplications: ['AlphaGo', 'Game AI', 'Planning under uncertainty'],
    problemStatement: 'Find good moves through simulation and tree exploration.',
    logic: 'Select → Expand → Simulate → Backpropagate.', rustFocus: 'Tree with Interior Mutability', rustFeatureDetails: 'Use Rc<RefCell<Node>> for mutable tree during MCTS. Update stats on backprop.', visualizationType: 'custom', complexity: { time: 'O(simulations × depth)', space: 'O(tree_size)' },
    code: `struct MCTSNode {
    state: GameState,
    visits: usize,
    value: f64,
    children: Vec<Rc<RefCell<MCTSNode>>>,
}

fn ucb1(node: &MCTSNode, parent_visits: usize) -> f64 {
    if node.visits == 0 { return f64::INFINITY; }
    node.value / node.visits as f64 + 
        (2.0 * (parent_visits as f64).ln() / node.visits as f64).sqrt()
}

fn mcts(root: Rc<RefCell<MCTSNode>>, simulations: usize) -> GameState {
    for _ in 0..simulations {
        let leaf = select(&root);
        let new_node = expand(&leaf);
        let result = simulate(&new_node.borrow().state);
        backpropagate(&new_node, result);
    }
    best_child(&root).borrow().state.clone()
}`,
    steps: [{ id: 's1', description: 'UCB1 for exploration-exploitation balance', codeLineHighlight: [8, 9, 10, 11], visualState: { data: { simulations: 10000 } } }],
  },
];
