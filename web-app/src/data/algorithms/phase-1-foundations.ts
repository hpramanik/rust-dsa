import type { Algorithm } from '@/lib/types';

export const phase1Algorithms: Algorithm[] = [
  {
    id: 'gcd',
    number: 1,
    title: 'Euclidean Algorithm (GCD)',
    phase: 1,
    phaseName: 'Foundations',
    definition: `The Euclidean Algorithm is one of the oldest algorithms still in common use, dating back to around 300 BC when it appeared in Euclid's "Elements." It efficiently computes the Greatest Common Divisor (GCD) of two integers—the largest positive integer that divides both numbers without leaving a remainder. The algorithm works by repeatedly applying the principle that gcd(a, b) = gcd(b, a mod b) until the remainder becomes zero.`,
    realWorldApplications: [
      'Simplifying fractions (reducing 8/12 to 2/3)',
      'RSA cryptography for computing modular inverses',
      'Computer graphics for calculating aspect ratios',
      'Music theory for finding common rhythmic patterns',
      'Scheduling problems to find common time intervals',
    ],
    problemStatement: 'Given two positive integers a and b, find the largest integer that divides both a and b exactly (with no remainder).',
    logic: 'Repeatedly replace the larger number with the remainder of the larger divided by the smaller until the remainder is 0. The last non-zero remainder is the GCD.',
    rustFocus: 'Explicit Mutability',
    rustFeatureDetails: `In Rust, variables are immutable by default (\`let a = 5\`). This is a deliberate design choice that helps prevent bugs and makes code easier to reason about.

To allow a variable to change, we must explicitly mark it with \`mut\`: \`let mut a = 5\`. This makes state changes visible and intentional.

The \`mut\` keyword signals to both the compiler and other developers that this variable's value will be modified during execution.`,
    code: `fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

fn main() {
    let result = gcd(48, 18);
    println!("GCD of 48 and 18 is: {}", result);
}`,
    steps: [
      {
        id: 's0',
        description: 'Start with a = 48 and b = 18. We want to find the Greatest Common Divisor.',
        codeLineHighlight: [1],
        visualState: { type: 'number', data: { a: 48, b: 18 } },
        variables: { a: 48, b: 18 },
      },
      {
        id: 's1',
        description: 'Check if b != 0. Since b = 18 ≠ 0, we enter the loop.',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { a: 48, b: 18, condition: 'b != 0 is true' } },
        variables: { a: 48, b: 18 },
      },
      {
        id: 's2',
        description: 'Store b (18) in temp. Calculate new b = a % b = 48 % 18 = 12.',
        codeLineHighlight: [3, 4],
        visualState: { type: 'number', data: { a: 48, b: 12, temp: 18, formula: '48 % 18 = 12' } },
        variables: { a: 48, b: 12, temp: 18 },
      },
      {
        id: 's3',
        description: 'Set a = temp = 18. Now a = 18, b = 12.',
        codeLineHighlight: [5],
        visualState: { type: 'number', data: { a: 18, b: 12 } },
        variables: { a: 18, b: 12 },
      },
      {
        id: 's4',
        description: 'Check if b != 0. Since b = 12 ≠ 0, continue the loop.',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { a: 18, b: 12, condition: 'b != 0 is true' } },
        variables: { a: 18, b: 12 },
      },
      {
        id: 's5',
        description: 'Calculate new b = 18 % 12 = 6. Set a = 12.',
        codeLineHighlight: [3, 4, 5],
        visualState: { type: 'number', data: { a: 12, b: 6, formula: '18 % 12 = 6' } },
        variables: { a: 12, b: 6 },
      },
      {
        id: 's6',
        description: 'Check if b != 0. Since b = 6 ≠ 0, continue the loop.',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { a: 12, b: 6, condition: 'b != 0 is true' } },
        variables: { a: 12, b: 6 },
      },
      {
        id: 's7',
        description: 'Calculate new b = 12 % 6 = 0. Set a = 6.',
        codeLineHighlight: [3, 4, 5],
        visualState: { type: 'number', data: { a: 6, b: 0, formula: '12 % 6 = 0' } },
        variables: { a: 6, b: 0 },
      },
      {
        id: 's8',
        description: 'Check if b != 0. Since b = 0, exit the loop.',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { a: 6, b: 0, condition: 'b != 0 is false' } },
        variables: { a: 6, b: 0 },
      },
      {
        id: 's9',
        description: 'Return a = 6. The GCD of 48 and 18 is 6!',
        codeLineHighlight: [7],
        visualState: { type: 'number', data: { result: 6 } },
        variables: { result: 6 },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(log(min(a, b)))', space: 'O(1)' },
    playground: {
      task: 'Implement the `gcd` function using the Euclidean algorithm. It must take two `u64` parameters and return their Greatest Common Divisor. Your `main` should print the GCD of 48 and 18.',
      template: `fn gcd(mut a: u64, mut b: u64) -> u64 {
    // TODO: implement the Euclidean algorithm
    // Hint: use a while loop and the modulo operator
    0
}

fn main() {
    let result = gcd(48, 18);
    println!("GCD of 48 and 18 is: {}", result);
}`,
      expectedOutput: 'GCD of 48 and 18 is: 6',
      hints: [
        'The Euclidean algorithm repeatedly replaces (a, b) with (b, a % b) until b is 0.',
        'Use a temporary variable: `let temp = b; b = a % b; a = temp;`',
        'When the loop ends, return `a` — that is the GCD.',
      ],
    },
  },
  {
    id: 'fibonacci',
    number: 2,
    title: 'Fibonacci Sequence (Iterative)',
    phase: 1,
    phaseName: 'Foundations',
    definition: `The Fibonacci Sequence is a series of numbers where each number is the sum of the two preceding ones, starting from 0 and 1. Named after the Italian mathematician Leonardo of Pisa (known as Fibonacci), who introduced it to Western mathematics in his 1202 book "Liber Abaci." The sequence appears throughout nature, art, and mathematics.`,
    realWorldApplications: [
      'Financial market analysis (Fibonacci retracements)',
      'Nature patterns (spiral arrangements in sunflowers, pinecones)',
      'Algorithm analysis (worst-case for Euclidean algorithm)',
      'Computer science (heap data structure analysis)',
      'Art and architecture (golden ratio aesthetics)',
    ],
    problemStatement: 'Given an integer n, compute the nth number in the Fibonacci sequence where F(0)=0, F(1)=1, and F(n)=F(n-1)+F(n-2).',
    logic: 'Start with 0 and 1. The next number is the sum of the previous two. Iterate n times to get the nth Fibonacci number.',
    rustFocus: 'Tuple Destructuring',
    rustFeatureDetails: `Rust allows simultaneous variable updates using tuple destructuring: \`(a, b) = (b, a + b)\`.

This elegant syntax avoids the need for a temporary variable that would be required in many other languages. The right side is evaluated completely before assignment.

This pattern is especially useful for swap operations and when updating multiple related values atomically.`,
    code: `fn fibonacci(n: u32) -> u32 {
    let (mut a, mut b) = (0, 1);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

fn main() {
    for i in 0..10 {
        println!("F({}) = {}", i, fibonacci(i));
    }
}`,
    steps: [
      {
        id: 's0',
        description: 'Initialize a = 0 and b = 1. These represent F(0) and F(1).',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { a: 0, b: 1, n: 7 } },
        variables: { a: 0, b: 1, n: 7 },
      },
      {
        id: 's1',
        description: 'Iteration 1: (a, b) = (b, a+b) = (1, 0+1) = (1, 1)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 1, b: 1, iteration: 1, formula: '(1, 0+1)' } },
        variables: { a: 1, b: 1, iteration: 1 },
      },
      {
        id: 's2',
        description: 'Iteration 2: (a, b) = (b, a+b) = (1, 1+1) = (1, 2)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 1, b: 2, iteration: 2, formula: '(1, 1+1)' } },
        variables: { a: 1, b: 2, iteration: 2 },
      },
      {
        id: 's3',
        description: 'Iteration 3: (a, b) = (b, a+b) = (2, 1+2) = (2, 3)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 2, b: 3, iteration: 3, formula: '(2, 1+2)' } },
        variables: { a: 2, b: 3, iteration: 3 },
      },
      {
        id: 's4',
        description: 'Iteration 4: (a, b) = (b, a+b) = (3, 2+3) = (3, 5)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 3, b: 5, iteration: 4, formula: '(3, 2+3)' } },
        variables: { a: 3, b: 5, iteration: 4 },
      },
      {
        id: 's5',
        description: 'Iteration 5: (a, b) = (b, a+b) = (5, 3+5) = (5, 8)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 5, b: 8, iteration: 5, formula: '(5, 3+5)' } },
        variables: { a: 5, b: 8, iteration: 5 },
      },
      {
        id: 's6',
        description: 'Iteration 6: (a, b) = (b, a+b) = (8, 5+8) = (8, 13)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 8, b: 13, iteration: 6, formula: '(8, 5+8)' } },
        variables: { a: 8, b: 13, iteration: 6 },
      },
      {
        id: 's7',
        description: 'Iteration 7: (a, b) = (b, a+b) = (13, 8+13) = (13, 21)',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { a: 13, b: 21, iteration: 7, formula: '(13, 8+13)' } },
        variables: { a: 13, b: 21, iteration: 7 },
      },
      {
        id: 's8',
        description: 'Loop complete. Return a = 13. F(7) = 13!',
        codeLineHighlight: [6],
        visualState: { type: 'number', data: { result: 13, sequence: '0, 1, 1, 2, 3, 5, 8, 13' } },
        variables: { result: 13 },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(n)', space: 'O(1)' },
    playground: {
      task: 'Implement `fibonacci(n: u32) -> u32` using Rust tuple destructuring. Your `main` should print F(0) through F(9), one per line, in the format: `F(i) = value`.',
      template: `fn fibonacci(n: u32) -> u32 {
    // TODO: implement iterative Fibonacci using tuple destructuring
    // Start with (a, b) = (0, 1) and loop n times
    0
}

fn main() {
    for i in 0..10 {
        println!("F({}) = {}", i, fibonacci(i));
    }
}`,
      expectedOutput: `F(0) = 0
F(1) = 1
F(2) = 1
F(3) = 2
F(4) = 3
F(5) = 5
F(6) = 8
F(7) = 13
F(8) = 21
F(9) = 34`,
      hints: [
        'Initialize `let (mut a, mut b) = (0u32, 1u32);` and loop `n` times.',
        'Inside the loop use tuple destructuring: `(a, b) = (b, a + b);`',
        'After the loop, return `a` — it holds the nth Fibonacci number.',
      ],
    },
  },
  {
    id: 'fizzbuzz',
    number: 3,
    title: 'FizzBuzz',
    phase: 1,
    phaseName: 'Foundations',
    definition: `FizzBuzz is a classic programming exercise often used in coding interviews to test basic programming skills and understanding of conditionals. Originally a children's game used to teach division, it became famous in software development after Jeff Atwood wrote about it in 2007, noting that many programmer candidates struggled with this simple problem.`,
    realWorldApplications: [
      'Programming interview screening',
      'Teaching basic control flow concepts',
      'Educational tool for divisibility rules',
      'Code golf and optimization challenges',
    ],
    problemStatement: 'Print numbers from 1 to n, but for multiples of 3 print "Fizz", for multiples of 5 print "Buzz", and for multiples of both print "FizzBuzz".',
    logic: 'Print "Fizz" for multiples of 3, "Buzz" for multiples of 5, "FizzBuzz" for multiples of both, and the number itself otherwise.',
    rustFocus: 'Pattern Matching',
    rustFeatureDetails: `Rust's \`match\` is an expression, not just a statement. It must be exhaustive (handle all cases) and returns a value.

Matching on a tuple \`(i % 3, i % 5)\` creates a clean truth table logic. The underscore \`_\` is a wildcard that matches anything.

Pattern matching is more powerful than switch statements in other languages because it can destructure complex data types.`,
    code: `fn fizzbuzz(n: u32) {
    for i in 1..=n {
        match (i % 3, i % 5) {
            (0, 0) => println!("FizzBuzz"),
            (0, _) => println!("Fizz"),
            (_, 0) => println!("Buzz"),
            _ => println!("{}", i),
        }
    }
}

fn main() {
    fizzbuzz(15);
}`,
    steps: [
      {
        id: 's0',
        description: 'Start loop from 1 to 15. Check i = 1.',
        codeLineHighlight: [2, 3],
        visualState: { type: 'number', data: { i: 1, mod3: 1, mod5: 1 } },
        variables: { i: 1, 'i%3': 1, 'i%5': 1 },
      },
      {
        id: 's1',
        description: 'i = 1: (1%3, 1%5) = (1, 1). No match for 0s, print "1".',
        codeLineHighlight: [7],
        visualState: { type: 'number', data: { i: 1, output: '1' } },
        variables: { i: 1, output: '1' },
      },
      {
        id: 's2',
        description: 'i = 3: (3%3, 3%5) = (0, 3). First element is 0, print "Fizz".',
        codeLineHighlight: [5],
        visualState: { type: 'number', data: { i: 3, mod3: 0, mod5: 3, output: 'Fizz' } },
        variables: { i: 3, 'i%3': 0, 'i%5': 3, output: 'Fizz' },
      },
      {
        id: 's3',
        description: 'i = 5: (5%3, 5%5) = (2, 0). Second element is 0, print "Buzz".',
        codeLineHighlight: [6],
        visualState: { type: 'number', data: { i: 5, mod3: 2, mod5: 0, output: 'Buzz' } },
        variables: { i: 5, 'i%3': 2, 'i%5': 0, output: 'Buzz' },
      },
      {
        id: 's4',
        description: 'i = 15: (15%3, 15%5) = (0, 0). Both are 0, print "FizzBuzz"!',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { i: 15, mod3: 0, mod5: 0, output: 'FizzBuzz' } },
        variables: { i: 15, 'i%3': 0, 'i%5': 0, output: 'FizzBuzz' },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(n)', space: 'O(1)' },
    playground: {
      task: 'Implement `fizzbuzz(n: u32)` using Rust pattern matching on a tuple. Call it with n = 15. For multiples of 3 print "Fizz", multiples of 5 print "Buzz", multiples of both print "FizzBuzz", otherwise print the number.',
      template: `fn fizzbuzz(n: u32) {
    for i in 1..=n {
        // TODO: use match (i % 3, i % 5) { ... }
    }
}

fn main() {
    fizzbuzz(15);
}`,
      expectedOutput: `1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz`,
      hints: [
        'Match on the tuple `(i % 3, i % 5)`. The patterns are `(0, 0)`, `(0, _)`, `(_, 0)`, and `_`.',
        '`(0, 0)` matches both divisible — print "FizzBuzz".',
        'The wildcard pattern `_` at the end handles everything else — print `"{}"` with `i`.',
      ],
    },
  },
  {
    id: 'factorial',
    number: 4,
    title: 'Factorial',
    phase: 1,
    phaseName: 'Foundations',
    definition: `The factorial of a non-negative integer n, denoted as n!, is the product of all positive integers less than or equal to n. The concept dates back to ancient mathematics and is fundamental to combinatorics. Special case: 0! = 1 by convention, which maintains consistency in mathematical formulas.`,
    realWorldApplications: [
      'Combinatorics (calculating permutations and combinations)',
      'Probability theory (calculating possible outcomes)',
      'Taylor series expansions in calculus',
      'Cryptography (calculating key space sizes)',
      'Statistical analysis (binomial coefficients)',
    ],
    problemStatement: 'Given a non-negative integer n, compute n! (n factorial), which is the product of all positive integers from 1 to n.',
    logic: 'Calculate the product of all integers from 1 to N. N! = 1 × 2 × 3 × ... × N.',
    rustFocus: 'Iterator Consumers',
    rustFeatureDetails: `Instead of a C-style for loop, Rust uses iterators with methods like \`product()\`, \`sum()\`, \`collect()\`.

The range \`1..=n\` creates an iterator from 1 to n (inclusive). The \`product()\` method consumes the iterator and multiplies all elements.

This is idiomatic Rust and often optimized by the compiler to be as fast as a manual loop, sometimes even using SIMD instructions.`,
    code: `fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

fn main() {
    println!("5! = {}", factorial(5));
    println!("10! = {}", factorial(10));
}`,
    steps: [
      {
        id: 's0',
        description: 'Call factorial(5). The range 1..=5 creates iterator [1, 2, 3, 4, 5].',
        codeLineHighlight: [1, 2],
        visualState: { type: 'array', data: { array: [1, 2, 3, 4, 5] } },
        variables: { n: 5, range: '1..=5' },
      },
      {
        id: 's1',
        description: 'product() multiplies all elements: 1 × 2 = 2',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { current: 2, formula: '1 × 2 = 2' } },
        variables: { product: 2 },
      },
      {
        id: 's2',
        description: 'Continue: 2 × 3 = 6',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { current: 6, formula: '2 × 3 = 6' } },
        variables: { product: 6 },
      },
      {
        id: 's3',
        description: 'Continue: 6 × 4 = 24',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { current: 24, formula: '6 × 4 = 24' } },
        variables: { product: 24 },
      },
      {
        id: 's4',
        description: 'Continue: 24 × 5 = 120. Return 120. 5! = 120!',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { result: 120, formula: '24 × 5 = 120' } },
        variables: { result: 120 },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(n)', space: 'O(1)' },
    playground: {
      task: 'Implement `factorial(n: u64) -> u64` using Rust iterator consumers (no explicit loop). Print 5! and 10!.',
      template: `fn factorial(n: u64) -> u64 {
    // TODO: use a range and .product() — no loops!
    0
}

fn main() {
    println!("5! = {}", factorial(5));
    println!("10! = {}", factorial(10));
}`,
      expectedOutput: `5! = 120
10! = 3628800`,
      hints: [
        'Create an inclusive range from 1 to n: `1..=n`.',
        'Call `.product()` on the range to multiply all elements together.',
        'Make sure to handle n = 0: `(1..=0)` produces an empty range, and `.product()` of an empty range is 1 (the identity for multiplication).',
      ],
    },
  },
  {
    id: 'sieve',
    number: 5,
    title: 'Sieve of Eratosthenes',
    phase: 1,
    phaseName: 'Foundations',
    definition: `The Sieve of Eratosthenes is an ancient algorithm for finding all prime numbers up to a given limit, attributed to the Greek mathematician Eratosthenes of Cyrene (276-194 BC). It works by iteratively marking the multiples of each prime number as composite, starting from 2. The name "sieve" comes from the process of filtering out composite numbers.`,
    realWorldApplications: [
      'Cryptography (generating prime numbers for RSA)',
      'Hash table sizing (finding prime bucket counts)',
      'Random number generation algorithms',
      'Mathematical research and number theory',
      'Computer security and encryption',
    ],
    problemStatement: 'Given a positive integer n, find all prime numbers less than or equal to n efficiently.',
    logic: 'Create a boolean array. Iterate from 2 to √N. If a number is prime, mark all its multiples as composite (not prime).',
    rustFocus: 'Vectors & Indexing',
    rustFeatureDetails: `\`vec![true; n]\` initializes a heap-allocated vector with n copies of true.

Rust strictly separates index types from integer math. We must cast explicitly using \`as usize\` when using integers as array indices.

The \`filter_map\` combines filtering and mapping in one step - it returns Some(value) for items to keep, None for items to discard.`,
    code: `fn sieve(limit: usize) -> Vec<usize> {
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    for num in 2..=((limit as f64).sqrt() as usize) {
        if is_prime[num] {
            let mut multiple = num * num;
            while multiple <= limit {
                is_prime[multiple] = false;
                multiple += num;
            }
        }
    }
    
    is_prime.iter().enumerate()
        .filter_map(|(i, &p)| if p { Some(i) } else { None })
        .collect()
}`,
    steps: [
      {
        id: 's0',
        description: 'Initialize is_prime array with all true, then mark 0 and 1 as false.',
        codeLineHighlight: [2, 3, 4],
        visualState: { type: 'array', data: { array: ['F', 'F', 'T', 'T', 'T', 'T', 'T', 'T', 'T', 'T'] } },
        variables: { limit: 10 },
      },
      {
        id: 's1',
        description: 'Start at num = 2. It\'s prime! Mark multiples: 4, 6, 8, 10 as false.',
        codeLineHighlight: [6, 7, 8, 9, 10, 11],
        visualState: { type: 'array', data: { array: ['F', 'F', 'T', 'T', 'F', 'T', 'F', 'T', 'F', 'T'], highlights: [4, 6, 8] } },
        variables: { num: 2, marking: '4, 6, 8, 10' },
      },
      {
        id: 's2',
        description: 'num = 3. It\'s prime! Mark multiples: 9 as false (6 already marked).',
        codeLineHighlight: [6, 7, 8, 9, 10, 11],
        visualState: { type: 'array', data: { array: ['F', 'F', 'T', 'T', 'F', 'T', 'F', 'T', 'F', 'F'], highlights: [9] } },
        variables: { num: 3, marking: '9' },
      },
      {
        id: 's3',
        description: 'Loop complete. Collect indices where is_prime[i] = true.',
        codeLineHighlight: [16, 17, 18],
        visualState: { type: 'number', data: { primes: [2, 3, 5, 7] } },
        variables: { result: '[2, 3, 5, 7]' },
      },
    ],
    visualizationType: 'array',
    complexity: { time: 'O(n log log n)', space: 'O(n)' },
    playground: {
      task: 'Implement `sieve(limit: usize) -> Vec<usize>` using the Sieve of Eratosthenes. Print all primes up to 30, space-separated on one line.',
      template: `fn sieve(limit: usize) -> Vec<usize> {
    // TODO: create a boolean vec, mark composites, collect primes
    vec![]
}

fn main() {
    let primes = sieve(30);
    let s: Vec<String> = primes.iter().map(|x| x.to_string()).collect();
    println!("{}", s.join(" "));
}`,
      expectedOutput: '2 3 5 7 11 13 17 19 23 29',
      hints: [
        'Start with `let mut is_prime = vec![true; limit + 1];` then set indices 0 and 1 to false.',
        'Outer loop from 2 to `(limit as f64).sqrt() as usize`. If `is_prime[num]`, mark all multiples starting at `num * num`.',
        'At the end, use `.iter().enumerate().filter_map(|(i, &p)| if p { Some(i) } else { None }).collect()`.',
      ],
    },
  },
  {
    id: 'prime-factors',
    number: 6,
    title: 'Prime Factorization',
    phase: 1,
    phaseName: 'Foundations',
    definition: `Prime factorization is the process of decomposing a composite number into a product of prime numbers. According to the Fundamental Theorem of Arithmetic, every integer greater than 1 can be represented uniquely as a product of prime numbers (up to the order of the factors). This decomposition is fundamental to number theory and cryptography.`,
    realWorldApplications: [
      'RSA encryption (security relies on difficulty of factoring large numbers)',
      'Simplifying fractions to lowest terms',
      'Finding least common multiples (LCM)',
      'Cryptanalysis and code breaking',
      'Database indexing optimization',
    ],
    problemStatement: 'Given a positive integer n, find all prime numbers that divide n exactly, including duplicates if a prime divides n multiple times.',
    logic: 'Divide n by d starting at 2. If divisible, add d to factors and divide n. Otherwise increment d. Continue until d² > n.',
    rustFocus: 'Loop Control',
    rustFeatureDetails: `The \`while\` loop allows indefinite iteration dependent on a condition. Unlike \`for\` loops over ranges, \`while\` is ideal when the number of iterations is unknown.

The condition \`d * d <= n\` is an optimization - if no factor is found up to √n, then n itself must be prime.

\`Vec::new()\` creates an empty vector, and \`push()\` adds elements to it.`,
    code: `fn prime_factors(mut n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    let mut d = 2;
    
    while d * d <= n {
        while n % d == 0 {
            factors.push(d);
            n /= d;
        }
        d += 1;
    }
    
    if n > 1 { 
        factors.push(n); 
    }
    
    factors
}`,
    steps: [
      {
        id: 's0',
        description: 'Find prime factors of 84. Start with d = 2.',
        codeLineHighlight: [1, 2, 3],
        visualState: { type: 'number', data: { n: 84, d: 2, factors: [] } },
        variables: { n: 84, d: 2 },
      },
      {
        id: 's1',
        description: '84 % 2 = 0. Add 2 to factors. n = 84 / 2 = 42.',
        codeLineHighlight: [6, 7, 8],
        visualState: { type: 'number', data: { n: 42, d: 2, factors: [2] } },
        variables: { n: 42, d: 2, factors: [2] },
      },
      {
        id: 's2',
        description: '42 % 2 = 0. Add 2 to factors. n = 42 / 2 = 21.',
        codeLineHighlight: [6, 7, 8],
        visualState: { type: 'number', data: { n: 21, d: 2, factors: [2, 2] } },
        variables: { n: 21, d: 2, factors: [2, 2] },
      },
      {
        id: 's3',
        description: '21 % 2 ≠ 0. Increment d to 3.',
        codeLineHighlight: [10],
        visualState: { type: 'number', data: { n: 21, d: 3, factors: [2, 2] } },
        variables: { n: 21, d: 3, factors: [2, 2] },
      },
      {
        id: 's4',
        description: '21 % 3 = 0. Add 3 to factors. n = 21 / 3 = 7.',
        codeLineHighlight: [6, 7, 8],
        visualState: { type: 'number', data: { n: 7, d: 3, factors: [2, 2, 3] } },
        variables: { n: 7, d: 3, factors: [2, 2, 3] },
      },
      {
        id: 's5',
        description: 'd² = 9 > 7. Exit loop. n = 7 > 1, so add 7 to factors.',
        codeLineHighlight: [13, 14, 15],
        visualState: { type: 'number', data: { result: [2, 2, 3, 7], check: '84 = 2×2×3×7' } },
        variables: { result: [2, 2, 3, 7] },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(√n)', space: 'O(log n)' },
    playground: {
      task: 'Implement `prime_factors(mut n: u64) -> Vec<u64>` that returns all prime factors of 84 in ascending order. Print them space-separated.',
      template: `fn prime_factors(mut n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    let mut d = 2;
    // TODO: while d * d <= n, divide out d, then handle remainder
    factors
}

fn main() {
    let factors = prime_factors(84);
    let s: Vec<String> = factors.iter().map(|x| x.to_string()).collect();
    println!("{}", s.join(" "));
}`,
      expectedOutput: '2 2 3 7',
      hints: [
        'Inner `while n % d == 0`: push `d` to factors and set `n /= d`.',
        'After the inner while, increment `d += 1`.',
        'After the outer loop, if `n > 1`, push `n` — it is a remaining prime factor.',
      ],
    },
  },
  {
    id: 'palindrome',
    number: 7,
    title: 'Palindrome Check',
    phase: 1,
    phaseName: 'Foundations',
    definition: `A palindrome is a sequence that reads the same forward and backward. The word comes from the Greek "palin" (again) and "dromos" (way/direction). Examples include numbers like 121, 12321, and words like "radar" and "level". Checking for palindromes is a fundamental string/number manipulation problem in computer science.`,
    realWorldApplications: [
      'Data validation and input verification',
      'DNA sequence analysis (palindromic sequences)',
      'Natural language processing',
      'Puzzle and game development',
      'Pattern recognition in bioinformatics',
    ],
    problemStatement: 'Given an integer, determine whether it reads the same forwards and backwards (i.e., is a palindrome).',
    logic: 'Reverse the integer mathematically (digit by digit) and compare it to the original value.',
    rustFocus: 'Copy Semantics',
    rustFeatureDetails: `Primitive types like \`i32\`, \`u64\`, \`f64\`, and \`bool\` implement the \`Copy\` trait.

When you assign a Copy type to a new variable (\`let original = x\`), Rust creates a full bit-for-bit copy, not a reference.

This is different from non-Copy types like \`String\` or \`Vec\`, which move ownership on assignment.`,
    code: `fn is_palindrome(x: i32) -> bool {
    if x < 0 { return false; }
    
    let (mut reversed, mut original) = (0, x);
    
    while original > 0 {
        reversed = reversed * 10 + original % 10;
        original /= 10;
    }
    
    x == reversed
}`,
    steps: [
      {
        id: 's0',
        description: 'Check if 12321 is a palindrome. It\'s positive, so continue.',
        codeLineHighlight: [1, 2],
        visualState: { type: 'number', data: { x: 12321 } },
        variables: { x: 12321 },
      },
      {
        id: 's1',
        description: 'Initialize reversed = 0, original = 12321.',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { reversed: 0, original: 12321 } },
        variables: { reversed: 0, original: 12321 },
      },
      {
        id: 's2',
        description: 'Extract last digit: 12321 % 10 = 1. reversed = 0*10 + 1 = 1.',
        codeLineHighlight: [7],
        visualState: { type: 'number', data: { reversed: 1, original: 1232, formula: '0*10 + 1 = 1' } },
        variables: { reversed: 1, original: 1232 },
      },
      {
        id: 's3',
        description: 'Extract digit: 1232 % 10 = 2. reversed = 1*10 + 2 = 12.',
        codeLineHighlight: [7],
        visualState: { type: 'number', data: { reversed: 12, original: 123, formula: '1*10 + 2 = 12' } },
        variables: { reversed: 12, original: 123 },
      },
      {
        id: 's4',
        description: 'Extract digit: 123 % 10 = 3. reversed = 12*10 + 3 = 123.',
        codeLineHighlight: [7],
        visualState: { type: 'number', data: { reversed: 123, original: 12, formula: '12*10 + 3 = 123' } },
        variables: { reversed: 123, original: 12 },
      },
      {
        id: 's5',
        description: 'Continue until original = 0. reversed = 12321.',
        codeLineHighlight: [7, 8],
        visualState: { type: 'number', data: { reversed: 12321, original: 0 } },
        variables: { reversed: 12321, original: 0 },
      },
      {
        id: 's6',
        description: 'Compare: x (12321) == reversed (12321). Return true!',
        codeLineHighlight: [11],
        visualState: { type: 'number', data: { x: 12321, reversed: 12321, result: 'true' } },
        variables: { result: true },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(log n)', space: 'O(1)' },
    playground: {
      task: 'Implement `is_palindrome(x: i32) -> bool`. Print whether 12321 is a palindrome and whether 12345 is a palindrome.',
      template: `fn is_palindrome(x: i32) -> bool {
    if x < 0 { return false; }
    // TODO: reverse the integer digit by digit and compare
    false
}

fn main() {
    println!("12321: {}", is_palindrome(12321));
    println!("12345: {}", is_palindrome(12345));
}`,
      expectedOutput: `12321: true
12345: false`,
      hints: [
        'Use `let (mut reversed, mut original) = (0i32, x);` then loop while `original > 0`.',
        'Inside the loop: `reversed = reversed * 10 + original % 10; original /= 10;`',
        'At the end compare `x == reversed`.',
      ],
    },
  },
  {
    id: 'armstrong',
    number: 8,
    title: 'Armstrong Number',
    phase: 1,
    phaseName: 'Foundations',
    definition: `An Armstrong number (also known as a narcissistic number, pluperfect digital invariant, or plus perfect number) is a number that equals the sum of its own digits, each raised to the power of the number of digits. For example, 153 is an Armstrong number because 1³ + 5³ + 3³ = 1 + 125 + 27 = 153. The concept was named after Michael F. Armstrong.`,
    realWorldApplications: [
      'Number theory education and mathematical puzzles',
      'Programming exercise for digit manipulation',
      'Recreational mathematics',
      'Testing loop and arithmetic logic in code',
    ],
    problemStatement: 'Given a positive integer n, determine if it is an Armstrong number (equals the sum of its digits each raised to the power of the digit count).',
    logic: 'Check if the sum of digits raised to the power of the digit count equals the original number. 153 = 1³ + 5³ + 3³.',
    rustFocus: 'Iterator Mapping',
    rustFeatureDetails: `\`to_string().chars()\` converts a number to a string and creates a character iterator.

\`map()\` transforms each element, and \`sum()\` collects them into a total.

\`c.to_digit(10).unwrap()\` converts a char '5' to the integer 5. The \`unwrap()\` panics if conversion fails (safe here since we know they're digits).`,
    code: `fn is_armstrong(n: u32) -> bool {
    let s = n.to_string();
    let len = s.len() as u32;
    
    let sum: u32 = s.chars()
        .map(|c| c.to_digit(10).unwrap().pow(len))
        .sum();
    
    n == sum
}`,
    steps: [
      {
        id: 's0',
        description: 'Check if 153 is an Armstrong number. Convert to string "153".',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { n: 153, s: '"153"' } },
        variables: { n: 153, s: '"153"' },
      },
      {
        id: 's1',
        description: 'Get length = 3 digits. Each digit will be raised to power 3.',
        codeLineHighlight: [3],
        visualState: { type: 'number', data: { n: 153, len: 3 } },
        variables: { n: 153, len: 3 },
      },
      {
        id: 's2',
        description: 'Calculate: 1³ = 1',
        codeLineHighlight: [6],
        visualState: { type: 'number', data: { digit: 1, power: 3, result: 1 } },
        variables: { digit: 1, 'digit^3': 1 },
      },
      {
        id: 's3',
        description: 'Calculate: 5³ = 125',
        codeLineHighlight: [6],
        visualState: { type: 'number', data: { digit: 5, power: 3, result: 125 } },
        variables: { digit: 5, 'digit^3': 125 },
      },
      {
        id: 's4',
        description: 'Calculate: 3³ = 27',
        codeLineHighlight: [6],
        visualState: { type: 'number', data: { digit: 3, power: 3, result: 27 } },
        variables: { digit: 3, 'digit^3': 27 },
      },
      {
        id: 's5',
        description: 'Sum: 1 + 125 + 27 = 153. Compare with n = 153. Equal! ✓',
        codeLineHighlight: [7, 9],
        visualState: { type: 'number', data: { sum: 153, n: 153, result: 'true' } },
        variables: { sum: 153, result: true },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(d) where d = number of digits', space: 'O(d)' },
    playground: {
      task: 'Implement `is_armstrong(n: u32) -> bool`. Test with 153 (Armstrong) and 100 (not Armstrong).',
      template: `fn is_armstrong(n: u32) -> bool {
    let s = n.to_string();
    let len = s.len() as u32;
    // TODO: sum each digit raised to the power (len), compare to n
    false
}

fn main() {
    println!("153: {}", is_armstrong(153));
    println!("100: {}", is_armstrong(100));
}`,
      expectedOutput: `153: true
100: false`,
      hints: [
        'Iterate `s.chars()`, convert each char to digit with `.to_digit(10).unwrap()`, raise to `pow(len)`.',
        'Use `.map(|c| c.to_digit(10).unwrap().pow(len)).sum::<u32>()` to get the sum.',
        'Compare the sum to the original `n`.',
      ],
    },
  },
  {
    id: 'sum-digits',
    number: 9,
    title: 'Sum of Digits',
    phase: 1,
    phaseName: 'Foundations',
    definition: `The sum of digits operation extracts each individual digit from a number and adds them together. This simple but fundamental operation appears throughout mathematics, from divisibility rules (a number is divisible by 3 if its digit sum is divisible by 3) to digital roots (repeatedly summing until a single digit remains).`,
    realWorldApplications: [
      'Check digit validation (ISBN, credit cards, UPC)',
      'Divisibility testing (rules for 3 and 9)',
      'Numerology and digital roots',
      'Checksum algorithms',
      'Data validation in financial systems',
    ],
    problemStatement: 'Given a non-negative integer, calculate the sum of all its individual digits.',
    logic: 'Convert number to string, iterate over characters, convert each to digit, and sum.',
    rustFocus: 'Fold',
    rustFeatureDetails: `\`fold\` is the functional equivalent of a loop with an accumulator. It takes an initial value and a closure that combines the accumulator with each element.

\`fold(0, |acc, c| acc + ...)\` starts with 0 and adds each digit.

\`unwrap_or(0)\` provides a default value (0) if the conversion fails, which is safer than \`unwrap()\`.`,
    code: `fn sum_digits(n: u32) -> u32 {
    n.to_string()
        .chars()
        .fold(0, |acc, c| acc + c.to_digit(10).unwrap_or(0))
}

fn main() {
    println!("Sum of digits in 12345: {}", sum_digits(12345));
}`,
    steps: [
      {
        id: 's0',
        description: 'Find sum of digits in 12345. Convert to string "12345".',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { n: 12345, chars: ['1', '2', '3', '4', '5'] } },
        variables: { n: 12345 },
      },
      {
        id: 's1',
        description: 'Start fold with accumulator = 0. Process \'1\': acc = 0 + 1 = 1',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { char: '1', acc: 1 } },
        variables: { acc: 1, char: '1' },
      },
      {
        id: 's2',
        description: 'Process \'2\': acc = 1 + 2 = 3',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { char: '2', acc: 3 } },
        variables: { acc: 3, char: '2' },
      },
      {
        id: 's3',
        description: 'Process \'3\': acc = 3 + 3 = 6',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { char: '3', acc: 6 } },
        variables: { acc: 6, char: '3' },
      },
      {
        id: 's4',
        description: 'Process \'4\': acc = 6 + 4 = 10',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { char: '4', acc: 10 } },
        variables: { acc: 10, char: '4' },
      },
      {
        id: 's5',
        description: 'Process \'5\': acc = 10 + 5 = 15. Return 15!',
        codeLineHighlight: [4],
        visualState: { type: 'number', data: { result: 15, formula: '1+2+3+4+5 = 15' } },
        variables: { result: 15 },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(d) where d = number of digits', space: 'O(d)' },
    playground: {
      task: 'Implement `sum_digits(n: u32) -> u32` using `fold`. Print the digit sum of 12345.',
      template: `fn sum_digits(n: u32) -> u32 {
    // TODO: convert to string, iterate chars, fold into sum
    0
}

fn main() {
    println!("Sum of digits in 12345: {}", sum_digits(12345));
}`,
      expectedOutput: 'Sum of digits in 12345: 15',
      hints: [
        'Call `n.to_string().chars()` to get an iterator over digit characters.',
        'Use `.fold(0, |acc, c| acc + c.to_digit(10).unwrap_or(0))`.',
        '`fold` takes an initial value and a closure `|accumulator, element|` — it accumulates the sum.',
      ],
    },
  },
  {
    id: 'binary-to-decimal',
    number: 10,
    title: 'Binary to Decimal',
    phase: 1,
    phaseName: 'Foundations',
    definition: `Binary to decimal conversion transforms a number from base-2 (binary, using only 0 and 1) to base-10 (decimal, using 0-9). Binary is the fundamental language of computers since digital circuits operate on two states (on/off). Understanding this conversion is essential for low-level programming and computer architecture.`,
    realWorldApplications: [
      'Network address calculations (IP addresses)',
      'Bitwise operations in programming',
      'Computer memory addressing',
      'Digital electronics and circuit design',
      'Data encoding and transmission',
    ],
    problemStatement: 'Given a string representing a binary number, convert it to its decimal (base-10) equivalent.',
    logic: 'Parse a binary string into an integer by interpreting it as base-2.',
    rustFocus: 'Result Handling',
    rustFeatureDetails: `\`from_str_radix\` returns \`Result<T, E>\`, Rust's way of handling operations that might fail.

\`Result\` forces you to explicitly handle the success (\`Ok\`) or error (\`Err\`) case. \`unwrap()\` extracts the value but panics on error.

In production code, prefer \`?\` operator or \`expect("message")\` for better error handling.`,
    code: `fn bin_to_dec(s: &str) -> u32 {
    u32::from_str_radix(s, 2).unwrap()
}

fn bin_to_dec_safe(s: &str) -> Result<u32, std::num::ParseIntError> {
    u32::from_str_radix(s, 2)
}

fn main() {
    println!("Binary 1010 = {}", bin_to_dec("1010"));
    println!("Binary 11111111 = {}", bin_to_dec("11111111"));
}`,
    steps: [
      {
        id: 's0',
        description: 'Convert binary "1010" to decimal. Parse with radix 2.',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { binary: '1010', radix: 2 } },
        variables: { input: '1010', radix: 2 },
      },
      {
        id: 's1',
        description: 'Evaluate: 1×2³ + 0×2² + 1×2¹ + 0×2⁰',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { formula: '1×8 + 0×4 + 1×2 + 0×1' } },
        variables: { '1×2³': 8, '0×2²': 0, '1×2¹': 2, '0×2⁰': 0 },
      },
      {
        id: 's2',
        description: 'Calculate: 8 + 0 + 2 + 0 = 10. Return 10!',
        codeLineHighlight: [2],
        visualState: { type: 'number', data: { result: 10, binary: '1010', decimal: 10 } },
        variables: { result: 10 },
      },
    ],
    visualizationType: 'number',
    complexity: { time: 'O(n) where n = string length', space: 'O(1)' },
    playground: {
      task: 'Implement `bin_to_dec(s: &str) -> u32` that converts a binary string to decimal. Print the decimal value of binary "1010" and "11111111".',
      template: `fn bin_to_dec(s: &str) -> u32 {
    // TODO: use u32::from_str_radix with radix 2
    0
}

fn main() {
    println!("Binary 1010 = {}", bin_to_dec("1010"));
    println!("Binary 11111111 = {}", bin_to_dec("11111111"));
}`,
      expectedOutput: `Binary 1010 = 10
Binary 11111111 = 255`,
      hints: [
        '`u32::from_str_radix(s, 2)` parses a string in base 2.',
        'It returns a `Result<u32, _>` — call `.unwrap()` to get the value (safe here since input is valid binary).',
        'Radix 2 means binary (base 2), just like radix 16 means hexadecimal.',
      ],
    },
  },
];

export const phases = [
  {
    id: 's1',
    name: 'Foundations',
    slug: 'foundations',
    description: 'The Stack & Control Flow',
    focus: 'Variables, Mutability, Primitive Types, Control Flow, and Pattern Matching',
    algorithms: phase1Algorithms,
  },
];
