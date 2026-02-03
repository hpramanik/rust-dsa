/// Floyd-Warshall - All-pairs shortest paths
fn floyd_warshall(n: usize, adj: &mut Vec<Vec<i32>>) {
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if adj[i][k] != i32::MAX && adj[k][j] != i32::MAX {
                    adj[i][j] = adj[i][j].min(adj[i][k] + adj[k][j]);
                }
            }
        }
    }
}

fn main() {
    let inf = i32::MAX;
    let mut dist = vec![
        vec![0, 3, inf, 7],
        vec![8, 0, 2, inf],
        vec![5, inf, 0, 1],
        vec![2, inf, inf, 0],
    ];
    floyd_warshall(4, &mut dist);
    for row in &dist {
        println!("{:?}", row);
    }
}
