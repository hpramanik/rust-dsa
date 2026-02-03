import { Algorithm } from '@/lib/types';

export const phase7Algorithms: Algorithm[] = [
  { id: 'kmp', number: 61, title: 'KMP Algorithm',
    definition: `KMP (Knuth-Morris-Pratt) is a pattern matching algorithm that uses a failure function to avoid re-checking matched characters, achieving O(n+m) time.`,
    realWorldApplications: ['Text editors (find/replace)', 'Plagiarism detection', 'DNA sequence matching'],
    problemStatement: 'Find all occurrences of a pattern in a text efficiently.',
    logic: 'Pattern matching with failure function to avoid re-checking matched characters.', rustFocus: 'Byte Slices (&[u8])', rustFeatureDetails: 'Work with bytes for ASCII patterns. &[u8] is more efficient than chars for byte-level matching.', visualizationType: 'array', complexity: { time: 'O(n + m)', space: 'O(m)' },
    code: `fn kmp(s: &[u8], pattern: &[u8]) -> Option<usize> {
    let lps = compute_lps(pattern);
    // Match with lps table for O(n) scanning
}`,
    steps: [{ id: 's1', description: 'Build LPS (failure) table', codeLineHighlight: [2], visualState: { data: { pattern: 'ABABC', lps: [0, 0, 1, 2, 0] } } }],
  },
  { id: 'rabin-karp', number: 62, title: 'Rabin-Karp',
    definition: `Rabin-Karp uses a rolling hash to find pattern matches. The hash of each window is computed incrementally, allowing O(1) updates.`,
    realWorldApplications: ['Multiple pattern search', 'Plagiarism detection', 'File deduplication'],
    problemStatement: 'Find pattern matches using hashing for average O(n+m) time complexity.',
    logic: 'Rolling hash for pattern matching. Hash window slides across text.', rustFocus: 'Rolling Hash Math', rustFeatureDetails: 'Use modular arithmetic with wrapping operations for hash computation.', visualizationType: 'array', complexity: { time: 'O(n + m) avg', space: 'O(1)' },
    code: `// hash = (hash - old * base^(m-1)) * base + new`,
    steps: [{ id: 's1', description: 'Compute rolling hash as window slides', codeLineHighlight: [1], visualState: { data: { hash: 12345 } } }],
  },
  { id: 'boyer-moore', number: 63, title: 'Boyer-Moore',
    definition: `Boyer-Moore starts matching from the end of the pattern and uses heuristics to skip characters, achieving sublinear best-case performance.`,
    realWorldApplications: ['GNU grep implementation', 'Text search utilities', 'Intrusion detection'],
    problemStatement: 'Find pattern matches by scanning from right to left with character skip heuristics.',
    logic: 'Skip characters using bad character heuristic.', rustFocus: 'Lookup Table [usize; 256]', rustFeatureDetails: 'Fixed-size array for ASCII lookup. O(1) access for skip distances.', visualizationType: 'array', complexity: { time: 'O(n/m) best', space: 'O(σ)' },
    code: `let mut bad_char = [m; 256];
for (i, &c) in pattern.iter().enumerate() { bad_char[c as usize] = m - 1 - i; }`,
    steps: [{ id: 's1', description: 'Build bad character table', codeLineHighlight: [1, 2], visualState: { data: { skip: 3 } } }],
  },
  { id: 'levenshtein', number: 64, title: 'Levenshtein Distance',
    definition: `Levenshtein distance measures the minimum number of single-character edits (insertions, deletions, substitutions) to transform one string into another.`,
    realWorldApplications: ['Spell checking', 'DNA sequence alignment', 'Fuzzy search'],
    problemStatement: 'Compute the minimum edit distance between two strings.',
    logic: 'Edit distance using 2D dynamic programming.', rustFocus: '2D DP Table', rustFeatureDetails: 'vec![vec![0; n+1]; m+1] creates 2D table. Fill based on recurrence relation.', visualizationType: 'matrix', complexity: { time: 'O(mn)', space: 'O(mn)' },
    code: `let mut dp = vec![vec![0; n + 1]; m + 1];
// dp[i][j] = min(delete, insert, replace)`,
    steps: [{ id: 's1', description: 'Fill DP table for edit operations', codeLineHighlight: [1, 2], visualState: { data: { s1: 'kitten', s2: 'sitting', dist: 3 } } }],
  },
  { id: 'lcs', number: 65, title: 'Longest Common Subsequence',
    definition: `LCS finds the longest sequence that appears in the same relative order in both strings but not necessarily contiguously.`,
    realWorldApplications: ['Diff tools (file comparison)', 'Version control systems', 'Bioinformatics'],
    problemStatement: 'Find the longest subsequence common to two strings.',
    logic: 'Find longest subsequence common to two strings.', rustFocus: '2D DP with Match', rustFeatureDetails: 'If chars match, dp[i][j] = dp[i-1][j-1] + 1. Else max of excluding either.', visualizationType: 'matrix', complexity: { time: 'O(mn)', space: 'O(mn)' },
    code: `if chars1[i-1] == chars2[j-1] { dp[i][j] = dp[i-1][j-1] + 1; }
else { dp[i][j] = dp[i-1][j].max(dp[i][j-1]); }`,
    steps: [{ id: 's1', description: 'Match characters diagonally', codeLineHighlight: [1, 2], visualState: { data: { lcs: 4 } } }],
  },
  { id: 'z-algorithm', number: 66, title: 'Z-Algorithm',
    definition: `Z-Algorithm computes a Z-array where z[i] is the length of the longest substring starting at i that is also a prefix of the string.`,
    realWorldApplications: ['Pattern matching', 'Period detection in strings', 'Compression'],
    problemStatement: 'Compute z-values for efficient prefix matching.',
    logic: 'Z-array: z[i] = length of longest substring starting at i matching prefix.', rustFocus: 'Z-Box Optimization', rustFeatureDetails: 'Track Z-box [l, r] to skip known matches and achieve O(n) time.', visualizationType: 'array', complexity: { time: 'O(n)', space: 'O(n)' },
    code: `fn z_algorithm(s: &[u8]) -> Vec<usize> {
    let mut z = vec![0; n];
    let (mut l, mut r) = (0, 0);
    // Fill z using Z-box optimization
}`,
    steps: [{ id: 's1', description: 'Build Z-array with l,r bounds', codeLineHighlight: [3], visualState: { data: { z: [0, 2, 0, 3, 0, 2, 0] } } }],
  },
  { id: 'matrix-mult', number: 67, title: 'Matrix Multiplication',
    definition: `Matrix multiplication with cache-friendly iteration order (i-k-j) significantly improves performance by better utilizing CPU cache.`,
    realWorldApplications: ['Machine learning operations', 'Computer graphics', 'Scientific computing'],
    problemStatement: 'Multiply matrices efficiently using cache-optimal iteration order.',
    logic: 'Multiply matrices with cache-friendly iteration order.', rustFocus: 'Cache-Friendly Access', rustFeatureDetails: 'Iterate i, k, j instead of i, j, k for better cache locality on row-major arrays.', visualizationType: 'matrix', complexity: { time: 'O(n³)', space: 'O(n²)' },
    code: `for i in 0..m { for k in 0..n { for j in 0..p { c[i][j] += a[i][k] * b[k][j]; } } }`,
    steps: [{ id: 's1', description: 'Use i-k-j order for cache efficiency', codeLineHighlight: [1], visualState: { data: { result: [[19, 22], [43, 50]] } } }],
  },
  { id: 'fft', number: 68, title: 'FFT',
    definition: `Fast Fourier Transform converts signals between time and frequency domains in O(n log n), enabling efficient polynomial multiplication and signal analysis.`,
    realWorldApplications: ['Audio/image compression', 'Signal processing', 'Polynomial multiplication'],
    problemStatement: 'Transform a signal from time domain to frequency domain efficiently.',
    logic: 'Transform signal from time domain to frequency domain.', rustFocus: 'Complex Numbers', rustFeatureDetails: 'Represent complex as (f64, f64) tuple. Use std::f64::consts::PI for angles.', visualizationType: 'array', complexity: { time: 'O(n log n)', space: 'O(n)' },
    code: `let angle = -2.0 * PI * (k * t) as f64 / n as f64;
re += x * angle.cos(); im += x * angle.sin();`,
    steps: [{ id: 's1', description: 'Compute frequency components', codeLineHighlight: [1, 2], visualState: { data: { freq: [] } } }],
  },
  { id: 'rsa', number: 69, title: 'RSA Concepts',
    definition: `RSA is a public-key cryptosystem where the security relies on the difficulty of factoring large numbers. Uses modular exponentiation for encryption/decryption.`,
    realWorldApplications: ['HTTPS/TLS encryption', 'Digital signatures', 'Secure messaging'],
    problemStatement: 'Implement modular exponentiation for cryptographic operations.',
    logic: 'Public-key cryptography using modular exponentiation.', rustFocus: 'Modular Exponentiation', rustFeatureDetails: 'Compute base^exp % mod efficiently with binary exponentiation.', visualizationType: 'number', complexity: { time: 'O(log exp)', space: 'O(1)' },
    code: `fn mod_pow(mut base: u64, mut exp: u64, modulo: u64) -> u64 {
    let mut result = 1;
    while exp > 0 {
        if exp % 2 == 1 { result = (result * base) % modulo; }
        exp /= 2; base = (base * base) % modulo;
    }
    result
}`,
    steps: [{ id: 's1', description: 'Square and multiply for fast exponentiation', codeLineHighlight: [3, 4, 5], visualState: { data: { result: 65 } } }],
  },
  { id: 'miller-rabin', number: 70, title: 'Miller-Rabin',
    definition: `Miller-Rabin is a probabilistic primality test that uses witnesses to determine if a number is composite or probably prime.`,
    realWorldApplications: ['Cryptographic key generation', 'Large prime detection', 'Random prime generation'],
    problemStatement: 'Determine if a number is probably prime using probabilistic testing.',
    logic: 'Probabilistic primality test using witnesses.', rustFocus: 'Wrapping Arithmetic', rustFeatureDetails: 'Use wrapping_mul() to handle overflow in modular arithmetic.', visualizationType: 'number', complexity: { time: 'O(k log³ n)', space: 'O(1)' },
    code: `base = base.wrapping_mul(base) % modulo;`,
    steps: [{ id: 's1', description: 'Test with multiple witnesses', codeLineHighlight: [1], visualState: { data: { witnesses: [2, 3, 5, 7] } } }],
  },
];
