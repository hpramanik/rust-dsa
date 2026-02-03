/// Bellman-Ford - Shortest paths with negative weights
fn bellman_ford(edges: &[(usize, usize, i32)], n: usize, start: usize) -> Vec<i32> {
    let mut dist = vec![i32::MAX; n];
    dist[start] = 0;

    for _ in 0..n - 1 {
        for &(u, v, w) in edges {
            if dist[u] != i32::MAX && dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
            }
        }
    }
    dist
}

fn main() {
    let edges = vec![(0, 1, 4), (0, 2, 5), (1, 2, -3), (2, 3, 4)];
    println!("Distances: {:?}", bellman_ford(&edges, 4, 0));
}
