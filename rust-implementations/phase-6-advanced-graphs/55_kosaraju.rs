/// Kosaraju's Algorithm - Two-pass DFS for SCCs
fn kosaraju(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = adj.len();
    let mut visited = vec![false; n];
    let mut order = Vec::new();

    // First pass: get finish order
    fn dfs1(u: usize, adj: &[Vec<usize>], visited: &mut [bool], order: &mut Vec<usize>) {
        visited[u] = true;
        for &v in &adj[u] {
            if !visited[v] {
                dfs1(v, adj, visited, order);
            }
        }
        order.push(u);
    }

    for i in 0..n {
        if !visited[i] {
            dfs1(i, adj, &mut visited, &mut order);
        }
    }

    // Build transpose graph
    let mut radj = vec![Vec::new(); n];
    for u in 0..n {
        for &v in &adj[u] {
            radj[v].push(u);
        }
    }

    // Second pass on transpose
    visited.fill(false);
    let mut sccs = Vec::new();

    fn dfs2(u: usize, radj: &[Vec<usize>], visited: &mut [bool], scc: &mut Vec<usize>) {
        visited[u] = true;
        scc.push(u);
        for &v in &radj[u] {
            if !visited[v] {
                dfs2(v, radj, visited, scc);
            }
        }
    }

    for u in order.into_iter().rev() {
        if !visited[u] {
            let mut scc = Vec::new();
            dfs2(u, &radj, &mut visited, &mut scc);
            sccs.push(scc);
        }
    }
    sccs
}

fn main() {
    let adj = vec![vec![1], vec![2], vec![0, 3], vec![4], vec![3]];
    println!("SCCs: {:?}", kosaraju(&adj));
}
