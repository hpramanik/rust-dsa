/// Adjacency List Graph - Using vector indices instead of pointers
struct Graph {
    edges: Vec<Vec<usize>>,
}

impl Graph {
    fn new(n: usize) -> Self {
        Graph {
            edges: vec![Vec::new(); n],
        }
    }
    fn add_edge(&mut self, u: usize, v: usize) {
        self.edges[u].push(v);
    }
    fn add_undirected(&mut self, u: usize, v: usize) {
        self.add_edge(u, v);
        self.add_edge(v, u);
    }
    fn neighbors(&self, u: usize) -> &[usize] {
        &self.edges[u]
    }
}

fn main() {
    let mut g = Graph::new(5);
    g.add_undirected(0, 1);
    g.add_undirected(0, 2);
    g.add_edge(1, 3);
    println!("Neighbors of 0: {:?}", g.neighbors(0));
}
