use std::cmp::Reverse;
/// Dijkstra's Algorithm - BinaryHeap with Reverse for min-heap
use std::collections::BinaryHeap;

fn dijkstra(adj: &[Vec<(usize, i32)>], start: usize) -> Vec<i32> {
    let mut dist = vec![i32::MAX; adj.len()];
    let mut heap = BinaryHeap::new();

    dist[start] = 0;
    heap.push((Reverse(0), start));

    while let Some((Reverse(d), u)) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            if d + w < dist[v] {
                dist[v] = d + w;
                heap.push((Reverse(dist[v]), v));
            }
        }
    }
    dist
}

fn main() {
    // Graph: 0 -> 1(4), 0 -> 2(1), 1 -> 3(1), 2 -> 1(2), 2 -> 3(5)
    let adj = vec![
        vec![(1, 4), (2, 1)],
        vec![(3, 1)],
        vec![(1, 2), (3, 5)],
        vec![],
    ];
    println!("Distances from 0: {:?}", dijkstra(&adj, 0));
}
