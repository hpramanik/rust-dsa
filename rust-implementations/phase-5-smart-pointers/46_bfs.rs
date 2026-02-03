/// BFS - Breadth-First Search using VecDeque
use std::collections::VecDeque;

fn bfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; adj.len()];
    let mut queue = VecDeque::new();
    let mut order = Vec::new();

    queue.push_back(start);
    visited[start] = true;

    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            if !visited[v] {
                visited[v] = true;
                queue.push_back(v);
            }
        }
    }
    order
}

fn main() {
    let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
    println!("BFS from 0: {:?}", bfs(&adj, 0));
}
