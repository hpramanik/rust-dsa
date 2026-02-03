import { Algorithm } from '@/lib/types';

export const phase6Algorithms: Algorithm[] = [
  { id: 'bellman-ford', number: 51, title: 'Bellman-Ford Algorithm',
    definition: `Bellman-Ford finds shortest paths from a source to all vertices, even with negative edge weights. It detects negative cycles by checking if any edge can still be relaxed after V-1 iterations.`,
    realWorldApplications: ['Currency exchange arbitrage detection', 'Network routing with various costs', 'Detecting negative cycles in financial models'],
    problemStatement: 'Find shortest paths from source to all vertices in a graph that may contain negative edge weights.',
    logic: 'Shortest paths with negative weights. Relax all edges V-1 times.', rustFocus: 'Edge List Iteration', rustFeatureDetails: 'Process edges as tuples (u, v, w). Simple iteration over edge list V-1 times.', visualizationType: 'graph', complexity: { time: 'O(VE)', space: 'O(V)' },
    code: `fn bellman_ford(edges: &[(usize, usize, i32)], n: usize, start: usize) -> Vec<i32> {
    let mut dist = vec![i32::MAX; n];
    dist[start] = 0;
    for _ in 0..n-1 {
        for &(u, v, w) in edges {
            if dist[u] != i32::MAX && dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
            }
        }
    }
    dist
}`,
    steps: [{ id: 's1', description: 'Relax edges V-1 times', codeLineHighlight: [4, 5, 6, 7], visualState: { data: { iteration: 1 } } }],
  },
  { id: 'floyd-warshall', number: 52, title: 'Floyd-Warshall',
    definition: `Floyd-Warshall computes shortest paths between all pairs of vertices using dynamic programming. It works by considering each vertex as an intermediate point.`,
    realWorldApplications: ['Dense graph shortest paths', 'Transitive closure computation', 'Finding graph diameter'],
    problemStatement: 'Find the shortest paths between all pairs of vertices in a weighted graph.',
    logic: 'All-pairs shortest paths using dynamic programming.', rustFocus: '2D Matrix Mutation', rustFeatureDetails: 'Use &mut Vec<Vec<i32>> to modify distance matrix in-place.', visualizationType: 'matrix', complexity: { time: 'O(V³)', space: 'O(V²)' },
    code: `fn floyd_warshall(n: usize, dist: &mut Vec<Vec<i32>>) {
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if dist[i][k] != i32::MAX && dist[k][j] != i32::MAX {
                    dist[i][j] = dist[i][j].min(dist[i][k] + dist[k][j]);
                }
            }
        }
    }
}`,
    steps: [{ id: 's1', description: 'Triple nested loop: k, i, j', codeLineHighlight: [2, 3, 4], visualState: { data: { k: 0 } } }],
  },
  { id: 'topological-sort', number: 53, title: 'Topological Sort',
    definition: `Topological Sort arranges DAG vertices in linear order such that for every edge (u,v), u appears before v. Kahn's algorithm uses indegree counting.`,
    realWorldApplications: ['Build system dependency resolution', 'Course prerequisites ordering', 'Task scheduling'],
    problemStatement: 'Order vertices of a DAG so that every directed edge points from earlier to later in the sequence.',
    logic: 'Linear ordering of DAG vertices. Use Kahn\'s algorithm with indegree.', rustFocus: 'Indegree Counting', rustFeatureDetails: 'Count incoming edges, process nodes with indegree 0, decrement neighbors.', visualizationType: 'graph', complexity: { time: 'O(V+E)', space: 'O(V)' },
    code: `fn topo_sort(adj: &[Vec<usize>]) -> Vec<usize> {
    let mut indegree = vec![0; adj.len()];
    for neighbors in adj { for &v in neighbors { indegree[v] += 1; } }
    let mut queue: VecDeque<_> = (0..adj.len()).filter(|&i| indegree[i] == 0).collect();
    let mut result = Vec::new();
    while let Some(u) = queue.pop_front() {
        result.push(u);
        for &v in &adj[u] { indegree[v] -= 1; if indegree[v] == 0 { queue.push_back(v); } }
    }
    result
}`,
    steps: [{ id: 's1', description: 'Start with indegree-0 nodes', codeLineHighlight: [4], visualState: { data: { queue: [0], result: [] } } }],
  },
  { id: 'tarjan-scc', number: 54, title: 'Tarjan\'s SCC',
    definition: `Tarjan's Algorithm finds all strongly connected components in a directed graph using a single DFS. It tracks low-link values to identify component roots.`,
    realWorldApplications: ['Social network community detection', 'Circuit analysis', 'Compiler optimization (dead code)'],
    problemStatement: 'Find all maximal sets of vertices where every vertex is reachable from every other vertex in the set.',
    logic: 'Find strongly connected components using single DFS.', rustFocus: 'Low-link Values', rustFeatureDetails: 'Track discovery time and lowest reachable node. SCC root when id == low.', visualizationType: 'graph', complexity: { time: 'O(V+E)', space: 'O(V)' },
    code: `// Uses ids[], low[], on_stack[], stack
// When ids[u] == low[u], pop SCC from stack`,
    steps: [{ id: 's1', description: 'Track low-link values during DFS', codeLineHighlight: [1, 2], visualState: { data: { stack: [], sccs: [] } } }],
  },
  { id: 'kosaraju', number: 55, title: 'Kosaraju\'s Algorithm',
    definition: `Kosaraju's Algorithm finds SCCs using two DFS passes: first on original graph to get finish order, then on transpose in reverse order.`,
    realWorldApplications: ['Web page clustering', 'Recommender systems', 'Database transaction cycles'],
    problemStatement: 'Find strongly connected components using two-pass DFS approach.',
    logic: 'Two-pass DFS: first on original graph for finish order, second on transpose.', rustFocus: 'Graph Transpose', rustFeatureDetails: 'Build reverse graph by swapping edge directions. Two separate DFS passes.', visualizationType: 'graph', complexity: { time: 'O(V+E)', space: 'O(V)' },
    code: `// Pass 1: DFS on original, record finish order
// Pass 2: DFS on transpose in reverse finish order`,
    steps: [{ id: 's1', description: 'Build transpose graph', codeLineHighlight: [1, 2], visualState: { data: { pass: 1 } } }],
  },
  { id: 'astar', number: 56, title: 'A* Search',
    definition: `A* combines Dijkstra's algorithm with heuristics for informed search. It uses f(n) = g(n) + h(n) where g is cost so far and h is estimated cost to goal.`,
    realWorldApplications: ['Video game pathfinding', 'Robotics navigation', 'Route planning'],
    problemStatement: 'Find the shortest path using a heuristic to guide the search toward the goal.',
    logic: 'Dijkstra with heuristic for informed search.', rustFocus: 'Closure for Heuristic', rustFeatureDetails: 'Pass heuristic as closure: H: Fn(usize) -> i32. f(n) = g(n) + h(n).', visualizationType: 'graph', complexity: { time: 'O(E log V)', space: 'O(V)' },
    code: `fn astar<H: Fn(usize) -> i32>(adj: &[Vec<(usize, i32)>], start: usize, goal: usize, h: H) -> Option<i32> {
    // Priority by f = g + h
}`,
    steps: [{ id: 's1', description: 'Heuristic guides search toward goal', codeLineHighlight: [1], visualState: { data: { current: 0, goal: 5 } } }],
  },
  { id: 'ford-fulkerson', number: 57, title: 'Ford-Fulkerson',
    definition: `Ford-Fulkerson computes maximum flow in a network by repeatedly finding augmenting paths and pushing flow along them until no path exists.`,
    realWorldApplications: ['Network bandwidth allocation', 'Water distribution systems', 'Airline scheduling'],
    problemStatement: 'Find the maximum flow from source to sink in a flow network.',
    logic: 'Max flow by finding augmenting paths using DFS.', rustFocus: 'Residual Graph Mutation', rustFeatureDetails: 'Modify capacity matrix in-place: forward -= flow, backward += flow.', visualizationType: 'graph', complexity: { time: 'O(E × max_flow)', space: 'O(V²)' },
    code: `// Find path from source to sink
// Push flow, update residual capacities`,
    steps: [{ id: 's1', description: 'Find augmenting path with DFS', codeLineHighlight: [1, 2], visualState: { data: { flow: 0 } } }],
  },
  { id: 'edmonds-karp', number: 58, title: 'Edmonds-Karp',
    definition: `Edmonds-Karp is Ford-Fulkerson with BFS for finding augmenting paths, guaranteeing polynomial O(VE²) time complexity.`,
    realWorldApplications: ['Network flow optimization', 'Bipartite matching', 'Project selection'],
    problemStatement: 'Find maximum flow using BFS to guarantee polynomial time complexity.',
    logic: 'Ford-Fulkerson with BFS for polynomial time guarantee.', rustFocus: 'BFS for Shortest Path', rustFeatureDetails: 'BFS finds shortest augmenting path, giving O(VE²) time complexity.', visualizationType: 'graph', complexity: { time: 'O(VE²)', space: 'O(V²)' },
    code: `// Use BFS instead of DFS for augmenting paths`,
    steps: [{ id: 's1', description: 'BFS finds shortest augmenting path', codeLineHighlight: [1], visualState: { data: { flow: 0 } } }],
  },
  { id: 'hopcroft-karp', number: 59, title: 'Bipartite Matching',
    definition: `Bipartite Matching finds the maximum set of edges where no two edges share a vertex. It uses augmenting paths in a bipartite graph.`,
    realWorldApplications: ['Job assignment problems', 'Stable marriage problem', 'Resource allocation'],
    problemStatement: 'Find the maximum matching in a bipartite graph.',
    logic: 'Maximum matching in bipartite graph using augmenting paths.', rustFocus: 'DFS Augmenting Paths', rustFeatureDetails: 'Try to find augmenting path for each unmatched vertex using DFS.', visualizationType: 'graph', complexity: { time: 'O(E√V)', space: 'O(V)' },
    code: `fn try_match(u: usize, adj: &[Vec<usize>], match_r: &mut [usize]) -> bool { /* DFS */ }`,
    steps: [{ id: 's1', description: 'Find augmenting paths from unmatched vertices', codeLineHighlight: [1], visualState: { data: { matching: 0 } } }],
  },
  { id: 'bipartite-matching', number: 60, title: 'Hungarian Algorithm',
    definition: `The Hungarian Algorithm solves the assignment problem, finding the optimal assignment of workers to tasks that minimizes total cost.`,
    realWorldApplications: ['Task assignment optimization', 'Resource allocation', 'Wedding seating arrangements'],
    problemStatement: 'Find an optimal one-to-one assignment that minimizes total cost.',
    logic: 'Optimal assignment using augmenting paths.', rustFocus: 'Matrix Operations', rustFeatureDetails: 'Work with cost matrix, perform row/column reductions and augmentations.', visualizationType: 'matrix', complexity: { time: 'O(V³)', space: 'O(V²)' },
    code: `// Reduce rows and columns, find optimal assignment`,
    steps: [{ id: 's1', description: 'Initialize assignment matrix', codeLineHighlight: [1], visualState: { data: { assignment: [] } } }],
  },
];
