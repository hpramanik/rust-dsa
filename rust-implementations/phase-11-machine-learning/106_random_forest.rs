/// Random Forest - Ensemble of Decision Trees
/// Uses bootstrap sampling and feature bagging for robust predictions
use std::collections::HashMap;

fn main() {
    let features = vec![
        vec![0, 0, 0, 0],
        vec![0, 0, 0, 1],
        vec![1, 0, 0, 0],
        vec![2, 1, 0, 0],
        vec![2, 2, 1, 0],
        vec![2, 2, 1, 1],
        vec![1, 2, 1, 1],
        vec![0, 1, 0, 0],
        vec![0, 2, 1, 0],
        vec![2, 1, 1, 0],
        vec![0, 1, 1, 0],
        vec![1, 1, 0, 1],
    ];
    let labels = vec![0, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1];

    println!("Random Forest Classifier");
    println!("========================\n");

    let forest = RandomForest::new(10, 3, 2); // 10 trees, max_depth=3, max_features=2
    let trained = forest.fit(&features, &labels);

    println!("Trained {} trees\n", trained.trees.len());

    println!("Predictions (majority vote):");
    let mut correct = 0;
    for (feat, label) in features.iter().zip(labels.iter()) {
        let (pred, votes) = trained.predict_with_votes(feat);
        let is_correct = pred == *label;
        if is_correct {
            correct += 1;
        }
        println!(
            "{:?} -> {} (votes: {:?}) {}",
            feat,
            pred,
            votes,
            if is_correct { "✓" } else { "✗" }
        );
    }
    println!(
        "\nAccuracy: {:.2}%",
        correct as f64 / features.len() as f64 * 100.0
    );

    // Feature importance
    let importance = trained.feature_importance();
    println!("\nFeature Importance:");
    for (i, imp) in importance.iter().enumerate() {
        println!("  Feature {}: {:.4}", i, imp);
    }
}

struct RandomForest {
    n_trees: usize,
    max_depth: usize,
    max_features: usize,
}

struct TrainedForest {
    trees: Vec<Node>,
    feature_indices: Vec<Vec<usize>>,
    n_features: usize,
}

