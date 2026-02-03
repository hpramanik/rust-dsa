/// Naive Bayes Classifier - Probabilistic Classification
/// Uses Bayes' theorem with feature independence assumption
use std::collections::HashMap;

fn main() {
    // Simple text classification example (word presence)
    // Features: [has_money, has_free, has_urgent, has_meeting]
    let train_features = vec![
        vec![1, 1, 1, 0], // spam
        vec![1, 0, 1, 0], // spam
        vec![0, 1, 1, 0], // spam
        vec![0, 0, 0, 1], // not spam
        vec![0, 0, 0, 1], // not spam
        vec![0, 0, 1, 1], // not spam
        vec![1, 1, 0, 0], // spam
        vec![0, 0, 0, 1], // not spam
    ];
    let train_labels = vec![1, 1, 1, 0, 0, 0, 1, 0]; // 1=spam, 0=not spam

    println!("Naive Bayes Classifier");
    println!("======================\n");

    let nb = NaiveBayes::fit(&train_features, &train_labels);

    println!("Class Priors:");
    for (&class, &prob) in &nb.class_probs {
        println!("  P(class={}) = {:.4}", class, prob);
    }

    println!("\nFeature Likelihoods (sample):");
    for f in 0..4 {
        println!(
            "  Feature {}: P(=1|spam)={:.3}, P(=1|not_spam)={:.3}",
            f,
            nb.feature_probs.get(&(1, f, 1)).unwrap_or(&0.0),
            nb.feature_probs.get(&(0, f, 1)).unwrap_or(&0.0)
        );
    }

    println!("\nPredictions:");
    for (feat, label) in train_features.iter().zip(train_labels.iter()) {
        let (pred, probs) = nb.predict_proba(feat);
        println!(
            "{:?} -> {} (probs: spam={:.3}, not={:.3}) {}",
            feat,
            pred,
            probs.get(&1).unwrap_or(&0.0),
            probs.get(&0).unwrap_or(&0.0),
            if pred == *label { "✓" } else { "✗" }
        );
    }

    // Test on new data
    println!("\nNew predictions:");
    let test = vec![
        vec![1, 1, 1, 1], // mixed signals
        vec![0, 0, 0, 0], // neutral
        vec![1, 1, 0, 0], // likely spam
    ];
    for t in &test {
        let (pred, _) = nb.predict_proba(t);
        println!("{:?} -> {}", t, if pred == 1 { "SPAM" } else { "NOT SPAM" });
    }
}

struct NaiveBayes {
    class_probs: HashMap<usize, f64>,                   // P(class)
    feature_probs: HashMap<(usize, usize, usize), f64>, // P(feature=value|class)
    classes: Vec<usize>,
    n_features: usize,
}

impl NaiveBayes {
    fn fit(features: &[Vec<usize>], labels: &[usize]) -> Self {
        let n = labels.len() as f64;
        let n_features = features[0].len();

        // Count class occurrences
        let mut class_counts: HashMap<usize, usize> = HashMap::new();
        for &label in labels {
            *class_counts.entry(label).or_insert(0) += 1;
        }

        let classes: Vec<usize> = class_counts.keys().cloned().collect();

        // Compute P(class)
        let class_probs: HashMap<usize, f64> = class_counts
            .iter()
            .map(|(&c, &count)| (c, count as f64 / n))
            .collect();

        // Compute P(feature=value|class) with Laplace smoothing
        let mut feature_probs: HashMap<(usize, usize, usize), f64> = HashMap::new();

        for &class in &classes {
            let class_indices: Vec<usize> = labels
                .iter()
                .enumerate()
                .filter(|(_, &l)| l == class)
                .map(|(i, _)| i)
                .collect();

            let class_n = class_indices.len() as f64;

            for feat_idx in 0..n_features {
                // Count occurrences of each value
                let mut value_counts: HashMap<usize, usize> = HashMap::new();
                for &i in &class_indices {
                    let val = features[i][feat_idx];
                    *value_counts.entry(val).or_insert(0) += 1;
                }

                // Compute probabilities with Laplace smoothing
                let n_values = 2; // Binary features
                for value in 0..=1 {
                    let count = *value_counts.get(&value).unwrap_or(&0);
                    let prob = (count as f64 + 1.0) / (class_n + n_values as f64);
                    feature_probs.insert((class, feat_idx, value), prob);
                }
            }
        }

        NaiveBayes {
            class_probs,
            feature_probs,
            classes,
            n_features,
        }
    }

    fn predict(&self, features: &[usize]) -> usize {
        self.predict_proba(features).0
    }

    fn predict_proba(&self, features: &[usize]) -> (usize, HashMap<usize, f64>) {
        let mut log_probs: HashMap<usize, f64> = HashMap::new();

        for &class in &self.classes {
            // Start with log P(class)
            let mut log_prob = self.class_probs[&class].ln();

            // Add log P(feature=value|class) for each feature
            for (feat_idx, &value) in features.iter().enumerate() {
                if let Some(&p) = self.feature_probs.get(&(class, feat_idx, value)) {
                    log_prob += p.ln();
                }
            }

            log_probs.insert(class, log_prob);
        }

        // Convert to probabilities using log-sum-exp trick
        let max_log = log_probs
            .values()
            .cloned()
            .fold(f64::NEG_INFINITY, f64::max);
        let sum_exp: f64 = log_probs.values().map(|&lp| (lp - max_log).exp()).sum();

        let probs: HashMap<usize, f64> = log_probs
            .iter()
            .map(|(&c, &lp)| (c, (lp - max_log).exp() / sum_exp))
            .collect();

        let prediction = probs
            .iter()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(&c, _)| c)
            .unwrap_or(0);

        (prediction, probs)
    }

    /// Calculate accuracy on a test set
    #[allow(dead_code)]
    fn accuracy(&self, features: &[Vec<usize>], labels: &[usize]) -> f64 {
        let correct = features
            .iter()
            .zip(labels.iter())
            .filter(|(f, &l)| self.predict(f) == l)
            .count();
        correct as f64 / features.len() as f64
    }
}

/// Gaussian Naive Bayes for continuous features
#[allow(dead_code)]
struct GaussianNB {
    class_probs: HashMap<usize, f64>,
    means: HashMap<(usize, usize), f64>, // (class, feature) -> mean
    variances: HashMap<(usize, usize), f64>, // (class, feature) -> variance
    classes: Vec<usize>,
}

#[allow(dead_code)]
impl GaussianNB {
    fn gaussian_pdf(x: f64, mean: f64, var: f64) -> f64 {
        let coeff = 1.0 / (2.0 * std::f64::consts::PI * var).sqrt();
        let exponent = -((x - mean).powi(2)) / (2.0 * var);
        coeff * exponent.exp()
    }
}
