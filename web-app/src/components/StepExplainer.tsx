'use client';

import { motion } from 'framer-motion';
import { Play, Pause, SkipBack, SkipForward, RotateCcw } from 'lucide-react';
import { useState, useEffect, useCallback } from 'react';
import type { Step } from '@/lib/types';

interface StepControlsProps {
  steps: Step[];
  currentStep: number;
  onStepChange: (step: number) => void;
  isPlaying: boolean;
  onPlayPause: () => void;
  speed: number;
  onSpeedChange: (speed: number) => void;
}

export function StepControls({
  steps,
  currentStep,
  onStepChange,
  isPlaying,
  onPlayPause,
  speed,
  onSpeedChange,
}: StepControlsProps) {
  const canGoBack = currentStep > 0;
  const canGoForward = currentStep < steps.length - 1;

  return (
    <div className="flex flex-col gap-4 p-4 bg-zinc-800/50 rounded-lg border border-zinc-700">
      {/* Step indicator */}
      <div className="flex items-center justify-between text-sm">
        <span className="text-zinc-400">
          Step <span className="text-white font-mono">{currentStep + 1}</span> of{' '}
          <span className="text-white font-mono">{steps.length}</span>
        </span>
        <div className="flex items-center gap-2">
          <span className="text-zinc-400 text-xs">Speed:</span>
          <input
            type="range"
            min="0.5"
            max="3"
            step="0.5"
            value={speed}
            onChange={(e) => onSpeedChange(parseFloat(e.target.value))}
            className="w-20 h-1 bg-zinc-600 rounded-lg appearance-none cursor-pointer accent-indigo-500"
          />
          <span className="text-white font-mono text-xs w-8">{speed}x</span>
        </div>
      </div>

      {/* Progress bar */}
      <div className="progress-bar">
        <motion.div
          className="progress-bar-fill"
          initial={{ width: 0 }}
          animate={{ width: `${((currentStep + 1) / steps.length) * 100}%` }}
          transition={{ duration: 0.3 }}
        />
      </div>

      {/* Controls */}
      <div className="flex items-center justify-center gap-3">
        <button
          onClick={() => onStepChange(0)}
          disabled={currentStep === 0}
          className="step-button"
          title="Reset"
        >
          <RotateCcw size={18} />
        </button>
        <button
          onClick={() => onStepChange(currentStep - 1)}
          disabled={!canGoBack}
          className="step-button"
          title="Previous step"
        >
          <SkipBack size={18} />
        </button>
        <button
          onClick={onPlayPause}
          className={`step-button ${isPlaying ? 'play' : ''}`}
          title={isPlaying ? 'Pause' : 'Play'}
        >
          {isPlaying ? <Pause size={20} /> : <Play size={20} />}
        </button>
        <button
          onClick={() => onStepChange(currentStep + 1)}
          disabled={!canGoForward}
          className="step-button"
          title="Next step"
        >
          <SkipForward size={18} />
        </button>
      </div>

      {/* Current step description */}
      {steps[currentStep] && (
        <motion.div
          key={currentStep}
          className="p-3 bg-zinc-900 rounded-lg border border-zinc-700"
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.2 }}
        >
          <p className="text-zinc-300 text-sm leading-relaxed">
            {steps[currentStep].description}
          </p>
          {steps[currentStep].variables && (
            <div className="flex flex-wrap gap-2 mt-2 pt-2 border-t border-zinc-700">
              {Object.entries(steps[currentStep].variables!).map(([key, value]) => (
                <span
                  key={key}
                  className="px-2 py-1 bg-zinc-800 rounded text-xs font-mono"
                >
                  <span className="text-indigo-400">{key}</span>
                  <span className="text-zinc-500"> = </span>
                  <span className="text-orange-400">
                    {Array.isArray(value) ? `[${value.join(', ')}]` : String(value)}
                  </span>
                </span>
              ))}
            </div>
          )}
        </motion.div>
      )}
    </div>
  );
}

interface StepExplainerProps {
  steps: Step[];
  onStepChange?: (step: number, state: Step['visualState']) => void;
}

export function StepExplainer({ steps, onStepChange }: StepExplainerProps) {
  const [currentStep, setCurrentStep] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [speed, setSpeed] = useState(1);

  const goToStep = useCallback((step: number) => {
    if (step >= 0 && step < steps.length) {
      setCurrentStep(step);
      onStepChange?.(step, steps[step].visualState);
    }
  }, [steps, onStepChange]);

  useEffect(() => {
    if (!isPlaying) return;

    const interval = setInterval(() => {
      setCurrentStep((prev) => {
        if (prev >= steps.length - 1) {
          setIsPlaying(false);
          return prev;
        }
        const next = prev + 1;
        onStepChange?.(next, steps[next].visualState);
        return next;
      });
    }, 1000 / speed);

    return () => clearInterval(interval);
  }, [isPlaying, speed, steps, onStepChange]);

  return (
    <StepControls
      steps={steps}
      currentStep={currentStep}
      onStepChange={goToStep}
      isPlaying={isPlaying}
      onPlayPause={() => setIsPlaying(!isPlaying)}
      speed={speed}
      onSpeedChange={setSpeed}
    />
  );
}
