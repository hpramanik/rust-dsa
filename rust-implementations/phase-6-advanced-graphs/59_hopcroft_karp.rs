/// Hopcroft-Karp (Simplified) - Maximum Bipartite Matching
fn max_matching(adj: &[Vec<usize>], m: usize) -> usize {
    let n = adj.len();
    let mut match_l = vec![usize::MAX; n];
    let mut match_r = vec![usize::MAX; m];
    let mut result = 0;

    for u in 0..n {
        let mut visited = vec![false; m];
        if dfs(u, adj, &mut match_l, &mut match_r, &mut visited) {
            result += 1;
        }
    }
    result
}

fn dfs(u: usize, adj: &[Vec<usize>], ml: &mut [usize], mr: &mut [usize], vis: &mut [bool]) -> bool {
    for &v in &adj[u] {
        if vis[v] {
            continue;
        }
        vis[v] = true;
        if mr[v] == usize::MAX || dfs(mr[v], adj, ml, mr, vis) {
            ml[u] = v;
            mr[v] = u;
            return true;
        }
    }
    false
}

fn main() {
    let adj = vec![vec![0, 1], vec![0], vec![1, 2]]; // Left vertices to right
    println!("Max matching: {}", max_matching(&adj, 3));
}
