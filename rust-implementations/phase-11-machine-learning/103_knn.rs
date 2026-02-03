use std::cmp::Ordering;
/// K-Nearest Neighbors (KNN) - Classification and Regression
/// Uses BinaryHeap for efficient k-smallest distance selection
use std::collections::{BinaryHeap, HashMap};

fn main() {
    // Training data: (features, class label)
    let train_data: Vec<(Vec<f64>, usize)> = vec![
        (vec![1.0, 1.0], 0),
        (vec![1.5, 2.0], 0),
        (vec![3.0, 4.0], 1),
        (vec![5.0, 7.0], 1),
        (vec![3.5, 5.0], 1),
        (vec![4.5, 5.0], 1),
        (vec![2.0, 1.5], 0),
    ];

    let knn = KNN::new(3); // k=3

    // Test predictions
    let test_points = vec![vec![1.5, 1.5], vec![4.0, 5.0], vec![2.5, 3.0]];

    println!("K-Nearest Neighbors (k=3):");
    println!("==========================");
    for point in &test_points {
        let prediction = knn.predict(&train_data, point);
        let distances = knn.get_k_nearest(&train_data, point);
        println!("\nTest point: {:?}", point);
        println!("Nearest neighbors: {:?}", distances);
        println!("Prediction: Class {}", prediction);
    }

    // KNN Regression example
    println!("\n\nKNN Regression:");
    let regression_data: Vec<(Vec<f64>, f64)> = vec![
        (vec![1.0], 2.0),
        (vec![2.0], 4.0),
        (vec![3.0], 5.0),
        (vec![4.0], 4.0),
        (vec![5.0], 5.0),
    ];
    let test_val = vec![3.5];
    let reg_pred = knn_regression(&regression_data, &test_val, 2);
    println!("Input: {:?}, Predicted value: {:.2}", test_val, reg_pred);
}

/// Ordered float wrapper for BinaryHeap
#[derive(Debug, Clone)]
struct OrderedFloat(f64);

impl PartialEq for OrderedFloat {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for OrderedFloat {}

impl PartialOrd for OrderedFloat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl Ord for OrderedFloat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap_or(Ordering::Equal)
    }
}

struct KNN {
    k: usize,
}

impl KNN {
    fn new(k: usize) -> Self {
        KNN { k }
    }

    /// Euclidean distance between two points
    fn euclidean_distance(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(ai, bi)| (ai - bi).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    /// Manhattan distance (L1)
    #[allow(dead_code)]
    fn manhattan_distance(a: &[f64], b: &[f64]) -> f64 {
        a.iter().zip(b.iter()).map(|(ai, bi)| (ai - bi).abs()).sum()
    }

    /// Get k nearest neighbors with their distances and labels
    fn get_k_nearest(&self, train: &[(Vec<f64>, usize)], test: &[f64]) -> Vec<(f64, usize)> {
        // Use max-heap to maintain k smallest distances
        let mut heap: BinaryHeap<(OrderedFloat, usize)> = BinaryHeap::new();

        for (point, label) in train {
            let dist = Self::euclidean_distance(test, point);

            if heap.len() < self.k {
                heap.push((OrderedFloat(dist), *label));
            } else if let Some(&(OrderedFloat(max_dist), _)) = heap.peek() {
                if dist < max_dist {
                    heap.pop();
                    heap.push((OrderedFloat(dist), *label));
                }
            }
        }

        heap.into_iter()
            .map(|(OrderedFloat(d), l)| (d, l))
            .collect()
    }

    /// Predict class by majority voting
    fn predict(&self, train: &[(Vec<f64>, usize)], test: &[f64]) -> usize {
        let neighbors = self.get_k_nearest(train, test);

        let mut votes: HashMap<usize, usize> = HashMap::new();
        for (_, label) in neighbors {
            *votes.entry(label).or_insert(0) += 1;
        }

        votes
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(label, _)| label)
            .unwrap_or(0)
    }

    /// Weighted KNN - closer neighbors have more influence
    #[allow(dead_code)]
    fn predict_weighted(&self, train: &[(Vec<f64>, usize)], test: &[f64]) -> usize {
        let neighbors = self.get_k_nearest(train, test);

        let mut weights: HashMap<usize, f64> = HashMap::new();
        for (dist, label) in neighbors {
            let weight = if dist > 0.0 { 1.0 / dist } else { f64::MAX };
            *weights.entry(label).or_insert(0.0) += weight;
        }

        weights
            .into_iter()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(label, _)| label)
            .unwrap_or(0)
    }
}

/// KNN Regression - predicts continuous values
fn knn_regression(train: &[(Vec<f64>, f64)], test: &[f64], k: usize) -> f64 {
    let mut distances: Vec<(f64, f64)> = train
        .iter()
        .map(|(point, value)| (KNN::euclidean_distance(test, point), *value))
        .collect();

    distances.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    let k_nearest: Vec<f64> = distances.iter().take(k).map(|(_, v)| *v).collect();
    k_nearest.iter().sum::<f64>() / k as f64
}
