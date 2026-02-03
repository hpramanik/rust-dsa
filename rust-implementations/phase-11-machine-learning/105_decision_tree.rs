/// Decision Tree - Classification with Information Gain
/// Recursively splits data to maximize information gain

fn main() {
    // Dataset: [Outlook, Temp, Humidity, Wind] -> Play Tennis?
    // Encoded as numeric values
    let features = vec![
        vec![0, 0, 0, 0], // Sunny, Hot, High, Weak -> No
        vec![0, 0, 0, 1], // Sunny, Hot, High, Strong -> No
        vec![1, 0, 0, 0], // Overcast, Hot, High, Weak -> Yes
        vec![2, 1, 0, 0], // Rain, Mild, High, Weak -> Yes
        vec![2, 2, 1, 0], // Rain, Cool, Normal, Weak -> Yes
        vec![2, 2, 1, 1], // Rain, Cool, Normal, Strong -> No
        vec![1, 2, 1, 1], // Overcast, Cool, Normal, Strong -> Yes
        vec![0, 1, 0, 0], // Sunny, Mild, High, Weak -> No
        vec![0, 2, 1, 0], // Sunny, Cool, Normal, Weak -> Yes
        vec![2, 1, 1, 0], // Rain, Mild, Normal, Weak -> Yes
    ];
    let labels = vec![0, 0, 1, 1, 1, 0, 1, 0, 1, 1];

    println!("Decision Tree Classifier");
    println!("========================\n");

    let tree = build_tree(&features, &labels, 3);
    print_tree(&tree, 0);

    println!("\nPredictions:");
    for (feat, label) in features.iter().zip(labels.iter()) {
        let pred = predict(&tree, feat);
        println!("{:?} -> Predicted: {}, Actual: {}", feat, pred, label);
    }

    // Compute accuracy
    let correct = features
        .iter()
        .zip(labels.iter())
        .filter(|(f, l)| predict(&tree, f) == **l)
        .count();
    println!(
        "\nAccuracy: {:.2}%",
        correct as f64 / features.len() as f64 * 100.0
    );
}

/// Decision Tree Node
#[derive(Debug)]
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

/// Build decision tree recursively
fn build_tree(features: &[Vec<usize>], labels: &[usize], max_depth: usize) -> Node {
    build_tree_recursive(features, labels, 0, max_depth)
}

fn build_tree_recursive(
    features: &[Vec<usize>],
    labels: &[usize],
    depth: usize,
    max_depth: usize,
) -> Node {
    // Base cases: max depth reached or pure node
    if depth >= max_depth || is_pure(labels) || features.is_empty() {
        return Node::Leaf {
            label: majority_class(labels),
        };
    }

    // Find best split
    if let Some((best_feature, best_threshold)) = find_best_split(features, labels) {
        let (left_f, left_l, right_f, right_l) =
            split_data(features, labels, best_feature, best_threshold);

        if left_f.is_empty() || right_f.is_empty() {
            return Node::Leaf {
                label: majority_class(labels),
            };
        }

        Node::Split {
            feature: best_feature,
            threshold: best_threshold,
            left: Box::new(build_tree_recursive(&left_f, &left_l, depth + 1, max_depth)),
            right: Box::new(build_tree_recursive(
                &right_f,
                &right_l,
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

/// Check if all labels are the same
fn is_pure(labels: &[usize]) -> bool {
    labels.iter().all(|&l| l == labels[0])
}

/// Return most common class
fn majority_class(labels: &[usize]) -> usize {
    let mut counts = std::collections::HashMap::new();
    for &label in labels {
        *counts.entry(label).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(_, c)| c)
        .map(|(l, _)| l)
        .unwrap_or(0)
}

/// Calculate entropy: H(S) = -Σ p_i * log2(p_i)
fn entropy(labels: &[usize]) -> f64 {
    if labels.is_empty() {
        return 0.0;
    }

    let mut counts = std::collections::HashMap::new();
    for &label in labels {
        *counts.entry(label).or_insert(0) += 1;
    }

    let n = labels.len() as f64;
    counts
        .values()
        .map(|&c| {
            let p = c as f64 / n;
            if p > 0.0 {
                -p * p.log2()
            } else {
                0.0
            }
        })
        .sum()
}

/// Calculate information gain for a split
fn information_gain(labels: &[usize], left_labels: &[usize], right_labels: &[usize]) -> f64 {
    let n = labels.len() as f64;
    let n_left = left_labels.len() as f64;
    let n_right = right_labels.len() as f64;

    entropy(labels) - (n_left / n) * entropy(left_labels) - (n_right / n) * entropy(right_labels)
}

/// Find best feature and threshold to split on
fn find_best_split(features: &[Vec<usize>], labels: &[usize]) -> Option<(usize, usize)> {
    let n_features = features[0].len();
    let mut best_gain = 0.0;
    let mut best_split = None;

    for feat_idx in 0..n_features {
        let values: std::collections::HashSet<usize> =
            features.iter().map(|f| f[feat_idx]).collect();

        for &threshold in &values {
            let (_, left_l, _, right_l) = split_data(features, labels, feat_idx, threshold);

            if !left_l.is_empty() && !right_l.is_empty() {
                let gain = information_gain(labels, &left_l, &right_l);
                if gain > best_gain {
                    best_gain = gain;
                    best_split = Some((feat_idx, threshold));
                }
            }
        }
    }

    best_split
}

/// Split data based on feature and threshold
fn split_data(
    features: &[Vec<usize>],
    labels: &[usize],
    feature: usize,
    threshold: usize,
) -> (Vec<Vec<usize>>, Vec<usize>, Vec<Vec<usize>>, Vec<usize>) {
    let mut left_f = Vec::new();
    let mut left_l = Vec::new();
    let mut right_f = Vec::new();
    let mut right_l = Vec::new();

    for (feat, &label) in features.iter().zip(labels.iter()) {
        if feat[feature] <= threshold {
            left_f.push(feat.clone());
            left_l.push(label);
        } else {
            right_f.push(feat.clone());
            right_l.push(label);
        }
    }

    (left_f, left_l, right_f, right_l)
}

/// Predict class for a sample
fn predict(node: &Node, sample: &[usize]) -> usize {
    match node {
        Node::Leaf { label } => *label,
        Node::Split {
            feature,
            threshold,
            left,
            right,
        } => {
            if sample[*feature] <= *threshold {
                predict(left, sample)
            } else {
                predict(right, sample)
            }
        }
    }
}

/// Print tree structure
fn print_tree(node: &Node, depth: usize) {
    let indent = "  ".repeat(depth);
    match node {
        Node::Leaf { label } => {
            println!("{}Leaf: Class {}", indent, label);
        }
        Node::Split {
            feature,
            threshold,
            left,
            right,
        } => {
            println!("{}Split: Feature {} <= {}", indent, feature, threshold);
            println!("{}Left:", indent);
            print_tree(left, depth + 1);
            println!("{}Right:", indent);
            print_tree(right, depth + 1);
        }
    }
}
