use std::cmp::Reverse;
/// A* Search - Dijkstra with heuristic
use std::collections::BinaryHeap;

fn astar<H: Fn(usize) -> i32>(
    adj: &[Vec<(usize, i32)>],
    start: usize,
    goal: usize,
    h: H,
) -> Option<i32> {
    let mut g_score = vec![i32::MAX; adj.len()];
    let mut heap = BinaryHeap::new();

    g_score[start] = 0;
    heap.push(Reverse((h(start), 0, start))); // (f, g, node)

    while let Some(Reverse((_, g, u))) = heap.pop() {
        if u == goal {
            return Some(g);
        }
        if g > g_score[u] {
            continue;
        }

        for &(v, w) in &adj[u] {
            let new_g = g + w;
            if new_g < g_score[v] {
                g_score[v] = new_g;
                heap.push(Reverse((new_g + h(v), new_g, v)));
            }
        }
    }
    None
}

fn main() {
    let adj = vec![
        vec![(1, 1), (2, 4)],
        vec![(2, 2), (3, 5)],
        vec![(3, 1)],
        vec![],
    ];
    let h = |u| (3 - u) as i32; // Simple heuristic
    println!("A* path 0->3: {:?}", astar(&adj, 0, 3, h));
}
