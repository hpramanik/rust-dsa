/// K-Means Clustering - Unsupervised Learning
/// Partitions data into k clusters by iteratively refining centroids
use std::collections::HashMap;

fn main() {
    // 2D data points for clustering
    let data: Vec<Vec<f64>> = vec![
        vec![1.0, 2.0],
        vec![1.5, 1.8],
        vec![1.2, 2.1],
        vec![0.8, 1.9],
        vec![5.0, 8.0],
        vec![5.5, 8.2],
        vec![5.2, 7.9],
        vec![4.8, 8.1],
        vec![9.0, 2.0],
        vec![9.2, 2.5],
        vec![8.8, 2.2],
        vec![9.1, 1.8],
    ];

    let k = 3;
    let max_iter = 100;

    println!("K-Means Clustering (k={})", k);
    println!("========================");

    let (assignments, centroids) = kmeans(&data, k, max_iter);

    println!("\nFinal Centroids:");
    for (i, centroid) in centroids.iter().enumerate() {
        println!("Cluster {}: {:?}", i, centroid);
    }

    println!("\nCluster Assignments:");
    for (i, cluster) in assignments.iter().enumerate() {
        println!("Point {:?} -> Cluster {}", data[i], cluster);
    }

    // Compute inertia (sum of squared distances to centroids)
    let inertia = compute_inertia(&data, &assignments, &centroids);
    println!("\nInertia (WCSS): {:.4}", inertia);
}

/// K-Means algorithm implementation
fn kmeans(data: &[Vec<f64>], k: usize, max_iter: usize) -> (Vec<usize>, Vec<Vec<f64>>) {
    let n_features = data[0].len();

    // Initialize centroids using first k points (could use k-means++ for better init)
    let mut centroids: Vec<Vec<f64>> = data.iter().take(k).cloned().collect();
    let mut assignments = vec![0; data.len()];

    for iteration in 0..max_iter {
        let old_assignments = assignments.clone();

        // Assignment step: assign each point to nearest centroid
        for (i, point) in data.iter().enumerate() {
            assignments[i] = find_nearest_centroid(point, &centroids);
        }

        // Update step: recompute centroids
        centroids = compute_centroids(data, &assignments, k, n_features);

        // Check for convergence
        if assignments == old_assignments {
            println!("Converged after {} iterations", iteration + 1);
            break;
        }
    }

    (assignments, centroids)
}

/// Find the index of the nearest centroid
fn find_nearest_centroid(point: &[f64], centroids: &[Vec<f64>]) -> usize {
    centroids
        .iter()
        .enumerate()
        .map(|(i, c)| (i, euclidean_distance(point, c)))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(i, _)| i)
        .unwrap()
}

/// Compute new centroids as mean of assigned points
fn compute_centroids(
    data: &[Vec<f64>],
    assignments: &[usize],
    k: usize,
    n_features: usize,
) -> Vec<Vec<f64>> {
    let mut sums: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for cluster in 0..k {
        sums.insert(cluster, vec![0.0; n_features]);
        counts.insert(cluster, 0);
    }

    for (point, &cluster) in data.iter().zip(assignments.iter()) {
        for (j, val) in point.iter().enumerate() {
            sums.get_mut(&cluster).unwrap()[j] += val;
        }
        *counts.get_mut(&cluster).unwrap() += 1;
    }

    (0..k)
        .map(|cluster| {
            let count = counts[&cluster].max(1) as f64;
            sums[&cluster].iter().map(|s| s / count).collect()
        })
        .collect()
}

/// Euclidean distance between two points
fn euclidean_distance(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(ai, bi)| (ai - bi).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// Compute Within-Cluster Sum of Squares (inertia)
fn compute_inertia(data: &[Vec<f64>], assignments: &[usize], centroids: &[Vec<f64>]) -> f64 {
    data.iter()
        .zip(assignments.iter())
        .map(|(point, &cluster)| euclidean_distance(point, &centroids[cluster]).powi(2))
        .sum()
}

/// K-Means++ initialization for better starting centroids
#[allow(dead_code)]
fn kmeans_plus_plus_init(data: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> {
    use std::time::{SystemTime, UNIX_EPOCH};

    // Simple random - in production use rand crate
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as usize;
    let first_idx = seed % data.len();

    let mut centroids = vec![data[first_idx].clone()];

    while centroids.len() < k {
        let distances: Vec<f64> = data
            .iter()
            .map(|point| {
                centroids
                    .iter()
                    .map(|c| euclidean_distance(point, c))
                    .fold(f64::MAX, f64::min)
            })
            .collect();

        let total: f64 = distances.iter().map(|d| d * d).sum();
        let threshold = (seed as f64 % 1000.0) / 1000.0 * total;

        let mut cumsum = 0.0;
        for (i, d) in distances.iter().enumerate() {
            cumsum += d * d;
            if cumsum >= threshold {
                centroids.push(data[i].clone());
                break;
            }
        }
    }

    centroids
}
