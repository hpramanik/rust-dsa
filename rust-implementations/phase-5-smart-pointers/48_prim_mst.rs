use std::cmp::Reverse;
/// Prim's MST - Minimum Spanning Tree using BinaryHeap
use std::collections::BinaryHeap;

fn prim(adj: &[Vec<(usize, i32)>]) -> i32 {
    let n = adj.len();
    let mut visited = vec![false; n];
    let mut heap = BinaryHeap::new();
    let mut total = 0;

    heap.push(Reverse((0, 0))); // (weight, node)

    while let Some(Reverse((w, u))) = heap.pop() {
        if visited[u] {
            continue;
        }
        visited[u] = true;
        total += w;

        for &(v, weight) in &adj[u] {
            if !visited[v] {
                heap.push(Reverse((weight, v)));
            }
        }
    }
    total
}

fn main() {
    let adj = vec![
        vec![(1, 2), (2, 3)],
        vec![(0, 2), (2, 1), (3, 4)],
        vec![(0, 3), (1, 1), (3, 2)],
        vec![(1, 4), (2, 2)],
    ];
    println!("MST weight: {}", prim(&adj));
}
