import { Algorithm } from '@/lib/types';

export const phase3Algorithms: Algorithm[] = [
  {
    id: 'linked-list',
    number: 21,
    title: 'Singly Linked List',
    definition: `A linked list is a linear data structure where elements (nodes) are connected via pointers rather than contiguous memory locations. Each node contains data and a reference to the next node. Unlike arrays, linked lists allow efficient insertion/deletion at any position but sacrifice random access.`,
    realWorldApplications: [
      'Implementing undo functionality in editors',
      'Browser history navigation (back/forward)',
      'Music playlists and photo albums',
      'Memory allocation management',
    ],
    problemStatement: 'Implement a data structure that supports efficient insertion and deletion at any position without needing contiguous memory.',
    logic: 'Linked list with nodes containing value and pointer to next node. Use Box for heap allocation of recursive types.',
    rustFocus: 'Box (Heap Allocation)',
    rustFeatureDetails: 'Box<T> is required for recursive types. Without it, the compiler cannot determine the size of a self-referential struct. Box provides indirection with a known pointer size.',
    visualizationType: 'linked-list',
    complexity: { time: 'O(1) push/pop', space: 'O(n)' },
    code: `struct Node<T> {
    val: T,
    next: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    fn push(&mut self, val: T) {
        let old = std::mem::replace(&mut self.next, None);
        self.next = Some(Box::new(Node { val, next: old }));
    }
}`,
    steps: [
      { id: 's1', description: 'Define Node with Option<Box<Node>> for recursive structure', codeLineHighlight: [1, 2, 3, 4], visualState: { data: { nodes: [1, 2, 3] } } },
      { id: 's2', description: 'Use std::mem::replace to safely swap ownership', codeLineHighlight: [7], visualState: { data: { nodes: [1, 2, 3], action: 'replace' } } },
      { id: 's3', description: 'Create new boxed node and link to chain', codeLineHighlight: [8], visualState: { data: { nodes: [4, 1, 2, 3] } } },
    ],
  },
  {
    id: 'stack',
    number: 22,
    title: 'Stack (Vec-based)',
    definition: `A stack is a Last-In-First-Out (LIFO) data structure where elements are added and removed from the same end (the "top"). It models many real-world scenarios from browser back buttons to undo operations. The name comes from the physical analogy of a stack of plates.`,
    realWorldApplications: [
      'Function call management (call stack)',
      'Undo/Redo operations in applications',
      'Expression evaluation and parsing',
      'Backtracking algorithms (maze solving, DFS)',
    ],
    problemStatement: 'Implement a data structure with O(1) push and pop operations that follows Last-In-First-Out ordering.',
    logic: 'LIFO data structure wrapping Vec to expose only stack operations.',
    rustFocus: 'Composition Pattern',
    rustFeatureDetails: 'Wrapping Vec creates a restricted, type-safe API. Users can only use stack operations (push, pop, peek), preventing accidental index access.',
    visualizationType: 'stack',
    complexity: { time: 'O(1)', space: 'O(n)' },
    code: `struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn push(&mut self, val: T) { self.items.push(val); }
    fn pop(&mut self) -> Option<T> { self.items.pop() }
    fn peek(&self) -> Option<&T> { self.items.last() }
}`,
    steps: [
      { id: 's1', description: 'Wrap Vec in a struct for restricted API', codeLineHighlight: [1, 2, 3], visualState: { data: { stack: [] } } },
      { id: 's2', description: 'Push delegates to Vec::push', codeLineHighlight: [6], visualState: { data: { stack: [1, 2, 3] } } },
      { id: 's3', description: 'Pop returns Option<T> from top', codeLineHighlight: [7], visualState: { data: { stack: [1, 2], popped: 3 } } },
    ],
  },
  {
    id: 'queue',
    number: 23,
    title: 'Queue (VecDeque)',
    definition: `A queue is a First-In-First-Out (FIFO) data structure where elements are added at the rear and removed from the front. It models waiting lines and is fundamental to BFS algorithms, job scheduling, and event processing systems.`,
    realWorldApplications: [
      'Print job scheduling',
      'Breadth-First Search traversal',
      'Message queues and event handling',
      'CPU task scheduling',
    ],
    problemStatement: 'Implement a data structure with O(1) enqueue and dequeue operations that follows First-In-First-Out ordering.',
    logic: 'FIFO data structure using VecDeque for O(1) operations at both ends.',
    rustFocus: 'VecDeque (Ring Buffer)',
    rustFeatureDetails: 'VecDeque is a double-ended queue using a ring buffer internally. Unlike Vec, it provides O(1) push/pop at both front and back.',
    visualizationType: 'queue',
    complexity: { time: 'O(1)', space: 'O(n)' },
    code: `use std::collections::VecDeque;

struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    fn enqueue(&mut self, val: T) { self.items.push_back(val); }
    fn dequeue(&mut self) -> Option<T> { self.items.pop_front() }
}`,
    steps: [
      { id: 's1', description: 'Import VecDeque from std::collections', codeLineHighlight: [1], visualState: { data: { queue: [] } } },
      { id: 's2', description: 'Enqueue adds to back', codeLineHighlight: [8], visualState: { data: { queue: [1, 2, 3] } } },
      { id: 's3', description: 'Dequeue removes from front', codeLineHighlight: [9], visualState: { data: { queue: [2, 3], dequeued: 1 } } },
    ],
  },
  {
    id: 'binary-tree',
    number: 24,
    title: 'Binary Tree Traversal',
    definition: `A binary tree is a hierarchical data structure where each node has at most two children (left and right). Tree traversals systematically visit every node exactly once. The three main traversals differ in when the root is visited: Inorder (L-Root-R), Preorder (Root-L-R), and Postorder (L-R-Root).`,
    realWorldApplications: [
      'File system directory structures',
      'HTML DOM tree manipulation',
      'Decision trees in machine learning',
      'Expression parsing and compilation',
    ],
    problemStatement: 'Given a binary tree, visit all nodes in a specific order (inorder, preorder, or postorder) and collect the values.',
    logic: 'Traverse binary tree in different orders: Inorder (L-Root-R), Preorder (Root-L-R), Postorder (L-R-Root).',
    rustFocus: 'Box & Option Combo',
    rustFeatureDetails: 'Option<Box<TreeNode<T>>> is the idiomatic Rust pattern for tree children. Option handles missing children, Box provides heap allocation.',
    visualizationType: 'tree',
    complexity: { time: 'O(n)', space: 'O(h)' },
    code: `struct TreeNode<T> {
    val: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

fn inorder<T: Clone>(node: &Option<Box<TreeNode<T>>>, result: &mut Vec<T>) {
    if let Some(n) = node {
        inorder(&n.left, result);
        result.push(n.val.clone());
        inorder(&n.right, result);
    }
}`,
    steps: [
      { id: 's1', description: 'Define tree node with Option<Box<>> children', codeLineHighlight: [1, 2, 3, 4, 5], visualState: { data: { tree: { val: 1, left: { val: 2 }, right: { val: 3 } } } } },
      { id: 's2', description: 'Pattern match with if let Some(n)', codeLineHighlight: [8], visualState: { data: { tree: { val: 1 }, current: 'root' } } },
      { id: 's3', description: 'Recursively traverse left, visit, traverse right', codeLineHighlight: [9, 10, 11], visualState: { data: { result: [2, 1, 3] } } },
    ],
  },
  {
    id: 'heap',
    number: 25,
    title: 'Min/Max Heap',
    definition: `A heap is a complete binary tree where each parent node satisfies a heap property: in a max-heap, parents are larger than children; in a min-heap, parents are smaller. Heaps provide O(log n) insertion and extraction of the min/max element, making them ideal for priority queues.`,
    realWorldApplications: [
      'Priority queues in task schedulers',
      'Dijkstra and Prim graph algorithms',
      'Finding k largest/smallest elements',
      'Heap sort algorithm',
    ],
    problemStatement: 'Implement a data structure that efficiently supports insertion and extraction of the minimum or maximum element.',
    logic: 'Use BinaryHeap for max-heap, wrap with Reverse<T> for min-heap behavior.',
    rustFocus: 'Reverse Wrapper',
    rustFeatureDetails: 'std::cmp::Reverse<T> inverts the Ord comparison. Wrapping values in Reverse turns a max-heap into a min-heap.',
    visualizationType: 'heap',
    complexity: { time: 'O(log n) push/pop', space: 'O(n)' },
    code: `use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn k_smallest(nums: Vec<i32>, k: usize) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for n in nums {
        heap.push(n);
        if heap.len() > k { heap.pop(); }
    }
    heap.into_sorted_vec()
}`,
    steps: [
      { id: 's1', description: 'BinaryHeap is a max-heap by default', codeLineHighlight: [1, 2], visualState: { data: { heap: [] } } },
      { id: 's2', description: 'Push elements, pop when exceeding k', codeLineHighlight: [6, 7, 8], visualState: { data: { heap: [5, 3, 1], k: 3 } } },
      { id: 's3', description: 'Convert to sorted vec for result', codeLineHighlight: [10], visualState: { data: { result: [1, 3, 5] } } },
    ],
  },
  {
    id: 'expression-parsing',
    number: 26,
    title: 'Expression Parsing (AST)',
    definition: `An Abstract Syntax Tree (AST) is a tree representation of the syntactic structure of source code or expressions. Each node represents a construct (operation, value, etc.). ASTs are fundamental to compilers, interpreters, and static analysis tools.`,
    realWorldApplications: [
      'Compiler and interpreter design',
      'Code formatting and linting tools',
      'Mathematical expression evaluators',
      'Domain-specific language implementation',
    ],
    problemStatement: 'Parse and evaluate a mathematical expression by representing it as a tree structure where operators are internal nodes and values are leaves.',
    logic: 'Represent mathematical expressions as an Abstract Syntax Tree using enums with data.',
    rustFocus: 'Enums with Data (ADTs)',
    rustFeatureDetails: 'Rust enums are Algebraic Data Types. Each variant can hold different types of data, enabling type-safe expression trees.',
    visualizationType: 'tree',
    complexity: { time: 'O(n)', space: 'O(n)' },
    code: `enum Expr {
    Val(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(expr: &Expr) -> i32 {
    match expr {
        Expr::Val(x) => *x,
        Expr::Add(l, r) => eval(l) + eval(r),
        Expr::Mul(l, r) => eval(l) * eval(r),
    }
}`,
    steps: [
      { id: 's1', description: 'Define enum variants for each expression type', codeLineHighlight: [1, 2, 3, 4, 5], visualState: { data: { expr: 'Add(Val(2), Val(3))' } } },
      { id: 's2', description: 'Pattern match to evaluate recursively', codeLineHighlight: [8, 9, 10, 11], visualState: { data: { expr: 'Add(Val(2), Val(3))', result: 5 } } },
    ],
  },
  {
    id: 'rpn-calculator',
    number: 27,
    title: 'RPN Calculator',
    definition: `Reverse Polish Notation (RPN), also known as postfix notation, places operators after their operands (e.g., "3 4 +" instead of "3 + 4"). This eliminates the need for parentheses and makes evaluation straightforward with a stack. RPN was popularized by HP calculators.`,
    realWorldApplications: [
      'HP scientific calculators',
      'Stack-based programming languages (Forth, PostScript)',
      'Compiler intermediate representations',
      'Expression evaluation in interpreters',
    ],
    problemStatement: 'Given an expression in Reverse Polish Notation, evaluate it using a stack-based approach.',
    logic: 'Evaluate Reverse Polish Notation expressions using a stack.',
    rustFocus: 'Stack-based Evaluation',
    rustFeatureDetails: 'RPN naturally maps to stack operations. Push numbers, pop operands for operators, push result.',
    visualizationType: 'stack',
    complexity: { time: 'O(n)', space: 'O(n)' },
    code: `fn rpn(tokens: &[&str]) -> i32 {
    let mut stack = Vec::new();
    for t in tokens {
        match *t {
            "+" => { let (b, a) = (stack.pop().unwrap(), stack.pop().unwrap()); stack.push(a + b); }
            "*" => { let (b, a) = (stack.pop().unwrap(), stack.pop().unwrap()); stack.push(a * b); }
            n => stack.push(n.parse().unwrap()),
        }
    }
    stack.pop().unwrap()
}`,
    steps: [
      { id: 's1', description: 'Create stack for operands', codeLineHighlight: [2], visualState: { data: { tokens: ['2', '3', '+'], stack: [] } } },
      { id: 's2', description: 'Push numbers, pop for operators', codeLineHighlight: [4, 5, 6, 7], visualState: { data: { stack: [2, 3], current: '+' } } },
      { id: 's3', description: 'Return final result from stack', codeLineHighlight: [10], visualState: { data: { stack: [5], result: 5 } } },
    ],
  },
  {
    id: 'valid-parentheses',
    number: 28,
    title: 'Valid Parentheses',
    definition: `Balanced parentheses checking is a classic computer science problem that uses a stack to verify that every opening bracket has a matching closing bracket in the correct order. This pattern is fundamental to syntax validation in compilers and text editors.`,
    realWorldApplications: [
      'Compiler syntax validation',
      'Code editor bracket matching',
      'HTML/XML tag validation',
      'Mathematical expression validation',
    ],
    problemStatement: 'Given a string containing brackets, determine if the brackets are balanced (each opening bracket has a matching closing bracket in the correct order).',
    logic: 'Check if brackets are balanced using a stack to track expected closing brackets.',
    rustFocus: 'Pattern Matching',
    rustFeatureDetails: 'Push expected closing bracket on open. On close, compare with stack top. Empty stack at end means balanced.',
    visualizationType: 'stack',
    complexity: { time: 'O(n)', space: 'O(n)' },
    code: `fn is_valid(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' => stack.push(')'),
            '{' => stack.push('}'),
            '[' => stack.push(']'),
            c => if stack.pop() != Some(c) { return false; },
        }
    }
    stack.is_empty()
}`,
    steps: [
      { id: 's1', description: 'Push expected closing bracket for each opener', codeLineHighlight: [5, 6, 7], visualState: { data: { input: '([{}])', stack: [')', ']', '}'] } } },
      { id: 's2', description: 'Compare closing bracket with stack top', codeLineHighlight: [8], visualState: { data: { stack: [')', ']'], matched: '}' } } },
      { id: 's3', description: 'Empty stack means balanced', codeLineHighlight: [11], visualState: { data: { stack: [], result: true } } },
    ],
  },
  {
    id: 'circular-buffer',
    number: 29,
    title: 'Circular Buffer',
    definition: `A circular buffer (also known as a ring buffer) is a fixed-size data structure that uses modulo arithmetic to wrap around, treating the end as connected to the beginning. It efficiently handles streaming data by overwriting old data when full, avoiding memory allocation overhead.`,
    realWorldApplications: [
      'Audio/video streaming buffers',
      'Keyboard input buffering',
      'Network packet processing',
      'Log file rotation',
    ],
    problemStatement: 'Implement a fixed-size buffer that efficiently handles continuous data streaming by wrapping around when full.',
    logic: 'Fixed-size buffer that wraps around using modulo arithmetic.',
    rustFocus: 'Modulo Wrap Pattern',
    rustFeatureDetails: 'Use index % capacity to wrap indices. When full, new data overwrites oldest.',
    visualizationType: 'array',
    complexity: { time: 'O(1)', space: 'O(n)' },
    code: `struct CircularBuffer<T> {
    data: Vec<Option<T>>,
    head: usize,
    tail: usize,
    capacity: usize,
}

impl<T> CircularBuffer<T> {
    fn push(&mut self, val: T) {
        self.data[self.tail] = Some(val);
        self.tail = (self.tail + 1) % self.capacity;
    }
}`,
    steps: [
      { id: 's1', description: 'Track head and tail positions', codeLineHighlight: [3, 4], visualState: { data: { buffer: [null, null, null], head: 0, tail: 0 } } },
      { id: 's2', description: 'Use modulo to wrap around', codeLineHighlight: [11], visualState: { data: { buffer: [1, 2, 3], head: 0, tail: 0 } } },
    ],
  },
  {
    id: 'group-anagrams',
    number: 30,
    title: 'Group Anagrams',
    definition: `Anagrams are words formed by rearranging the letters of another word. Grouping anagrams efficiently requires a canonical representation of each word (typically sorted characters) as a hash key. This pattern demonstrates the power of HashMap for grouping problems.`,
    realWorldApplications: [
      'Word games and puzzles',
      'Search engines (query expansion)',
      'Plagiarism detection',
      'Spell checking and suggestions',
    ],
    problemStatement: 'Given a list of strings, group together strings that are anagrams of each other.',
    logic: 'Group strings by their sorted character representation using HashMap.',
    rustFocus: 'HashMap Entry API',
    rustFeatureDetails: 'entry().or_default() creates a default value if key does not exist, enabling clean grouping patterns.',
    visualizationType: 'custom',
    complexity: { time: 'O(n * k log k)', space: 'O(n)' },
    code: `use std::collections::HashMap;

fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<Vec<char>, Vec<String>> = HashMap::new();
    for s in strs {
        let mut key: Vec<char> = s.chars().collect();
        key.sort();
        map.entry(key).or_default().push(s);
    }
    map.into_values().collect()
}`,
    steps: [
      { id: 's1', description: 'Create sorted char key for each string', codeLineHighlight: [6, 7], visualState: { data: { input: 'eat', key: 'aet' } } },
      { id: 's2', description: 'Use entry API to group by key', codeLineHighlight: [8], visualState: { data: { groups: { aet: ['eat', 'tea', 'ate'] } } } },
      { id: 's3', description: 'Collect values into result', codeLineHighlight: [10], visualState: { data: { result: [['eat', 'tea', 'ate'], ['tan', 'nat']] } } },
    ],
  },
];
