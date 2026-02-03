import { Algorithm } from '@/lib/types';

export const phase11Algorithms: Algorithm[] = [
  { id: 'linear-regression', number: 101, title: 'Linear Regression',
    definition: `Linear Regression finds the best-fit line through data points by minimizing the sum of squared errors. It's the foundation of many machine learning models.`,
    realWorldApplications: ['House price prediction', 'Stock price forecasting', 'Sales trend analysis'],
    problemStatement: 'Fit a line to data points to predict continuous values.',
    logic: 'Minimize squared error between predicted and actual values.', rustFocus: 'ndarray Crate', rustFeatureDetails: 'Use ndarray for matrix operations. Implement gradient descent with iterators.', visualizationType: 'custom', complexity: { time: 'O(n × iterations)', space: 'O(n)' },
    code: `fn gradient_descent(x: &[f64], y: &[f64], lr: f64, epochs: usize) -> (f64, f64) {
    let (mut m, mut b) = (0.0, 0.0);
    let n = x.len() as f64;
    for _ in 0..epochs {
        let predictions: Vec<f64> = x.iter().map(|xi| m * xi + b).collect();
        let dm = -2.0/n * x.iter().zip(y.iter().zip(&predictions))
            .map(|(xi, (yi, pred))| xi * (yi - pred)).sum::<f64>();
        let db = -2.0/n * y.iter().zip(&predictions)
            .map(|(yi, pred)| yi - pred).sum::<f64>();
        m -= lr * dm;
        b -= lr * db;
    }
    (m, b)
}`,
    steps: [{ id: 's1', description: 'Compute gradients and update weights', codeLineHighlight: [5, 6, 7, 8], visualState: { data: { slope: 2.3, intercept: 1.5 } } }],
  },
  { id: 'logistic-regression', number: 102, title: 'Logistic Regression',
    definition: `Logistic Regression uses the sigmoid function to model binary classification problems, outputting probabilities between 0 and 1.`,
    realWorldApplications: ['Spam detection', 'Disease diagnosis', 'Credit risk assessment'],
    problemStatement: 'Classify data into two categories using probability estimation.',
    logic: 'Apply sigmoid to linear combination for probability output.', rustFocus: 'Sigmoid & CrossEntropy', rustFeatureDetails: 'Implement sigmoid with f64::exp(). Use log loss for optimization.', visualizationType: 'custom', complexity: { time: 'O(n × iterations)', space: 'O(n)' },
    code: `fn sigmoid(x: f64) -> f64 { 1.0 / (1.0 + (-x).exp()) }

fn predict(weights: &[f64], x: &[f64]) -> f64 {
    sigmoid(weights.iter().zip(x).map(|(w, xi)| w * xi).sum())
}`,
    steps: [{ id: 's1', description: 'Apply sigmoid to weighted sum', codeLineHighlight: [1, 4], visualState: { data: { probability: 0.87 } } }],
  },
  { id: 'knn', number: 103, title: 'K-Nearest Neighbors',
    definition: `KNN classifies a point based on the majority class of its k nearest neighbors. It's a lazy learning algorithm requiring no training phase.`,
    realWorldApplications: ['Recommendation systems', 'Image classification', 'Anomaly detection'],
    problemStatement: 'Classify data points based on their nearest neighbors.',
    logic: 'Find k nearest points and vote on class label.', rustFocus: 'BinaryHeap for Top-K', rustFeatureDetails: 'Use BinaryHeap with Reverse for efficient k-smallest distances.', visualizationType: 'custom', complexity: { time: 'O(n × d)', space: 'O(k)' },
    code: `fn knn(train: &[(Vec<f64>, usize)], test: &[f64], k: usize) -> usize {
    let mut heap = BinaryHeap::new();
    for (point, label) in train {
        let dist = euclidean_distance(test, point);
        heap.push((Reverse(OrderedFloat(dist)), *label));
    }
    let votes: Vec<_> = (0..k).filter_map(|_| heap.pop()).collect();
    mode(&votes.iter().map(|(_, l)| *l).collect::<Vec<_>>())
}`,
    steps: [{ id: 's1', description: 'Compute distances and find k nearest', codeLineHighlight: [3, 4, 5], visualState: { data: { k: 5, prediction: 1 } } }],
  },
  { id: 'kmeans', number: 104, title: 'K-Means Clustering',
    definition: `K-Means partitions data into k clusters by iteratively assigning points to the nearest centroid and updating centroids to cluster means.`,
    realWorldApplications: ['Customer segmentation', 'Image compression', 'Document clustering'],
    problemStatement: 'Partition data into k clusters without labels.',
    logic: 'Assign points to nearest centroid, update centroids, repeat.', rustFocus: 'Iterative Refinement', rustFeatureDetails: 'Use vectors of vectors for clusters. Compute centroids with iterator averages.', visualizationType: 'custom', complexity: { time: 'O(n × k × iterations)', space: 'O(n + k)' },
    code: `fn kmeans(data: &[Vec<f64>], k: usize, max_iter: usize) -> Vec<usize> {
    let mut centroids = init_centroids(data, k);
    let mut assignments = vec![0; data.len()];
    for _ in 0..max_iter {
        // Assign points to nearest centroid
        for (i, point) in data.iter().enumerate() {
            assignments[i] = nearest_centroid(point, &centroids);
        }
        // Update centroids
        centroids = compute_centroids(data, &assignments, k);
    }
    assignments
}`,
    steps: [{ id: 's1', description: 'Assign and update centroids iteratively', codeLineHighlight: [5, 6, 7, 9], visualState: { data: { clusters: 3, iterations: 10 } } }],
  },
  { id: 'decision-tree', number: 105, title: 'Decision Tree',
    definition: `Decision Trees recursively split data on feature thresholds to create a tree of decisions. Each leaf represents a class label or value.`,
    realWorldApplications: ['Medical diagnosis', 'Loan approval', 'Fraud detection'],
    problemStatement: 'Build a tree that splits data to maximize information gain.',
    logic: 'Recursively split on best feature using information gain.', rustFocus: 'Recursive Enums', rustFeatureDetails: 'Use Box<Node> for recursive tree structure. Pattern match for traversal.', visualizationType: 'custom', complexity: { time: 'O(n × m × log n)', space: 'O(tree_size)' },
    code: `enum Node {
    Leaf(usize),  // Class label
    Split { feature: usize, threshold: f64, left: Box<Node>, right: Box<Node> }
}

fn predict(node: &Node, sample: &[f64]) -> usize {
    match node {
        Node::Leaf(class) => *class,
        Node::Split { feature, threshold, left, right } =>
            if sample[*feature] <= *threshold { predict(left, sample) }
            else { predict(right, sample) }
    }
}`,
    steps: [{ id: 's1', description: 'Pattern match for tree traversal', codeLineHighlight: [7, 8, 9, 10, 11], visualState: { data: { depth: 4, nodes: 15 } } }],
  },
  { id: 'random-forest', number: 106, title: 'Random Forest',
    definition: `Random Forest is an ensemble of decision trees, each trained on a random subset of data and features. Final prediction is the majority vote.`,
    realWorldApplications: ['Credit scoring', 'Species classification', 'Stock movement prediction'],
    problemStatement: 'Combine multiple decision trees for robust predictions.',
    logic: 'Train multiple trees on random subsets, aggregate votes.', rustFocus: 'Rayon for Parallelism', rustFeatureDetails: 'Use rayon::par_iter() to train trees in parallel. Collect with into_par_iter().', visualizationType: 'custom', complexity: { time: 'O(n_trees × n × m × log n)', space: 'O(forest_size)' },
    code: `fn random_forest(data: &[Sample], n_trees: usize) -> Vec<Node> {
    (0..n_trees)
        .into_par_iter()
        .map(|_| {
            let sample = bootstrap_sample(data);
            build_tree(&sample, max_features)
        })
        .collect()
}`,
    steps: [{ id: 's1', description: 'Parallel tree training with rayon', codeLineHighlight: [2, 3, 4, 5, 6], visualState: { data: { trees: 100 } } }],
  },
  { id: 'naive-bayes', number: 107, title: 'Naive Bayes',
    definition: `Naive Bayes uses Bayes' theorem with the "naive" assumption that features are independent. It's fast and effective for text classification.`,
    realWorldApplications: ['Spam filtering', 'Sentiment analysis', 'Document categorization'],
    problemStatement: 'Classify using probabilistic feature independence assumption.',
    logic: 'Compute P(class|features) using Bayes theorem.', rustFocus: 'HashMap for Probabilities', rustFeatureDetails: 'Store conditional probabilities in HashMap. Use log probabilities to avoid underflow.', visualizationType: 'custom', complexity: { time: 'O(n × d)', space: 'O(classes × features)' },
    code: `struct NaiveBayes {
    class_probs: HashMap<usize, f64>,
    feature_probs: HashMap<(usize, usize, usize), f64>, // (class, feature, value)
}

fn predict(&self, features: &[usize]) -> usize {
    self.class_probs.keys()
        .max_by_key(|&&c| OrderedFloat(self.log_probability(c, features)))
        .copied().unwrap()
}`,
    steps: [{ id: 's1', description: 'Compute log probabilities per class', codeLineHighlight: [6, 7, 8], visualState: { data: { classes: 2 } } }],
  },
  { id: 'svm', number: 108, title: 'Support Vector Machine',
    definition: `SVM finds the hyperplane that maximizes the margin between classes. Kernel tricks allow nonlinear decision boundaries.`,
    realWorldApplications: ['Image recognition', 'Text categorization', 'Bioinformatics'],
    problemStatement: 'Find the optimal separating hyperplane with maximum margin.',
    logic: 'Maximize margin between support vectors of different classes.', rustFocus: 'Kernel Functions', rustFeatureDetails: 'Implement kernels as closures: Fn(&[f64], &[f64]) -> f64.', visualizationType: 'custom', complexity: { time: 'O(n² to n³)', space: 'O(n)' },
    code: `fn rbf_kernel(gamma: f64) -> impl Fn(&[f64], &[f64]) -> f64 {
    move |x, y| {
        let sq_dist: f64 = x.iter().zip(y).map(|(a, b)| (a - b).powi(2)).sum();
        (-gamma * sq_dist).exp()
    }
}`,
    steps: [{ id: 's1', description: 'RBF kernel as closure', codeLineHighlight: [1, 2, 3, 4, 5], visualState: { data: { gamma: 0.5, support_vectors: 23 } } }],
  },
  { id: 'pca', number: 109, title: 'Principal Component Analysis',
    definition: `PCA reduces dimensionality by finding orthogonal axes (principal components) that capture maximum variance in the data.`,
    realWorldApplications: ['Face recognition', 'Data visualization', 'Noise reduction'],
    problemStatement: 'Reduce dimensions while preserving maximum variance.',
    logic: 'Compute eigenvectors of covariance matrix, project data.', rustFocus: 'nalgebra Crate', rustFeatureDetails: 'Use nalgebra for matrix operations and eigendecomposition.', visualizationType: 'custom', complexity: { time: 'O(d³)', space: 'O(n × d)' },
    code: `fn pca(data: &DMatrix<f64>, n_components: usize) -> DMatrix<f64> {
    let centered = center_data(data);
    let cov = covariance_matrix(&centered);
    let eigen = cov.symmetric_eigen();
    let top_k = select_top_k_eigenvectors(&eigen, n_components);
    centered * top_k
}`,
    steps: [{ id: 's1', description: 'Compute eigendecomposition of covariance', codeLineHighlight: [3, 4, 5], visualState: { data: { components: 2 } } }],
  },
  { id: 'gradient-descent', number: 110, title: 'Gradient Descent Variants',
    definition: `Gradient descent optimizes functions by moving in the direction of steepest descent. Variants include SGD, momentum, and Adam.`,
    realWorldApplications: ['Neural network training', 'Model optimization', 'Hyperparameter tuning'],
    problemStatement: 'Optimize model parameters by following the gradient.',
    logic: 'Update parameters in the opposite direction of gradient.', rustFocus: 'Trait for Optimizers', rustFeatureDetails: 'Define Optimizer trait with step() method. Implement for SGD, Adam, etc.', visualizationType: 'custom', complexity: { time: 'O(iterations × params)', space: 'O(params)' },
    code: `trait Optimizer {
    fn step(&mut self, params: &mut [f64], grads: &[f64]);
}

struct Adam { lr: f64, beta1: f64, beta2: f64, m: Vec<f64>, v: Vec<f64>, t: usize }

impl Optimizer for Adam {
    fn step(&mut self, params: &mut [f64], grads: &[f64]) {
        self.t += 1;
        for i in 0..params.len() {
            self.m[i] = self.beta1 * self.m[i] + (1.0 - self.beta1) * grads[i];
            self.v[i] = self.beta2 * self.v[i] + (1.0 - self.beta2) * grads[i].powi(2);
            // Bias correction and update...
        }
    }
}`,
    steps: [{ id: 's1', description: 'Optimizer trait with Adam implementation', codeLineHighlight: [1, 2, 7, 8, 9, 10, 11, 12], visualState: { data: { learning_rate: 0.001 } } }],
  },
];
