/// Topological Sort (Kahn's Algorithm) - Queue and indegree
use std::collections::VecDeque;

fn topological_sort(adj: &[Vec<usize>]) -> Vec<usize> {
    let n = adj.len();
    let mut indegree = vec![0; n];
    for u in 0..n {
        for &v in &adj[u] {
            indegree[v] += 1;
        }
    }

    let mut queue = VecDeque::new();
    for i in 0..n {
        if indegree[i] == 0 {
            queue.push_back(i);
        }
    }

    let mut result = Vec::new();
    while let Some(u) = queue.pop_front() {
        result.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    result
}

fn main() {
    let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
    println!("Topological order: {:?}", topological_sort(&adj));
}
