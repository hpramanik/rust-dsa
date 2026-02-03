import { Algorithm } from '@/lib/types';

export const phase5Algorithms: Algorithm[] = [
  {
    id: 'doubly-linked-list', number: 41, title: 'Doubly Linked List',
    definition: `A Doubly Linked List allows traversal in both directions with each node having pointers to both next and previous nodes. In Rust, this requires Rc for shared ownership, RefCell for interior mutability, and Weak to prevent reference cycles.`,
    realWorldApplications: [
      'Browser history navigation',
      'Undo/redo functionality with bidirectional access',
      'Music player playlists (skip forward and back)',
      'LRU cache implementation',
    ],
    problemStatement: 'Implement a linked list that supports efficient traversal in both forward and backward directions.',
    logic: 'Bidirectional linked list using Rc, RefCell, and Weak for safe shared ownership.',
    rustFocus: 'Rc, RefCell, Weak',
    rustFeatureDetails: 'Rc enables multiple owners, RefCell allows interior mutability, Weak prevents reference cycles.',
    visualizationType: 'linked-list',
    complexity: { time: 'O(1) insert/delete', space: 'O(n)' },
    code: `use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node<T> {
    val: T,
    next: Option<Rc<RefCell<Node<T>>>>,
    prev: Option<Weak<RefCell<Node<T>>>>,
}`,
    steps: [
      { id: 's1', description: 'Rc for shared ownership of next', codeLineHighlight: [6], visualState: { data: { nodes: [1, 2, 3] } } },
      { id: 's2', description: 'Weak for prev to avoid cycles', codeLineHighlight: [7], visualState: { data: { nodes: [1, 2, 3], arrows: 'bidirectional' } } },
    ],
  },
  {
    id: 'skip-list', number: 42, title: 'Skip List',
    definition: `A Skip List is a probabilistic data structure that uses multiple levels of linked lists to achieve O(log n) search performance. Higher levels skip over many elements, allowing quick narrowing down to the target.`,
    realWorldApplications: [
      'Redis sorted sets',
      'Database indexing',
      'Concurrent data structures',
      'In-memory databases',
    ],
    problemStatement: 'Implement a data structure that provides O(log n) search with simpler implementation than balanced trees.',
    logic: 'Probabilistic data structure with multiple levels for O(log n) search.',
    rustFocus: 'Rc<RefCell<>> Pattern',
    rustFeatureDetails: 'Skip list nodes need shared mutable access across multiple levels, requiring Rc<RefCell<>>.',
    visualizationType: 'custom',
    complexity: { time: 'O(log n)', space: 'O(n)' },
    code: `struct SkipNode<T> {
    val: T,
    forward: Vec<Option<Rc<RefCell<SkipNode<T>>>>>,
}`,
    steps: [
      { id: 's1', description: 'Forward pointers at multiple levels', codeLineHighlight: [3], visualState: { data: { levels: 3 } } },
    ],
  },
  {
    id: 'lru-cache', number: 43, title: 'LRU Cache',
    definition: `An LRU (Least Recently Used) Cache evicts the least recently accessed items when capacity is reached. It combines a HashMap for O(1) lookup with ordering tracking for O(1) eviction decisions.`,
    realWorldApplications: [
      'Web browser cache',
      'Database query caching',
      'CPU cache replacement policy',
      'CDN content caching',
    ],
    problemStatement: 'Implement a fixed-capacity cache that automatically evicts the least recently used items.',
    logic: 'Least Recently Used cache using HashMap + ordering for O(1) operations.',
    rustFocus: 'HashMap + Order Tracking',
    rustFeatureDetails: 'Combine HashMap for O(1) lookup with VecDeque or linked list for ordering.',
    visualizationType: 'custom',
    complexity: { time: 'O(1)', space: 'O(capacity)' },
    code: `struct LRUCache<K, V> {
    capacity: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
}`,
    steps: [
      { id: 's1', description: 'HashMap for fast lookup', codeLineHighlight: [3], visualState: { data: { cache: { a: 1, b: 2 } } } },
      { id: 's2', description: 'VecDeque tracks access order', codeLineHighlight: [4], visualState: { data: { order: ['a', 'b'], newest: 'b' } } },
    ],
  },
  {
    id: 'adjacency-list', number: 44, title: 'Adjacency List Graph',
    definition: `An Adjacency List represents a graph as an array of lists, where each index corresponds to a node and contains a list of its neighbors. This is memory-efficient for sparse graphs.`,
    realWorldApplications: [
      'Social network friend connections',
      'Road maps and navigation',
      'Computer network topology',
      'Dependency graphs in build systems',
    ],
    problemStatement: 'Represent a graph structure efficiently using lists of adjacent nodes.',
    logic: 'Graph representation using vector of vectors with indices.',
    rustFocus: 'Arena Allocation Pattern',
    rustFeatureDetails: 'Use indices instead of pointers. Vec<Vec<usize>> where outer index is node, inner vec is neighbors.',
    visualizationType: 'graph',
    complexity: { time: 'O(V + E)', space: 'O(V + E)' },
    code: `struct Graph {
    edges: Vec<Vec<usize>>,
}

impl Graph {
    fn add_edge(&mut self, u: usize, v: usize) {
        self.edges[u].push(v);
    }
}`,
    steps: [
      { id: 's1', description: 'Use indices for safe graph edges', codeLineHighlight: [2], visualState: { data: { nodes: 4, edges: [[1, 2], [3], [3], []] } } },
    ],
  },
  {
    id: 'dijkstra', number: 45, title: 'Dijkstra\'s Algorithm',
    definition: `Dijkstra's Algorithm finds the shortest path from a source node to all other nodes in a weighted graph with non-negative edges. It uses a priority queue to always process the nearest unvisited node.`,
    realWorldApplications: [
      'GPS navigation systems',
      'Network routing protocols (OSPF)',
      'Airline flight scheduling',
      'Game pathfinding',
    ],
    problemStatement: 'Find the shortest path from a source node to all other nodes in a weighted graph.',
    logic: 'Shortest path from source using priority queue (min-heap).',
    rustFocus: 'BinaryHeap with Reverse',
    rustFeatureDetails: 'BinaryHeap is max-heap. Use Reverse<(dist, node)> to get min-heap behavior for shortest paths.',
    visualizationType: 'graph',
    complexity: { time: 'O((V+E) log V)', space: 'O(V)' },
    code: `fn dijkstra(adj: &[Vec<(usize, i32)>], start: usize) -> Vec<i32> {
    let mut dist = vec![i32::MAX; adj.len()];
    let mut heap = BinaryHeap::new();
    dist[start] = 0;
    heap.push((Reverse(0), start));
    // ... process heap
    dist
}`,
    steps: [
      { id: 's1', description: 'Initialize distances to infinity', codeLineHighlight: [2], visualState: { data: { nodes: [0, 'inf', 'inf', 'inf'] } } },
      { id: 's2', description: 'Push (Reverse(dist), node) for min-heap', codeLineHighlight: [5], visualState: { data: { heap: [[0, 0]], visited: [0] } } },
    ],
  },
  {
    id: 'bfs', number: 46, title: 'Breadth-First Search',
    definition: `BFS explores a graph level by level, visiting all neighbors at the current depth before moving deeper. It uses a queue (FIFO) to maintain the order of exploration and is ideal for finding shortest paths in unweighted graphs.`,
    realWorldApplications: [
      'Shortest path in unweighted graphs',
      'Social network friend suggestions',
      'Web crawlers',
      'Level-order tree traversal',
    ],
    problemStatement: 'Traverse a graph level by level, visiting all nodes at each depth before going deeper.',
    logic: 'Level-order graph traversal using VecDeque.',
    rustFocus: 'VecDeque for Queue',
    rustFeatureDetails: 'VecDeque provides O(1) pop_front and push_back, ideal for BFS queue.',
    visualizationType: 'graph',
    complexity: { time: 'O(V + E)', space: 'O(V)' },
    code: `fn bfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; adj.len()];
    let mut queue = VecDeque::new();
    queue.push_back(start);
    visited[start] = true;
    // ... traverse
}`,
    steps: [
      { id: 's1', description: 'Use VecDeque as FIFO queue', codeLineHighlight: [3, 4], visualState: { data: { queue: [0], visited: [true, false, false] } } },
    ],
  },
  {
    id: 'dfs', number: 47, title: 'Depth-First Search',
    definition: `DFS explores a graph by going as deep as possible along each branch before backtracking. It can be implemented recursively (using call stack) or iteratively (using explicit stack).`,
    realWorldApplications: [
      'Maze solving',
      'Topological sorting',
      'Cycle detection',
      'Finding connected components',
    ],
    problemStatement: 'Traverse a graph by exploring as deep as possible along each branch before backtracking.',
    logic: 'Explore as deep as possible before backtracking.',
    rustFocus: 'Recursive vs Iterative',
    rustFeatureDetails: 'Recursive DFS uses call stack. Iterative uses explicit Vec stack to avoid stack overflow.',
    visualizationType: 'graph',
    complexity: { time: 'O(V + E)', space: 'O(V)' },
    code: `fn dfs(u: usize, adj: &[Vec<usize>], visited: &mut [bool]) {
    visited[u] = true;
    for &v in &adj[u] {
        if !visited[v] { dfs(v, adj, visited); }
    }
}`,
    steps: [
      { id: 's1', description: 'Mark current node visited', codeLineHighlight: [2], visualState: { data: { current: 0, visited: [true] } } },
      { id: 's2', description: 'Recursively visit unvisited neighbors', codeLineHighlight: [3, 4], visualState: { data: { stack: [0, 1, 3] } } },
    ],
  },
  {
    id: 'prim-mst', number: 48, title: 'Prim\'s MST',
    definition: `Prim's Algorithm builds a Minimum Spanning Tree by starting from a vertex and greedily adding the cheapest edge that connects to an unvisited vertex. It grows the tree one vertex at a time.`,
    realWorldApplications: [
      'Network cable layout optimization',
      'Road network planning',
      'Electrical wiring in circuits',
      'Cluster analysis',
    ],
    problemStatement: 'Find a subset of edges that connects all vertices with minimum total edge weight.',
    logic: 'Build minimum spanning tree by greedily adding cheapest edge.',
    rustFocus: 'BinaryHeap for Greedy',
    rustFeatureDetails: 'Use min-heap (Reverse) to always select the edge with minimum weight.',
    visualizationType: 'graph',
    complexity: { time: 'O(E log V)', space: 'O(V)' },
    code: `fn prim(adj: &[Vec<(usize, i32)>]) -> i32 {
    let mut visited = vec![false; adj.len()];
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0, 0)));
    let mut total = 0;
    // ... build MST
    total
}`,
    steps: [
      { id: 's1', description: 'Start with node 0, weight 0', codeLineHighlight: [4], visualState: { data: { mst: [], current: 0 } } },
    ],
  },
  {
    id: 'kruskal-mst', number: 49, title: 'Kruskal\'s MST',
    definition: `Kruskal's Algorithm builds a Minimum Spanning Tree by sorting all edges by weight and adding them one by one if they don't create a cycle. It uses Union-Find to efficiently detect cycles.`,
    realWorldApplications: [
      'Spanning tree protocols in networks',
      'Approximation algorithms for NP-hard problems',
      'Image segmentation',
      'Clustering algorithms',
    ],
    problemStatement: 'Find a minimum spanning tree by sorting edges and adding them if they don\'t create cycles.',
    logic: 'Sort edges by weight, add if doesn\'t create cycle using Union-Find.',
    rustFocus: 'Union-Find with Path Compression',
    rustFeatureDetails: 'DSU (Disjoint Set Union) efficiently tracks connected components for cycle detection.',
    visualizationType: 'graph',
    complexity: { time: 'O(E log E)', space: 'O(V)' },
    code: `fn kruskal(n: usize, mut edges: Vec<(i32, usize, usize)>) -> i32 {
    edges.sort();
    let mut dsu = DSU::new(n);
    edges.iter().filter_map(|&(w, u, v)| {
        if dsu.find(u) != dsu.find(v) { dsu.union(u, v); Some(w) }
        else { None }
    }).sum()
}`,
    steps: [
      { id: 's1', description: 'Sort edges by weight', codeLineHighlight: [2], visualState: { data: { edges: [[1, 0, 1], [2, 1, 2], [3, 0, 2]] } } },
      { id: 's2', description: 'Add edge if no cycle', codeLineHighlight: [4, 5], visualState: { data: { mst: [[1, 0, 1], [2, 1, 2]] } } },
    ],
  },
  {
    id: 'union-find', number: 50, title: 'Union-Find (DSU)',
    definition: `Union-Find (Disjoint Set Union) is a data structure that tracks elements partitioned into disjoint sets. With path compression and union by rank, it achieves near-constant time operations.`,
    realWorldApplications: [
      'Detecting cycles in graphs',
      'Kruskal\'s MST algorithm',
      'Image processing (connected components)',
      'Network connectivity',
    ],
    problemStatement: 'Track connected components and efficiently answer queries about whether two elements are in the same set.',
    logic: 'Track connected components with path compression and union by rank.',
    rustFocus: 'Path Compression with &mut self',
    rustFeatureDetails: 'find() needs &mut self for path compression, which modifies parent array during lookup.',
    visualizationType: 'custom',
    complexity: { time: 'O(α(n)) amortized', space: 'O(n)' },
    code: `struct DSU { parent: Vec<usize> }

impl DSU {
    fn find(&mut self, i: usize) -> usize {
        if self.parent[i] != i {
            self.parent[i] = self.find(self.parent[i]);
        }
        self.parent[i]
    }
}`,
    steps: [
      { id: 's1', description: 'find() with path compression', codeLineHighlight: [4, 5, 6, 7, 8], visualState: { data: { parent: [0, 0, 1, 2] } } },
    ],
  },
];
