'use client';

import { motion } from 'framer-motion';

interface NumberVisualizationProps {
  data: Record<string, unknown>;
  step: number;
}

export function NumberVisualization({ data, step }: NumberVisualizationProps) {
  // Extract common variables (filter out internal keys)
  const keys = Object.keys(data).filter(
    key => !['type', 'history', 'formula'].includes(key)
  );

  const renderValue = (value: unknown): string => {
    if (value === null || value === undefined) return '—';
    if (typeof value === 'object') return JSON.stringify(value);
    return String(value);
  };

  return (
    <div className="w-full max-w-lg mx-auto">
      {/* Main Variables */}
      <div className="grid grid-cols-2 gap-4 mb-6">
        {keys.map((key, index) => {
          const value = data[key];
          return (
            <motion.div
              key={key}
              className="p-4 rounded-xl bg-zinc-800/50 border border-zinc-700/50"
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: index * 0.1 }}
            >
              <div className="text-xs text-zinc-500 uppercase tracking-wider mb-1 font-medium">
                {key}
              </div>
              <motion.div
                className="text-2xl md:text-3xl font-mono font-bold"
                key={`${key}-${renderValue(value)}`}
                initial={{ scale: 1.2, color: '#818cf8' }}
                animate={{ scale: 1, color: '#f4f4f5' }}
                transition={{ duration: 0.3 }}
              >
                {renderValue(value)}
              </motion.div>
            </motion.div>
          );
        })}
      </div>

      {/* Formula Display */}
      {typeof data.formula === 'string' && (
        <div className="p-4 rounded-xl bg-indigo-500/10 border border-indigo-500/30 text-center">
          <div className="text-sm text-indigo-400 font-medium mb-2">Formula</div>
          <div className="text-lg font-mono text-indigo-300">
            {data.formula}
          </div>
        </div>
      )}

      {/* History / Steps */}
      {Array.isArray(data.history) && data.history.length > 0 && (
        <div className="mt-6">
          <div className="text-sm text-zinc-500 uppercase tracking-wider mb-3 font-medium">
            History
          </div>
          <div className="flex flex-wrap gap-2">
            {data.history.slice(-10).map((item, i) => (
              <motion.span
                key={i}
                className="px-3 py-1 rounded-lg bg-zinc-800/70 border border-zinc-700/50 font-mono text-sm"
                initial={{ opacity: 0, scale: 0.8 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ delay: i * 0.05 }}
              >
                {String(item)}
              </motion.span>
            ))}
          </div>
        </div>
      )}

      {/* Step Indicator */}
      <div className="mt-6 text-center">
        <motion.div
          className="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-zinc-800/70 border border-zinc-700/50"
          key={step}
          initial={{ scale: 0.95 }}
          animate={{ scale: 1 }}
        >
          <div className="w-2 h-2 rounded-full bg-indigo-500 animate-pulse" />
          <span className="text-sm text-zinc-400">Processing step {step + 1}</span>
        </motion.div>
      </div>
    </div>
  );
}
