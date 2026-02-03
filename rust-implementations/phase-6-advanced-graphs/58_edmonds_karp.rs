/// Edmonds-Karp - Max Flow using BFS
use std::collections::VecDeque;

fn edmonds_karp(capacity: &mut Vec<Vec<i32>>, source: usize, sink: usize) -> i32 {
    let n = capacity.len();
    let mut max_flow = 0;

    loop {
        let mut parent = vec![usize::MAX; n];
        parent[source] = source;
        let mut queue = VecDeque::new();
        queue.push_back(source);

        while let Some(u) = queue.pop_front() {
            if u == sink {
                break;
            }
            for v in 0..n {
                if parent[v] == usize::MAX && capacity[u][v] > 0 {
                    parent[v] = u;
                    queue.push_back(v);
                }
            }
        }

        if parent[sink] == usize::MAX {
            break;
        }

        let mut flow = i32::MAX;
        let mut v = sink;
        while v != source {
            let u = parent[v];
            flow = flow.min(capacity[u][v]);
            v = u;
        }

        v = sink;
        while v != source {
            let u = parent[v];
            capacity[u][v] -= flow;
            capacity[v][u] += flow;
            v = u;
        }

        max_flow += flow;
    }
    max_flow
}

fn main() {
    let mut cap = vec![
        vec![0, 10, 10, 0],
        vec![0, 0, 2, 4],
        vec![0, 0, 0, 8],
        vec![0, 0, 0, 0],
    ];
    println!("Max flow: {}", edmonds_karp(&mut cap, 0, 3));
}
