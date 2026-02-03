import { phase1Algorithms } from '@/data/algorithms/phase-1-foundations';
import { phase2Algorithms } from '@/data/algorithms/phase-2-memory';
import { phase3Algorithms } from '@/data/algorithms/phase-3-data-modeling';
import { phase4Algorithms } from '@/data/algorithms/phase-4-abstraction';
import { phase5Algorithms } from '@/data/algorithms/phase-5-smart-pointers';
import { phase6Algorithms } from '@/data/algorithms/phase-6-advanced-graphs';
import { phase7Algorithms } from '@/data/algorithms/phase-7-strings-math';
import { phase8Algorithms } from '@/data/algorithms/phase-8-dynamic-programming';
import { phase9Algorithms } from '@/data/algorithms/phase-9-parallelism';
import { phase10Algorithms } from '@/data/algorithms/phase-10-systems';
import { phase11Algorithms } from '@/data/algorithms/phase-11-machine-learning';
import { phase12Algorithms } from '@/data/algorithms/phase-12-ai';
import type { Algorithm, Phase } from '@/lib/types';

export const allPhases: Phase[] = [
  {
    id: 1,
    name: 'Foundations',
    slug: 'foundations',
    description: 'The Stack & Control Flow',
    focus: 'Mutability, Loops, Match, Ranges, Iterators',
    algorithms: phase1Algorithms,
  },
  {
    id: 2,
    name: 'Memory & Slices',
    slug: 'memory-slices',
    description: 'Ownership, Borrowing & Searching',
    focus: 'Ownership, Borrowing, Slices (&), and Indexing',
    algorithms: phase2Algorithms,
  },
  {
    id: 3,
    name: 'Data Modeling',
    slug: 'data-modeling',
    description: 'Structs, Enums & Recursion',
    focus: 'Structs, Enums, Option, Box, and Result',
    algorithms: phase3Algorithms,
  },
  {
    id: 4,
    name: 'Abstraction',
    slug: 'abstraction',
    description: 'Generics & Traits',
    focus: 'Generics <T>, Traits (Ord, Copy), and Closures',
    algorithms: phase4Algorithms,
  },
  {
    id: 5,
    name: 'Smart Pointers',
    slug: 'smart-pointers',
    description: 'The Pointer Maze',
    focus: 'Rc, RefCell, Weak',
    algorithms: phase5Algorithms,
  },
  {
    id: 6,
    name: 'Advanced Graphs',
    slug: 'advanced-graphs',
    description: 'Lifetimes & Edge Lists',
    focus: 'Lifetimes, Edge Lists',
    algorithms: phase6Algorithms,
  },
  {
    id: 7,
    name: 'Strings & Math',
    slug: 'strings-math',
    description: 'UTF-8, Bytes & Math',
    focus: 'UTF-8, Bytes, Math Crates',
    algorithms: phase7Algorithms,
  },
  {
    id: 8,
    name: 'Dynamic Programming',
    slug: 'dynamic-programming',
    description: 'Memoization & Tables',
    focus: 'Memoization, Tables, Optimization',
    algorithms: phase8Algorithms,
  },
  {
    id: 9,
    name: 'Parallelism',
    slug: 'parallelism',
    description: 'Threads & Concurrency',
    focus: 'Threads, Arc, Mutex, Rayon',
    algorithms: phase9Algorithms,
  },
  {
    id: 10,
    name: 'Systems & Mastery',
    slug: 'systems-mastery',
    description: 'Unsafe & Advanced',
    focus: 'unsafe, FFI, Macros',
    algorithms: phase10Algorithms,
  },
  {
    id: 11,
    name: 'Machine Learning',
    slug: 'machine-learning',
    description: 'ML Algorithms in Rust',
    focus: 'ndarray, nalgebra, Optimizers',
    algorithms: phase11Algorithms,
  },
  {
    id: 12,
    name: 'Artificial Intelligence',
    slug: 'artificial-intelligence',
    description: 'Neural Networks & Game AI',
    focus: 'Tensors, Backprop, Game Trees',
    algorithms: phase12Algorithms,
  },
];

export function getPhaseBySlug(slug: string): Phase | undefined {
  return allPhases.find(p => p.slug === slug);
}

export function getAlgorithmById(phaseSlug: string, algorithmId: string): Algorithm | undefined {
  const phase = getPhaseBySlug(phaseSlug);
  return phase?.algorithms.find(a => a.id === algorithmId);
}

export function getAllAlgorithms(): Algorithm[] {
  return allPhases.flatMap(p => p.algorithms);
}

export function getAlgorithmByNumber(num: number): Algorithm | undefined {
  return getAllAlgorithms().find(a => a.number === num);
}

export function getNextAlgorithm(current: Algorithm): Algorithm | undefined {
  return getAlgorithmByNumber(current.number + 1);
}

export function getPreviousAlgorithm(current: Algorithm): Algorithm | undefined {
  if (current.number <= 1) return undefined;
  return getAlgorithmByNumber(current.number - 1);
}

export function getPhaseForAlgorithm(algorithmNumber: number): Phase | undefined {
  return allPhases.find(p => 
    p.algorithms.some(a => a.number === algorithmNumber)
  );
}
