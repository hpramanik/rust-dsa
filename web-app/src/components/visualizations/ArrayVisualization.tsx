'use client';

import { motion } from 'framer-motion';

interface ArrayVisualizationProps {
  data: {
    array?: number[];
    highlights?: number[];
    comparing?: number[];
    swapping?: number[];
    swapped?: number[];
    sorted?: number[];
    pointers?: Record<string, number>;
    target?: number;
    current?: number;
    result?: number[];
    min?: number;
    write?: number;
  };
}

export function ArrayVisualization({ data }: ArrayVisualizationProps) {
  const array = data.array || [];
  const highlights = data.highlights || [];
  const comparing = data.comparing || [];
  const swapping = data.swapping || data.swapped || [];
  const sorted = data.sorted || [];
  const pointers = data.pointers || {};

  const getElementClass = (index: number) => {
    if (swapping.includes(index)) return 'swapping';
    if (comparing.includes(index)) return 'comparing';
    if (highlights.includes(index)) return 'highlighted';
    if (sorted.includes(index)) return 'sorted';
    if (data.min === index) return 'highlighted';
    if (data.write === index) return 'comparing';
    if (data.current === index) return 'highlighted';
    return '';
  };

  const getPointerLabel = (index: number) => {
    const labels: string[] = [];
    for (const [label, idx] of Object.entries(pointers)) {
      if (idx === index) labels.push(label);
    }
    return labels;
  };

  if (array.length === 0) {
    return (
      <div className="text-center text-zinc-500 py-8">
        <p>No array data to visualize</p>
      </div>
    );
  }

  return (
    <div className="w-full">
      {/* Target indicator */}
      {data.target !== undefined && (
        <div className="text-center mb-6">
          <span className="text-sm text-zinc-400 mr-2">Target:</span>
          <span className="px-3 py-1 rounded-lg bg-indigo-500/20 border border-indigo-500/40 text-indigo-400 font-mono font-bold">
            {data.target}
          </span>
        </div>
      )}

      {/* Array Elements */}
      <div className="array-container">
        {array.map((value, index) => {
          const labels = getPointerLabel(index);
          const elementClass = getElementClass(index);

          return (
            <motion.div
              key={`${index}-${value}`}
              className="relative"
              initial={{ opacity: 0, scale: 0.8 }}
              animate={{ opacity: 1, scale: 1 }}
              transition={{ delay: index * 0.05 }}
            >
              {/* Pointer Labels */}
              {labels.length > 0 && (
                <div className="absolute -top-6 left-1/2 -translate-x-1/2 flex gap-1">
                  {labels.map(label => (
                    <span
                      key={label}
                      className="px-1.5 py-0.5 text-[10px] font-bold bg-purple-500/30 text-purple-300 rounded"
                    >
                      {label}
                    </span>
                  ))}
                </div>
              )}

              {/* Element */}
              <motion.div
                className={`array-element ${elementClass}`}
                layout
                transition={{ type: 'spring', stiffness: 300, damping: 25 }}
              >
                {value}
              </motion.div>

              {/* Index */}
              <div className="text-center mt-1 text-xs text-zinc-600 font-mono">
                {index}
              </div>
            </motion.div>
          );
        })}
      </div>

      {/* Result indicator */}
      {data.result && data.result.length > 0 && (
        <div className="text-center mt-6 pt-4 border-t border-zinc-800/50">
          <span className="text-sm text-zinc-400 mr-2">Result:</span>
          <span className="text-green-400 font-mono font-bold">
            [{data.result.join(', ')}]
          </span>
        </div>
      )}
    </div>
  );
}
