/// Kruskal's MST - Using Union-Find (DSU)
fn kruskal(n: usize, mut edges: Vec<(i32, usize, usize)>) -> i32 {
    edges.sort();
    let mut dsu = DSU::new(n);
    let mut total = 0;

    for (w, u, v) in edges {
        if dsu.find(u) != dsu.find(v) {
            dsu.union(u, v);
            total += w;
        }
    }
    total
}

struct DSU {
    parent: Vec<usize>,
    rank: Vec<usize>,
}
impl DSU {
    fn new(n: usize) -> Self {
        DSU {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }
    fn find(&mut self, i: usize) -> usize {
        if self.parent[i] != i {
            self.parent[i] = self.find(self.parent[i]);
        }
        self.parent[i]
    }
    fn union(&mut self, i: usize, j: usize) {
        let (ri, rj) = (self.find(i), self.find(j));
        if ri != rj {
            if self.rank[ri] < self.rank[rj] {
                self.parent[ri] = rj;
            } else if self.rank[ri] > self.rank[rj] {
                self.parent[rj] = ri;
            } else {
                self.parent[rj] = ri;
                self.rank[ri] += 1;
            }
        }
    }
}

fn main() {
    let edges = vec![(2, 0, 1), (3, 0, 2), (1, 1, 2), (4, 1, 3), (2, 2, 3)];
    println!("MST weight: {}", kruskal(4, edges));
}
