import { Algorithm } from '@/lib/types';

export const phase2Algorithms: Algorithm[] = [
  {
    id: 'linear-search',
    number: 11,
    title: 'Linear Search',
    definition: `Linear Search (also known as Sequential Search) is the simplest searching algorithm that checks each element in a collection one by one until the target is found or the end is reached. While not efficient for large datasets, it works on unsorted data and requires no preprocessing.`,
    realWorldApplications: [
      'Small dataset searches where overhead of sorting is not justified',
      'Finding items in unsorted lists',
      'Searching through linked lists',
      'Base case comparisons in more complex algorithms',
    ],
    problemStatement: 'Given an array and a target value, find the index of the target in the array, or indicate that it does not exist.',
    logic: 'Iterate through the array sequentially, comparing each element with the target until a match is found.',
    rustFocus: 'Slices (&[T])',
    rustFeatureDetails: 'Slices allow accepting any contiguous collection without taking ownership. They can be created from arrays, vectors, or other slices.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(1)' },
    code: `fn linear_search(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &item) in arr.iter().enumerate() {
        if item == target {
            return Some(i);
        }
    }
    None
}`,
    steps: [
      { id: 's1', description: 'Accept slice and target value', codeLineHighlight: [1], visualState: { data: { array: [64, 34, 25, 12, 22], target: 12 } } },
      { id: 's2', description: 'Iterate with enumerate()', codeLineHighlight: [2], visualState: { data: { array: [64, 34, 25, 12, 22], highlights: [0] } } },
      { id: 's3', description: 'Compare and return on match', codeLineHighlight: [3, 4], visualState: { data: { array: [64, 34, 25, 12, 22], highlights: [3] } } },
    ],
  },
  {
    id: 'binary-search',
    number: 12,
    title: 'Binary Search',
    definition: `Binary Search is an efficient search algorithm that works on sorted arrays by repeatedly dividing the search interval in half. It compares the target with the middle element and eliminates half of the remaining elements with each comparison, achieving logarithmic time complexity.`,
    realWorldApplications: [
      'Dictionary and phone book lookups',
      'Database indexing and query optimization',
      'Finding insertion points in sorted data',
      'Version control bisect operations (git bisect)',
      'Library catalog systems',
    ],
    problemStatement: 'Given a sorted array and a target value, find the index of the target using the minimum number of comparisons.',
    logic: 'For sorted arrays: compare target with middle element. If less, search left half. If greater, search right half.',
    rustFocus: 'Ordering Enum',
    rustFeatureDetails: 'std::cmp::Ordering has three variants: Less, Equal, Greater. The cmp() method returns this enum for three-way comparison.',
    visualizationType: 'array',
    complexity: { time: 'O(log n)', space: 'O(1)' },
    code: `fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    let (mut low, mut high) = (0, arr.len());
    while low < high {
        let mid = low + (high - low) / 2;
        match arr[mid].cmp(&target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
        }
    }
    None
}`,
    steps: [
      { id: 's1', description: 'Initialize low and high bounds', codeLineHighlight: [2], visualState: { data: { array: [1, 3, 5, 7, 9, 11], pointers: { low: 0, high: 6 } } } },
      { id: 's2', description: 'Calculate mid point safely', codeLineHighlight: [4], visualState: { data: { array: [1, 3, 5, 7, 9, 11], highlights: [3] } } },
      { id: 's3', description: 'Match on Ordering enum', codeLineHighlight: [5, 6, 7, 8], visualState: { data: { array: [1, 3, 5, 7, 9, 11], highlights: [3] } } },
    ],
  },
  {
    id: 'bubble-sort',
    number: 13,
    title: 'Bubble Sort',
    definition: `Bubble Sort is a simple comparison-based sorting algorithm that repeatedly steps through the list, compares adjacent elements, and swaps them if they are in the wrong order. The algorithm gets its name from the way larger elements "bubble up" to the end of the list. While simple to understand and implement, it is not efficient for large datasets.`,
    realWorldApplications: [
      'Educational tool for teaching sorting concepts',
      'Sorting small datasets where simplicity is preferred',
      'Detection of already-sorted data (with optimization flag)',
      'Situations with limited memory for temporary storage',
    ],
    problemStatement: 'Given an unsorted array, rearrange the elements in ascending order by repeatedly comparing and swapping adjacent elements.',
    logic: 'Repeatedly swap adjacent elements if they are in wrong order. Largest elements bubble up.',
    rustFocus: 'Mutable Slices (&mut [T])',
    rustFeatureDetails: '&mut [T] allows in-place modification. The swap() method safely exchanges elements without manual temp variables.',
    visualizationType: 'array',
    complexity: { time: 'O(n²)', space: 'O(1)' },
    code: `fn bubble_sort(arr: &mut [i32]) {
    for i in 0..arr.len() {
        for j in 0..arr.len().saturating_sub(1 + i) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}`,
    steps: [
      { id: 's1', description: 'Outer loop for passes', codeLineHighlight: [2], visualState: { data: { array: [64, 34, 25, 12, 22] } } },
      { id: 's2', description: 'Inner loop for comparisons', codeLineHighlight: [3], visualState: { data: { array: [64, 34, 25, 12, 22], comparing: [0, 1] } } },
      { id: 's3', description: 'Swap if out of order', codeLineHighlight: [4, 5], visualState: { data: { array: [34, 64, 25, 12, 22], swapped: [0, 1] } } },
    ],
  },
  {
    id: 'selection-sort',
    number: 14,
    title: 'Selection Sort',
    definition: `Selection Sort is an in-place comparison sorting algorithm that divides the input into a sorted and unsorted region. It repeatedly selects the smallest (or largest) element from the unsorted region and moves it to the sorted region. It minimizes the number of swaps compared to other O(n²) algorithms.`,
    realWorldApplications: [
      'Sorting small lists where swap cost is high',
      'Systems with limited memory for auxiliary storage',
      'Teaching sorting algorithm concepts',
      'Situations where minimizing swaps is important',
    ],
    problemStatement: 'Given an unsorted array, sort it by repeatedly finding the minimum element and placing it at the beginning of the unsorted portion.',
    logic: 'Find minimum in unsorted portion and swap with first unsorted element.',
    rustFocus: 'Nested Ranges',
    rustFeatureDetails: 'Ranges can start from computed values: (i+1)..len, avoiding off-by-one errors.',
    visualizationType: 'array',
    complexity: { time: 'O(n²)', space: 'O(1)' },
    code: `fn selection_sort(arr: &mut [i32]) {
    for i in 0..arr.len() {
        let mut min_idx = i;
        for j in (i + 1)..arr.len() {
            if arr[j] < arr[min_idx] { min_idx = j; }
        }
        arr.swap(i, min_idx);
    }
}`,
    steps: [
      { id: 's1', description: 'Track minimum index', codeLineHighlight: [3], visualState: { data: { array: [64, 25, 12, 22, 11], min: 0 } } },
      { id: 's2', description: 'Find minimum in unsorted', codeLineHighlight: [4, 5], visualState: { data: { array: [64, 25, 12, 22, 11], highlights: [4] } } },
      { id: 's3', description: 'Swap to sorted position', codeLineHighlight: [7], visualState: { data: { array: [11, 25, 12, 22, 64], sorted: [0] } } },
    ],
  },
  {
    id: 'insertion-sort',
    number: 15,
    title: 'Insertion Sort',
    definition: `Insertion Sort builds the final sorted array one item at a time by repeatedly taking the next element and inserting it into its correct position among the previously sorted elements. It is very efficient for small data sets and nearly-sorted data, often used as the base case in hybrid sorting algorithms like Timsort.`,
    realWorldApplications: [
      'Sorting playing cards in hand (how humans naturally sort)',
      'Online algorithms where data arrives one element at a time',
      'Hybrid sorting algorithms (Timsort uses it for small runs)',
      'Nearly-sorted data where few elements are out of place',
    ],
    problemStatement: 'Given an unsorted array, sort it by building a sorted portion one element at a time, inserting each new element in its correct position.',
    logic: 'Build sorted array one item at a time by inserting each element in its correct position.',
    rustFocus: 'While Loop State',
    rustFeatureDetails: 'While loops are ideal when iteration count is unknown and condition depends on changing values.',
    visualizationType: 'array',
    complexity: { time: 'O(n²)', space: 'O(1)' },
    code: `fn insertion_sort(arr: &mut [i32]) {
    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1;
        }
    }
}`,
    steps: [
      { id: 's1', description: 'Start from second element', codeLineHighlight: [2], visualState: { data: { array: [12, 11, 13, 5, 6], current: 1 } } },
      { id: 's2', description: 'Move left while greater', codeLineHighlight: [4], visualState: { data: { array: [12, 11, 13, 5, 6], comparing: [0, 1] } } },
      { id: 's3', description: 'Swap into position', codeLineHighlight: [5, 6], visualState: { data: { array: [11, 12, 13, 5, 6], sorted: [0, 1] } } },
    ],
  },
  {
    id: 'array-reversal',
    number: 16,
    title: 'Array Reversal',
    definition: `Array reversal is a fundamental operation that reverses the order of elements in an array in-place. The two-pointer technique used here is a classic algorithm pattern where pointers at opposite ends move toward each other while performing operations (swapping in this case).`,
    realWorldApplications: [
      'String manipulation (reversing words, sentences)',
      'Implementing stack operations with arrays',
      'Data transformation pipelines',
      'UI animations and scroll behavior',
    ],
    problemStatement: 'Given an array, reverse its elements in-place without using additional storage.',
    logic: 'Use two pointers at opposite ends, swap and move toward center.',
    rustFocus: 'Two-Pointer Technique',
    rustFeatureDetails: 'Classic pattern with left and right indices, common for reversing, palindromes, and two-sum problems.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(1)' },
    code: `fn reverse_array(arr: &mut [i32]) {
    let (mut left, mut right) = (0, arr.len() - 1);
    while left < right {
        arr.swap(left, right);
        left += 1;
        right -= 1;
    }
}`,
    steps: [
      { id: 's1', description: 'Initialize two pointers', codeLineHighlight: [2], visualState: { data: { array: [1, 2, 3, 4, 5], pointers: { left: 0, right: 4 } } } },
      { id: 's2', description: 'Swap at both ends', codeLineHighlight: [4], visualState: { data: { array: [5, 2, 3, 4, 1], swapped: [0, 4] } } },
      { id: 's3', description: 'Move pointers inward', codeLineHighlight: [5, 6], visualState: { data: { array: [5, 4, 3, 2, 1], pointers: { left: 2, right: 2 } } } },
    ],
  },
  {
    id: 'find-duplicate',
    number: 17,
    title: 'Find Duplicate',
    definition: `Finding duplicates is a common data validation problem. Using a HashSet provides O(1) lookup time to check if an element has been seen before, making the overall algorithm O(n). This pattern is fundamental for stream processing and data deduplication.`,
    realWorldApplications: [
      'Data cleaning and deduplication',
      'Detecting fraud in transaction logs',
      'Finding repeated entries in databases',
      'Plagiarism detection systems',
    ],
    problemStatement: 'Given an array of integers, find and return the first duplicate element, or indicate none exist.',
    logic: 'Track seen numbers in HashSet. When inserting, check if already exists.',
    rustFocus: 'HashSet Ownership',
    rustFeatureDetails: 'HashSet::insert() returns false if element already existed. This enables the pattern: if !seen.insert(x) { found duplicate }.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(n)' },
    code: `fn find_duplicate(arr: &[i32]) -> Option<i32> {
    let mut seen = HashSet::new();
    for &x in arr {
        if !seen.insert(x) { return Some(x); }
    }
    None
}`,
    steps: [
      { id: 's1', description: 'Create empty HashSet', codeLineHighlight: [2], visualState: { data: { array: [1, 3, 4, 2, 2], seen: [] } } },
      { id: 's2', description: 'Check if insert fails', codeLineHighlight: [4], visualState: { data: { array: [1, 3, 4, 2, 2], seen: [1, 3, 4, 2], current: 4 } } },
      { id: 's3', description: 'Return duplicate found', codeLineHighlight: [4], visualState: { data: { array: [1, 3, 4, 2, 2], duplicate: 2 } } },
    ],
  },
  {
    id: 'rotate-array',
    number: 18,
    title: 'Rotate Array',
    definition: `Array rotation shifts all elements by k positions, either left or right. The three-reversal algorithm is an elegant O(n) time, O(1) space solution that works by reversing the entire array, then reversing the first k elements and the remaining elements separately.`,
    realWorldApplications: [
      'Circular buffer implementations',
      'Image rotation algorithms',
      'Scheduling and time-slot rotation',
      'Cryptographic algorithms (bit rotation)',
    ],
    problemStatement: 'Given an array and a number k, rotate the array elements to the right by k positions.',
    logic: 'Shift elements right by k positions using three reversals.',
    rustFocus: 'Slice Methods',
    rustFeatureDetails: 'rotate_right(), rotate_left(), and reverse() are optimized slice methods using memmove internally.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(1)' },
    code: `fn rotate(arr: &mut [i32], k: usize) {
    let k = k % arr.len();
    arr.reverse();
    arr[..k].reverse();
    arr[k..].reverse();
}`,
    steps: [
      { id: 's1', description: 'Normalize k with modulo', codeLineHighlight: [2], visualState: { data: { array: [1, 2, 3, 4, 5, 6, 7], k: 3 } } },
      { id: 's2', description: 'Reverse entire array', codeLineHighlight: [3], visualState: { data: { array: [7, 6, 5, 4, 3, 2, 1] } } },
      { id: 's3', description: 'Reverse portions', codeLineHighlight: [4, 5], visualState: { data: { array: [5, 6, 7, 1, 2, 3, 4] } } },
    ],
  },
  {
    id: 'two-sum',
    number: 19,
    title: 'Two Sum',
    definition: `Two Sum is a classic algorithmic problem that asks to find two numbers in an array that add up to a target value. The HashMap approach provides O(n) time complexity by storing complements and checking for their existence in a single pass through the array.`,
    realWorldApplications: [
      'Financial calculations (finding pairs that sum to a budget)',
      'E-commerce (finding product combinations at a price point)',
      'Puzzle games and constraint satisfaction',
      'Building blocks for more complex algorithms (3Sum, 4Sum)',
    ],
    problemStatement: 'Given an array of integers and a target sum, find two numbers that add up to the target and return their indices.',
    logic: 'For each element, check if complement (target - element) exists in HashMap.',
    rustFocus: 'HashMap Entry API',
    rustFeatureDetails: 'entry().or_insert() and entry().or_default() provide efficient key existence check and insertion in one operation.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(n)' },
    code: `fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut map = HashMap::new();
    for (i, &n) in nums.iter().enumerate() {
        let complement = target - n;
        if let Some(&idx) = map.get(&complement) {
            return Some((idx, i));
        }
        map.insert(n, i);
    }
    None
}`,
    steps: [
      { id: 's1', description: 'Create HashMap for lookups', codeLineHighlight: [2], visualState: { data: { array: [2, 7, 11, 15], target: 9 } } },
      { id: 's2', description: 'Calculate complement', codeLineHighlight: [4], visualState: { data: { array: [2, 7, 11, 15], current: 0, complement: 7 } } },
      { id: 's3', description: 'Find matching pair', codeLineHighlight: [5, 6], visualState: { data: { array: [2, 7, 11, 15], result: [0, 1] } } },
    ],
  },
  {
    id: 'move-zeroes',
    number: 20,
    title: 'Move Zeroes',
    definition: `Move Zeroes is an array partitioning problem that demonstrates the write-pointer pattern. By maintaining a pointer for where to write the next non-zero element, we can move all zeros to the end while preserving the relative order of non-zero elements in a single pass.`,
    realWorldApplications: [
      'Data compaction in databases',
      'Memory management and defragmentation',
      'Filtering null values in data processing',
      'Game development (removing destroyed objects)',
    ],
    problemStatement: 'Given an array of integers, move all zeros to the end while maintaining the relative order of non-zero elements.',
    logic: 'Maintain write position for non-zero elements, swap when found.',
    rustFocus: 'In-place Mutation',
    rustFeatureDetails: 'The write-pointer pattern: maintain an index for where to place next valid element, only swap when positions differ.',
    visualizationType: 'array',
    complexity: { time: 'O(n)', space: 'O(1)' },
    code: `fn move_zeroes(nums: &mut [i32]) {
    let mut write = 0;
    for i in 0..nums.len() {
        if nums[i] != 0 {
            if i != write { nums.swap(write, i); }
            write += 1;
        }
    }
}`,
    steps: [
      { id: 's1', description: 'Initialize write pointer', codeLineHighlight: [2], visualState: { data: { array: [0, 1, 0, 3, 12], write: 0 } } },
      { id: 's2', description: 'Find non-zero element', codeLineHighlight: [4], visualState: { data: { array: [0, 1, 0, 3, 12], current: 1, write: 0 } } },
      { id: 's3', description: 'Swap and advance write', codeLineHighlight: [5, 6], visualState: { data: { array: [1, 3, 12, 0, 0] } } },
    ],
  },
];