#[derive(Clone, Debug)]
enum Node {
    Leaf {
        label: usize,
    },
    Split {
        feature: usize,
        threshold: usize,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl RandomForest {
    fn new(n_trees: usize, max_depth: usize, max_features: usize) -> Self {
        RandomForest {
            n_trees,
            max_depth,
            max_features,
        }
    }

    fn fit(&self, features: &[Vec<usize>], labels: &[usize]) -> TrainedForest {
        let n_features = features[0].len();
        let mut trees = Vec::new();
        let mut feature_indices = Vec::new();

        for tree_idx in 0..self.n_trees {
            // Bootstrap sample
            let (sample_f, sample_l) = bootstrap_sample(features, labels, tree_idx);

            // Random feature subset
            let feat_subset = random_features(n_features, self.max_features, tree_idx);

            // Build tree with feature subset
            let tree = build_tree(&sample_f, &sample_l, &feat_subset, self.max_depth);

            trees.push(tree);
            feature_indices.push(feat_subset);
        }

        TrainedForest {
            trees,
            feature_indices,
            n_features,
        }
    }
}

impl TrainedForest {
    fn predict(&self, sample: &[usize]) -> usize {
        self.predict_with_votes(sample).0
    }

    fn predict_with_votes(&self, sample: &[usize]) -> (usize, HashMap<usize, usize>) {
        let mut votes: HashMap<usize, usize> = HashMap::new();

        for (tree, feat_indices) in self.trees.iter().zip(&self.feature_indices) {
            let subset: Vec<usize> = feat_indices.iter().map(|&i| sample[i]).collect();
            let pred = tree_predict(tree, &subset);
            *votes.entry(pred).or_insert(0) += 1;
        }

        let prediction = votes
            .iter()
            .max_by_key(|&(_, v)| v)
            .map(|(&k, _)| k)
            .unwrap_or(0);

        (prediction, votes)
    }

    fn feature_importance(&self) -> Vec<f64> {
        let mut importance = vec![0.0; self.n_features];
        let mut counts = vec![0; self.n_features];

        for (tree, feat_indices) in self.trees.iter().zip(&self.feature_indices) {
            count_feature_splits(tree, feat_indices, &mut importance, &mut counts);
        }

        let total: f64 = importance.iter().sum();
        if total > 0.0 {
            importance.iter_mut().for_each(|v| *v /= total);
        }
        importance
    }
}

fn count_feature_splits(
    node: &Node,
    indices: &[usize],
    importance: &mut [f64],
    counts: &mut [usize],
) {
    if let Node::Split {
        feature,
        left,
        right,
        ..
    } = node
    {
        if *feature < indices.len() {
            let original_feature = indices[*feature];
            importance[original_feature] += 1.0;
            counts[original_feature] += 1;
        }
        count_feature_splits(left, indices, importance, counts);
        count_feature_splits(right, indices, importance, counts);
    }
}

/// Simple seeded pseudo-random for reproducibility
fn simple_random(seed: usize) -> impl FnMut() -> usize {
    let mut state = seed.wrapping_mul(1103515245).wrapping_add(12345);
    move || {
        state = state.wrapping_mul(1103515245).wrapping_add(12345);
        state
    }
}

fn bootstrap_sample(
    features: &[Vec<usize>],
    labels: &[usize],
    seed: usize,
) -> (Vec<Vec<usize>>, Vec<usize>) {
    let n = features.len();
    let mut rng = simple_random(seed * 12345 + 67890);

    let indices: Vec<usize> = (0..n).map(|_| rng() % n).collect();
    (
        indices.iter().map(|&i| features[i].clone()).collect(),
        indices.iter().map(|&i| labels[i]).collect(),
    )
}

fn random_features(n_features: usize, max_features: usize, seed: usize) -> Vec<usize> {
    let mut rng = simple_random(seed * 54321 + 98765);
    let mut selected = Vec::new();
    let mut available: Vec<usize> = (0..n_features).collect();

    for _ in 0..max_features.min(n_features) {
        if available.is_empty() {
            break;
        }
        let idx = rng() % available.len();
        selected.push(available.remove(idx));
    }
    selected.sort();
    selected
}

fn build_tree(
    features: &[Vec<usize>],
    labels: &[usize],
    feat_subset: &[usize],
    max_depth: usize,
) -> Node {
    build_tree_recursive(features, labels, feat_subset, 0, max_depth)
}

fn build_tree_recursive(
    features: &[Vec<usize>],
    labels: &[usize],
    feat_subset: &[usize],
    depth: usize,
    max_depth: usize,
) -> Node {
    if depth >= max_depth || labels.is_empty() || labels.iter().all(|&l| l == labels[0]) {
        return Node::Leaf {
            label: majority_class(labels),
        };
    }

    let subset_features: Vec<Vec<usize>> = features
        .iter()
        .map(|f| feat_subset.iter().map(|&i| f[i]).collect())
        .collect();

    if let Some((best_feat, best_thresh)) = find_best_split(&subset_features, labels) {
        let (lf, ll, rf, rl) = split_data(&subset_features, labels, best_feat, best_thresh);
        if lf.is_empty() || rf.is_empty() {
            return Node::Leaf {
                label: majority_class(labels),
            };
        }
        // Convert back to original feature space for splits
        let (orig_lf, _, orig_rf, _) =
            split_data(features, labels, feat_subset[best_feat], best_thresh);
        Node::Split {
            feature: best_feat,
            threshold: best_thresh,
            left: Box::new(build_tree_recursive(
                &orig_lf,
                &ll,
                feat_subset,
                depth + 1,
                max_depth,
            )),
            right: Box::new(build_tree_recursive(
                &orig_rf,
                &rl,
                feat_subset,
                depth + 1,
                max_depth,
            )),
        }
    } else {
        Node::Leaf {
            label: majority_class(labels),
        }
    }
}

fn majority_class(labels: &[usize]) -> usize {
    let mut counts = HashMap::new();
    for &l in labels {
        *counts.entry(l).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(_, c)| c)
        .map(|(l, _)| l)
        .unwrap_or(0)
}

fn find_best_split(features: &[Vec<usize>], labels: &[usize]) -> Option<(usize, usize)> {
    let mut best = (0.0, None);
    for f in 0..features[0].len() {
        for &thresh in &[0, 1, 2] {
            let (_, ll, _, rl) = split_data(features, labels, f, thresh);
            if !ll.is_empty() && !rl.is_empty() {
                let gain = info_gain(labels, &ll, &rl);
                if gain > best.0 {
                    best = (gain, Some((f, thresh)));
                }
            }
        }
    }
    best.1
}

fn info_gain(all: &[usize], left: &[usize], right: &[usize]) -> f64 {
    let n = all.len() as f64;
    entropy(all)
        - (left.len() as f64 / n) * entropy(left)
        - (right.len() as f64 / n) * entropy(right)
}

fn entropy(labels: &[usize]) -> f64 {
    if labels.is_empty() {
        return 0.0;
    }
    let mut counts = HashMap::new();
    for &l in labels {
        *counts.entry(l).or_insert(0) += 1;
    }
    counts
        .values()
        .map(|&c| {
            let p = c as f64 / labels.len() as f64;
            if p > 0.0 {
                -p * p.log2()
            } else {
                0.0
            }
        })
        .sum()
}

fn split_data(
    features: &[Vec<usize>],
    labels: &[usize],
    f: usize,
    t: usize,
) -> (Vec<Vec<usize>>, Vec<usize>, Vec<Vec<usize>>, Vec<usize>) {
    let (mut lf, mut ll, mut rf, mut rl) = (vec![], vec![], vec![], vec![]);
    for (feat, &label) in features.iter().zip(labels) {
        if feat[f] <= t {
            lf.push(feat.clone());
            ll.push(label);
        } else {
            rf.push(feat.clone());
            rl.push(label);
        }
    }
    (lf, ll, rf, rl)
}

fn tree_predict(node: &Node, sample: &[usize]) -> usize {
    match node {
        Node::Leaf { label } => *label,
        Node::Split {
            feature,
            threshold,
            left,
            right,
        } => {
            if sample[*feature] <= *threshold {
                tree_predict(left, sample)
            } else {
                tree_predict(right, sample)
            }
        }
    }
}
