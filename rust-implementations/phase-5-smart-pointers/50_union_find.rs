/// Union-Find (Disjoint Set Union) - Path Compression with &mut self
struct DSU {
    parent: Vec<usize>,
}

impl DSU {
    fn new(n: usize) -> Self {
        DSU {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, i: usize) -> usize {
        if self.parent[i] == i {
            i
        } else {
            let root = self.find(self.parent[i]);
            self.parent[i] = root; // Path compression
            root
        }
    }

    fn union(&mut self, i: usize, j: usize) {
        let (ri, rj) = (self.find(i), self.find(j));
        if ri != rj {
            self.parent[ri] = rj;
        }
    }

    fn connected(&mut self, i: usize, j: usize) -> bool {
        self.find(i) == self.find(j)
    }
}

fn main() {
    let mut dsu = DSU::new(5);
    dsu.union(0, 1);
    dsu.union(2, 3);
    println!("0 and 1 connected: {}", dsu.connected(0, 1));
    println!("0 and 2 connected: {}", dsu.connected(0, 2));
    dsu.union(1, 2);
    println!(
        "After union(1,2), 0 and 3 connected: {}",
        dsu.connected(0, 3)
    );
}
