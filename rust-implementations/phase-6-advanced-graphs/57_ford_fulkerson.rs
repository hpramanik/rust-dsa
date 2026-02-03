/// Ford-Fulkerson - Max Flow using DFS
fn ford_fulkerson(capacity: &mut Vec<Vec<i32>>, source: usize, sink: usize) -> i32 {
    let n = capacity.len();
    let mut max_flow = 0;

    loop {
        let mut visited = vec![false; n];
        let flow = dfs(source, sink, i32::MAX, capacity, &mut visited);
        if flow == 0 {
            break;
        }
        max_flow += flow;
    }
    max_flow
}

fn dfs(u: usize, sink: usize, flow: i32, cap: &mut Vec<Vec<i32>>, visited: &mut [bool]) -> i32 {
    if u == sink {
        return flow;
    }
    visited[u] = true;
    for v in 0..cap.len() {
        if !visited[v] && cap[u][v] > 0 {
            let pushed = dfs(v, sink, flow.min(cap[u][v]), cap, visited);
            if pushed > 0 {
                cap[u][v] -= pushed;
                cap[v][u] += pushed;
                return pushed;
            }
        }
    }
    0
}

fn main() {
    let mut cap = vec![
        vec![0, 10, 10, 0, 0, 0],
        vec![0, 0, 2, 4, 8, 0],
        vec![0, 0, 0, 0, 9, 0],
        vec![0, 0, 0, 0, 0, 10],
        vec![0, 0, 0, 6, 0, 10],
        vec![0, 0, 0, 0, 0, 0],
    ];
    println!("Max flow: {}", ford_fulkerson(&mut cap, 0, 5));
}
