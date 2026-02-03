/// Bipartite Matching - Simple DFS-based
fn bipartite_match(adj: &[Vec<usize>], m: usize) -> Vec<(usize, usize)> {
    let n = adj.len();
    let mut match_r = vec![usize::MAX; m];
    let mut pairs = Vec::new();

    for u in 0..n {
        let mut visited = vec![false; m];
        if try_match(u, adj, &mut match_r, &mut visited) {}
    }

    for v in 0..m {
        if match_r[v] != usize::MAX {
            pairs.push((match_r[v], v));
        }
    }
    pairs
}

fn try_match(u: usize, adj: &[Vec<usize>], mr: &mut [usize], vis: &mut [bool]) -> bool {
    for &v in &adj[u] {
        if vis[v] {
            continue;
        }
        vis[v] = true;
        if mr[v] == usize::MAX || try_match(mr[v], adj, mr, vis) {
            mr[v] = u;
            return true;
        }
    }
    false
}

fn main() {
    let adj = vec![vec![0, 1], vec![0], vec![1, 2]];
    println!("Matching pairs: {:?}", bipartite_match(&adj, 3));
}
