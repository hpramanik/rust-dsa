/// Tarjan's SCC - Strongly Connected Components
fn tarjan_scc(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = adj.len();
    let mut ids = vec![-1i32; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut sccs = Vec::new();
    let mut id = 0i32;

    fn dfs(
        u: usize,
        adj: &[Vec<usize>],
        ids: &mut [i32],
        low: &mut [i32],
        on_stack: &mut [bool],
        stack: &mut Vec<usize>,
        sccs: &mut Vec<Vec<usize>>,
        id: &mut i32,
    ) {
        ids[u] = *id;
        low[u] = *id;
        *id += 1;
        stack.push(u);
        on_stack[u] = true;

        for &v in &adj[u] {
            if ids[v] == -1 {
                dfs(v, adj, ids, low, on_stack, stack, sccs, id);
            }
            if on_stack[v] {
                low[u] = low[u].min(low[v]);
            }
        }

        if ids[u] == low[u] {
            let mut scc = Vec::new();
            while let Some(node) = stack.pop() {
                on_stack[node] = false;
                scc.push(node);
                if node == u {
                    break;
                }
            }
            sccs.push(scc);
        }
    }

    for i in 0..n {
        if ids[i] == -1 {
            dfs(
                i,
                adj,
                &mut ids,
                &mut low,
                &mut on_stack,
                &mut stack,
                &mut sccs,
                &mut id,
            );
        }
    }
    sccs
}

fn main() {
    let adj = vec![vec![1], vec![2], vec![0, 3], vec![4], vec![3]];
    println!("SCCs: {:?}", tarjan_scc(&adj));
}
