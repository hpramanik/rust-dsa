import { Algorithm } from '@/lib/types';

export const phase4Algorithms: Algorithm[] = [
  {
    id: 'quick-sort',
    number: 31,
    title: 'Quick Sort (Generic)',
    definition: `Quick Sort is a highly efficient, divide-and-conquer sorting algorithm developed by Tony Hoare in 1959. It works by selecting a 'pivot' element and partitioning the array so elements smaller than the pivot come before it and larger elements come after.`,
    realWorldApplications: [
      'Standard library sort implementations',
      'Database query optimization',
      'File system sorting',
      'Numerical computing libraries',
    ],
    problemStatement: 'Sort an array efficiently using the divide-and-conquer approach with partitioning around a pivot element.',
    logic: 'Divide-and-conquer sorting: partition around pivot, recursively sort partitions.',
    rustFocus: 'Trait Bounds (T: Ord + Copy)',
    rustFeatureDetails: 'Generic functions require trait bounds to specify what operations are available. Ord enables comparison, Copy allows value duplication.',
    visualizationType: 'array',
    complexity: { time: 'O(n log n) avg', space: 'O(log n)' },
    code: `fn quick_sort<T: Ord + Copy>(arr: &mut [T]) {
    if arr.len() <= 1 { return; }
    let p = partition(arr);
    quick_sort(&mut arr[..p]);
    quick_sort(&mut arr[p + 1..]);
}`,
    steps: [
      { id: 's1', description: 'Define generic function with Ord + Copy bounds', codeLineHighlight: [1], visualState: { data: { array: [64, 34, 25, 12, 22] } } },
      { id: 's2', description: 'Partition around pivot', codeLineHighlight: [3], visualState: { data: { array: [12, 22, 25, 64, 34], pivot: 22 } } },
      { id: 's3', description: 'Recursively sort left and right', codeLineHighlight: [4, 5], visualState: { data: { array: [12, 22, 25, 34, 64] } } },
    ],
  },
  {
    id: 'merge-sort',
    number: 32,
    title: 'Merge Sort (Generic)',
    definition: `Merge Sort is a stable, divide-and-conquer sorting algorithm invented by John von Neumann in 1945. It divides the array into halves, recursively sorts each half, and merges the sorted halves.`,
    realWorldApplications: [
      'External sorting (sorting data too large for memory)',
      'Linked list sorting (efficient without random access)',
      'Stable sorting requirements',
      'Parallel sorting implementations',
    ],
    problemStatement: 'Sort an array using divide-and-conquer by dividing, sorting recursively, and merging sorted halves.',
    logic: 'Divide array in half, recursively sort, merge sorted halves.',
    rustFocus: 'Clone Trait',
    rustFeatureDetails: 'Clone is required to duplicate elements during merge. Unlike Copy, Clone can involve heap allocations.',
    visualizationType: 'array',
    complexity: { time: 'O(n log n)', space: 'O(n)' },
    code: `fn merge_sort<T: Ord + Clone>(arr: &mut [T]) {
    if arr.len() <= 1 { return; }
    let mid = arr.len() / 2;
    merge_sort(&mut arr[..mid]);
    merge_sort(&mut arr[mid..]);
    let left = arr[..mid].to_vec();
    let right = arr[mid..].to_vec();
    merge(arr, &left, &right);
}`,
    steps: [
      { id: 's1', description: 'Clone trait allows to_vec() on slices', codeLineHighlight: [1, 6, 7], visualState: { data: { array: [38, 27, 43, 3, 9] } } },
      { id: 's2', description: 'Recursively sort halves', codeLineHighlight: [4, 5], visualState: { data: { left: [27, 38], right: [3, 9, 43] } } },
      { id: 's3', description: 'Merge sorted halves', codeLineHighlight: [8], visualState: { data: { array: [3, 9, 27, 38, 43] } } },
    ],
  },
  {
    id: 'heap-sort',
    number: 33,
    title: 'Heap Sort',
    definition: `Heap Sort uses a binary heap data structure to sort elements. It builds a max-heap from the input array, then repeatedly extracts the maximum element and places it at the end.`,
    realWorldApplications: [
      'Systems with limited memory',
      'Real-time systems requiring predictable performance',
      'Operating system schedulers',
      'Priority queue implementations',
    ],
    problemStatement: 'Sort an array by first building a heap structure, then repeatedly extracting the maximum element.',
    logic: 'Build max-heap from array, repeatedly extract max to sort.',
    rustFocus: 'BinaryHeap::from',
    rustFeatureDetails: 'BinaryHeap::from(vec) builds a heap in O(n) time using heapify, more efficient than n insertions.',
    visualizationType: 'heap',
    complexity: { time: 'O(n log n)', space: 'O(n)' },
    code: `use std::collections::BinaryHeap;

fn heap_sort(arr: &mut [i32]) {
    let mut heap = BinaryHeap::from(arr.to_vec());
    for i in (0..arr.len()).rev() {
        arr[i] = heap.pop().unwrap();
    }
}`,
    steps: [
      { id: 's1', description: 'Build heap from array in O(n)', codeLineHighlight: [4], visualState: { data: { array: [12, 11, 13, 5, 6, 7] } } },
      { id: 's2', description: 'Pop max elements into array from end', codeLineHighlight: [5, 6], visualState: { data: { heap: [12, 11, 7, 5, 6], sorted: [13] } } },
      { id: 's3', description: 'Array is sorted ascending', codeLineHighlight: [6], visualState: { data: { array: [5, 6, 7, 11, 12, 13] } } },
    ],
  },
  {
    id: 'generic-binary-search',
    number: 34,
    title: 'Generic Binary Search',
    definition: `Binary search on generic types demonstrates how Rust's trait system enables writing algorithms that work with any ordered type. The standard library's binary_search method returns a Result indicating whether the element was found and where to insert if not.`,
    realWorldApplications: [
      'Library and framework generic implementations',
      'Database index lookups',
      'Finding insertion points',
      'Polymorphic search functions',
    ],
    problemStatement: 'Search for an element in a sorted collection of any orderable type.',
    logic: 'Use Rust\'s standard library binary_search method on any Ord type.',
    rustFocus: 'Standard Library Usage',
    rustFeatureDetails: 'slice.binary_search() returns Result<found_idx, insert_idx>. Ok means found, Err gives where to insert.',
    visualizationType: 'array',
    complexity: { time: 'O(log n)', space: 'O(1)' },
    code: `fn search<T: Ord>(arr: &[T], target: &T) -> Result<usize, usize> {
    arr.binary_search(target)
}

// Usage:
// Ok(idx) => found at idx
// Err(idx) => not found, would insert at idx`,
    steps: [
      { id: 's1', description: 'Call built-in binary_search on slice', codeLineHighlight: [1, 2], visualState: { data: { array: [1, 3, 5, 7, 9], target: 5 } } },
      { id: 's2', description: 'Result::Ok contains found index', codeLineHighlight: [5, 6], visualState: { data: { array: [1, 3, 5, 7, 9], found: 2 } } },
    ],
  },
  {
    id: 'shell-sort',
    number: 35,
    title: 'Shell Sort',
    definition: `Shell Sort, invented by Donald Shell in 1959, is an optimization of insertion sort. It starts by sorting elements far apart, progressively reducing the gap between elements to be compared.`,
    realWorldApplications: [
      'Embedded systems with memory constraints',
      'Sorting nearly-sorted data',
      'Educational demonstration of algorithm optimization',
    ],
    problemStatement: 'Sort an array using a gap-based insertion sort that progressively reduces the gap size.',
    logic: 'Insertion sort with decreasing gap sequence for better performance.',
    rustFocus: 'Gap Sequence',
    rustFeatureDetails: 'Shell sort uses gaps to move elements faster initially. Gap halves each iteration until reaching 1.',
    visualizationType: 'array',
    complexity: { time: 'O(n^1.5)', space: 'O(1)' },
    code: `fn shell_sort<T: Ord + Copy>(arr: &mut [T]) {
    let mut gap = arr.len() / 2;
    while gap > 0 {
        for i in gap..arr.len() {
            let temp = arr[i];
            let mut j = i;
            while j >= gap && arr[j - gap] > temp {
                arr[j] = arr[j - gap];
                j -= gap;
            }
            arr[j] = temp;
        }
        gap /= 2;
    }
}`,
    steps: [
      { id: 's1', description: 'Start with large gap', codeLineHighlight: [2], visualState: { data: { array: [12, 34, 54, 2, 3], gap: 2 } } },
      { id: 's2', description: 'Perform gapped insertion sort', codeLineHighlight: [4, 5, 6, 7, 8, 9, 10, 11], visualState: { data: { array: [12, 2, 3, 34, 54], gap: 2 } } },
      { id: 's3', description: 'Reduce gap until 1 (normal insertion)', codeLineHighlight: [13], visualState: { data: { array: [2, 3, 12, 34, 54], gap: 1 } } },
    ],
  },
  {
    id: 'bst',
    number: 36,
    title: 'Binary Search Tree',
    definition: `A Binary Search Tree (BST) is a tree data structure where each node has at most two children, and for every node, all values in its left subtree are less than its value, and all values in its right subtree are greater.`,
    realWorldApplications: [
      'Database indexing',
      'Symbol tables in compilers',
      'Auto-complete and spell-checking',
      'Priority scheduling',
    ],
    problemStatement: 'Implement a tree structure that maintains sorted order and supports efficient search, insert, and delete operations.',
    logic: 'Tree where left children are smaller, right children are larger.',
    rustFocus: 'impl<T: Ord>',
    rustFeatureDetails: 'Implementations can have trait bounds. impl<T: Ord> means the BST only works with ordered types.',
    visualizationType: 'tree',
    complexity: { time: 'O(log n) avg', space: 'O(n)' },
    code: `struct BST<T: Ord> {
    root: Option<Box<BSTNode<T>>>,
}

impl<T: Ord> BST<T> {
    fn insert(&mut self, val: T) { /* ... */ }
    fn contains(&self, val: &T) -> bool { /* ... */ }
}`,
    steps: [
      { id: 's1', description: 'BST struct with Ord bound', codeLineHighlight: [1, 2, 3], visualState: { data: { tree: null } } },
      { id: 's2', description: 'impl block inherits trait bound', codeLineHighlight: [5], visualState: { data: { tree: { val: 5, left: { val: 3 }, right: { val: 7 } } } } },
    ],
  },
  {
    id: 'trie',
    number: 37,
    title: 'Trie (Prefix Tree)',
    definition: `A Trie is a tree-like data structure used for storing strings where each node represents a character. It enables O(m) prefix lookups where m is the word length, making it ideal for autocomplete and spell-checking.`,
    realWorldApplications: [
      'Autocomplete in search engines',
      'Spell checkers and dictionaries',
      'IP routing tables',
      'T9 predictive text input',
    ],
    problemStatement: 'Implement a data structure that efficiently stores strings and supports prefix-based search operations.',
    logic: 'Tree for storing strings where each node represents a character.',
    rustFocus: 'HashMap for Children',
    rustFeatureDetails: 'Using HashMap<char, Trie> for children supports any Unicode character, unlike fixed-size arrays.',
    visualizationType: 'tree',
    complexity: { time: 'O(m) per operation', space: 'O(n * m)' },
    code: `use std::collections::HashMap;

#[derive(Default)]
struct Trie {
    children: HashMap<char, Trie>,
    is_end: bool,
}

impl Trie {
    fn insert(&mut self, word: &str) {
        let mut node = self;
        for c in word.chars() {
            node = node.children.entry(c).or_default();
        }
        node.is_end = true;
    }
}`,
    steps: [
      { id: 's1', description: 'HashMap<char, Trie> for flexible children', codeLineHighlight: [5], visualState: { data: { trie: {} } } },
      { id: 's2', description: 'entry().or_default() creates nodes as needed', codeLineHighlight: [13], visualState: { data: { word: 'apple', path: ['a', 'p', 'p', 'l', 'e'] } } },
      { id: 's3', description: 'Mark end of word', codeLineHighlight: [15], visualState: { data: { trie: { a: { p: { p: { l: { e: { end: true } } } } } } } } },
    ],
  },
  {
    id: 'set',
    number: 38,
    title: 'Set Implementation',
    definition: `A Set is a collection that contains only unique elements. This implementation demonstrates the newtype pattern in Rust, where wrapping a type creates a new type with a restricted API.`,
    realWorldApplications: [
      'Removing duplicates from data',
      'Membership testing',
      'Mathematical set operations',
      'Tag and category systems',
    ],
    problemStatement: 'Implement a collection that only stores unique elements and supports membership testing.',
    logic: 'Collection with unique elements using newtype pattern.',
    rustFocus: 'NewType Pattern',
    rustFeatureDetails: 'Wrapping a type in a tuple struct creates a new type with restricted API. Set<T>(Vec<T>) only allows set operations.',
    visualizationType: 'custom',
    complexity: { time: 'O(n) contains', space: 'O(n)' },
    code: `struct Set<T>(Vec<T>);

impl<T: PartialEq> Set<T> {
    fn new() -> Self { Set(Vec::new()) }
    fn add(&mut self, elem: T) {
        if !self.0.contains(&elem) { self.0.push(elem); }
    }
    fn contains(&self, elem: &T) -> bool { self.0.contains(elem) }
}`,
    steps: [
      { id: 's1', description: 'NewType: struct Set<T>(Vec<T>)', codeLineHighlight: [1], visualState: { data: { set: [] } } },
      { id: 's2', description: 'Check before adding to ensure uniqueness', codeLineHighlight: [6], visualState: { data: { set: [1, 2, 3], adding: 2, exists: true } } },
    ],
  },
  {
    id: 'comparator-sort',
    number: 39,
    title: 'Comparator Sorting',
    definition: `Comparator sorting allows customizing sort order using a comparison function. This pattern demonstrates Rust's powerful closure system and trait bounds for flexible, reusable sorting functions.`,
    realWorldApplications: [
      'Custom sorting (by name, date, priority)',
      'Case-insensitive string sorting',
      'Multi-key sorting',
      'Reverse or partial ordering',
    ],
    problemStatement: 'Sort a collection using a custom comparison function rather than the default ordering.',
    logic: 'Sort with custom comparison using closures.',
    rustFocus: 'Closure Trait Bounds',
    rustFeatureDetails: 'F: Fn(&T, &T) -> Ordering specifies a closure that compares two references and returns an ordering.',
    visualizationType: 'array',
    complexity: { time: 'O(n log n)', space: 'O(1)' },
    code: `use std::cmp::Ordering;

fn sort_by<T, F>(arr: &mut [T], compare: F)
where F: Fn(&T, &T) -> Ordering {
    arr.sort_by(compare);
}

// Usage:
sort_by(&mut nums, |a, b| b.cmp(a)); // Descending`,
    steps: [
      { id: 's1', description: 'Fn trait bound for comparison closure', codeLineHighlight: [3, 4], visualState: { data: { array: [3, 1, 4, 1, 5] } } },
      { id: 's2', description: 'Custom comparator for descending order', codeLineHighlight: [9], visualState: { data: { array: [5, 4, 3, 1, 1], order: 'descending' } } },
    ],
  },
  {
    id: 'map-filter-fold',
    number: 40,
    title: 'Map/Filter/Fold',
    definition: `Map, Filter, and Fold are the three fundamental functional programming operations. Map transforms each element, Filter selects elements matching a condition, and Fold reduces a collection to a single value. Together they form the basis of declarative data processing.`,
    realWorldApplications: [
      'Data transformation pipelines',
      'ETL (Extract, Transform, Load) processes',
      'React/Redux state management',
      'Database query operations',
    ],
    problemStatement: 'Transform, filter, or reduce a collection using functional programming patterns with generic closures.',
    logic: 'Functional programming primitives with generic closures.',
    rustFocus: 'Iterator Traits',
    rustFeatureDetails: 'Iterator adapters like map, filter, fold take closures. Each has specific trait bounds for the closure type.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(n)' },
    code: `fn transform<T, U, F: Fn(T) -> U>(input: Vec<T>, f: F) -> Vec<U> {
    input.into_iter().map(f).collect()
}

fn filter_vec<T, F: Fn(&T) -> bool>(input: Vec<T>, f: F) -> Vec<T> {
    input.into_iter().filter(f).collect()
}

fn fold_vec<T, U, F: Fn(U, T) -> U>(input: Vec<T>, init: U, f: F) -> U {
    input.into_iter().fold(init, f)
}`,
    steps: [
      { id: 's1', description: 'Map transforms each element', codeLineHighlight: [1, 2, 3], visualState: { data: { input: [1, 2, 3], output: [1, 4, 9], op: 'square' } } },
      { id: 's2', description: 'Filter keeps matching elements', codeLineHighlight: [5, 6, 7], visualState: { data: { input: [1, 2, 3, 4], output: [2, 4], op: 'even' } } },
      { id: 's3', description: 'Fold accumulates into single value', codeLineHighlight: [9, 10, 11], visualState: { data: { input: [1, 2, 3], output: 6, op: 'sum' } } },
    ],
  },
];
