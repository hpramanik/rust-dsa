export interface Algorithm {
  id: string;
  number: number;
  title: string;
  phase?: number;
  phaseName?: string;
  
  // Enhanced documentation fields
  definition?: string;              // What the algorithm/concept IS
  realWorldApplications?: string[]; // List of practical use cases
  problemStatement?: string;        // What problem this algorithm solves
  
  logic: string;
  rustFocus: string;
  rustFeatureDetails: string;
  code: string;
  steps: Step[];
  visualizationType: VisualizationType;
  complexity: {
    time: string;
    space: string;
  };

  // Self-evaluation playground
  playground?: {
    task: string;            // What the user needs to implement
    template: string;        // Starter code shown in the editor
    expectedOutput: string;  // Exact stdout to match for "Correct" verdict
    hints?: string[];        // Progressive hints revealed after failures
  };
}


export interface Step {
  id: string;
  description: string;
  codeLineHighlight: number[];
  visualState: VisualState;
  variables?: Record<string, string | number | boolean | number[]>;
  explanation?: string;
}

export type VisualizationType = 
  | 'array' 
  | 'tree' 
  | 'graph' 
  | 'matrix' 
  | 'stack' 
  | 'queue'
  | 'linked-list'
  | 'heap'
  | 'number'
  | 'custom';

export interface VisualState {
  type?: VisualizationType;
  data: unknown;
  highlights?: number[];
  comparisons?: [number, number][];
  pointers?: Record<string, number>;
  message?: string;
}

export interface Phase {
  id: number;
  name: string;
  slug: string;
  description: string;
  focus: string;
  algorithms: Algorithm[];
}

export interface ArrayVisualizationState {
  array: number[];
  highlights?: number[];
  comparing?: [number, number];
  swapping?: [number, number];
  sorted?: number[];
  pointers?: Record<string, number>;
}

export interface TreeNode {
  value: number | string;
  left?: TreeNode;
  right?: TreeNode;
  highlighted?: boolean;
}

export interface GraphNode {
  id: string;
  label: string;
  x?: number;
  y?: number;
  highlighted?: boolean;
}

export interface GraphEdge {
  source: string;
  target: string;
  weight?: number;
  highlighted?: boolean;
}

export interface GraphVisualizationState {
  nodes: GraphNode[];
  edges: GraphEdge[];
  visited?: string[];
  current?: string;
}

export interface MatrixCell {
  value: number | string;
  highlighted?: boolean;
  path?: boolean;
}

export interface MatrixVisualizationState {
  matrix: MatrixCell[][];
  currentCell?: [number, number];
}
