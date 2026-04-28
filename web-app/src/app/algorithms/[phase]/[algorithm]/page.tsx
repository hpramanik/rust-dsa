'use client';

import { useParams, notFound } from 'next/navigation';
import Link from 'next/link';
import { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { 
  ArrowLeft, ArrowRight, Play, Pause, SkipBack, SkipForward, 
  Code2, BookOpen, Sparkles, Timer, Layers, ChevronLeft, ChevronRight,
  Home, Terminal
} from 'lucide-react';
import { getPhaseBySlug, getAlgorithmById, getNextAlgorithm, getPreviousAlgorithm, getPhaseForAlgorithm } from '@/lib/algorithms';
import { CodeDisplay } from '@/components/CodeDisplay';
import { RustFeatureCard } from '@/components/RustFeatureCard';
import { ArrayVisualization } from '@/components/visualizations/ArrayVisualization';
import { NumberVisualization } from '@/components/visualizations/NumberVisualization';
import { RustPlayground } from '@/components/RustPlayground';
import { useUserProgress, DEFAULT_PROGRESS } from '@/hooks/useLocalStorage';

export default function AlgorithmPage() {
  const params = useParams();
  const phaseSlug = params.phase as string;
  const algorithmId = params.algorithm as string;

  const phase = getPhaseBySlug(phaseSlug);
  const algorithm = phase ? getAlgorithmById(phaseSlug, algorithmId) : undefined;

  const [userProgress, setUserProgress] = useUserProgress();
  const [currentStep, setCurrentStep] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [activeTab, setActiveTab] = useState<'visualization' | 'code' | 'explanation' | 'rust' | 'playground'>('visualization');

  // Save progress to local storage when algorithm/step/tab changes
  useEffect(() => {
    if (!phase || !algorithm) return;
    
    setUserProgress(prev => ({
      ...prev,
      lastVisitedAlgorithm: {
        phaseSlug,
        algorithmId,
        algorithmNumber: algorithm.number,
        title: algorithm.title,
      },
      lastStep: currentStep,
      lastTab: activeTab,
      visitedAlgorithms: prev.visitedAlgorithms.includes(algorithm.number) 
        ? prev.visitedAlgorithms 
        : [...prev.visitedAlgorithms, algorithm.number],
      lastVisitedAt: new Date().toISOString(),
    }));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [algorithmId, currentStep, activeTab]);

  // Reset step and playing when algorithm changes
  useEffect(() => {
    setCurrentStep(0);
    setIsPlaying(false);
    setActiveTab('visualization');
  }, [algorithmId]);

  useEffect(() => {
    if (!isPlaying || !algorithm) return;
    const interval = setInterval(() => {
      setCurrentStep(prev => {
        if (prev >= algorithm.steps.length - 1) {
          setIsPlaying(false);
          return prev;
        }
        return prev + 1;
      });
    }, 1500);
    return () => clearInterval(interval);
  }, [isPlaying, algorithm]);

  if (!phase || !algorithm) {
    notFound();
  }

  const nextAlgorithm = getNextAlgorithm(algorithm);
  const prevAlgorithm = getPreviousAlgorithm(algorithm);
  const currentStepData = algorithm.steps[currentStep];

  const tabs = [
    { id: 'visualization', label: 'Visualization', icon: Sparkles },
    { id: 'code', label: 'Code', icon: Code2 },
    { id: 'explanation', label: 'Explanation', icon: BookOpen },
    { id: 'rust', label: 'Rust Focus', icon: Layers },
    ...(algorithm.playground ? [{ id: 'playground', label: 'Playground', icon: Terminal }] : []),
  ];

  return (
    <div className="min-h-screen">
      <div className="mesh-background" />
      
      {/* Header */}
      <header className="sticky top-0 z-50 glass border-b border-zinc-800/50">
        <div className="container py-4">
          <div className="flex items-center justify-between gap-4">
            {/* Back Navigation */}
            <div className="flex items-center gap-3">
              <Link 
                href="/" 
                className="p-2 rounded-lg bg-zinc-800/50 hover:bg-zinc-700/50 transition-colors"
                title="Home"
              >
                <Home className="w-4 h-4" />
              </Link>
              <div className="hidden sm:block">
                <div className="text-xs text-indigo-400 font-medium">Phase {phase.id}</div>
                <div className="text-sm font-semibold">{phase.name}</div>
              </div>
            </div>

            {/* Algorithm Title */}
            <div className="flex-1 min-w-0 text-center">
              <div className="text-xs text-zinc-500 mb-0.5">#{algorithm.number}</div>
              <h1 className="text-lg md:text-xl font-bold truncate">{algorithm.title}</h1>
            </div>

            {/* Complexity */}
            <div className="hidden md:flex items-center gap-2">
              <div className="complexity-badge">
                <Timer className="w-3 h-3" />
                {algorithm.complexity.time}
              </div>
              <div className="complexity-badge">
                <Layers className="w-3 h-3" />
                {algorithm.complexity.space}
              </div>
            </div>
          </div>
        </div>
      </header>

      <main className="container py-6 md:py-8">
        {/* Algorithm Summary */}
        <div className="mb-6 p-4 md:p-6 glass-card">
          {/* Definition */}
          {algorithm.definition && (
            <div className="mb-4 pb-4 border-b border-zinc-700/50">
              <h2 className="text-sm font-semibold text-indigo-400 uppercase tracking-wider mb-2">What is it?</h2>
              <p className="text-zinc-300 leading-relaxed">{algorithm.definition}</p>
            </div>
          )}

          {/* Problem Statement */}
          {algorithm.problemStatement && (
            <div className="mb-4 pb-4 border-b border-zinc-700/50">
              <h2 className="text-sm font-semibold text-emerald-400 uppercase tracking-wider mb-2">Problem</h2>
              <p className="text-zinc-300">{algorithm.problemStatement}</p>
            </div>
          )}

          <div className="flex flex-col md:flex-row md:items-start gap-4">
            <div className="flex-1">
              <h2 className="text-sm font-semibold text-zinc-400 uppercase tracking-wider mb-2">Logic</h2>
              <p className="text-zinc-300">{algorithm.logic}</p>
            </div>
            <div className="md:border-l md:border-zinc-700/50 md:pl-4">
              <h2 className="text-sm font-semibold text-zinc-400 uppercase tracking-wider mb-2">Rust Focus</h2>
              <div className="rust-badge">{algorithm.rustFocus}</div>
            </div>
          </div>

          {/* Real World Applications */}
          {algorithm.realWorldApplications && algorithm.realWorldApplications.length > 0 && (
            <div className="mt-4 pt-4 border-t border-zinc-700/50">
              <h2 className="text-sm font-semibold text-amber-400 uppercase tracking-wider mb-2">Real-World Applications</h2>
              <div className="flex flex-wrap gap-2">
                {algorithm.realWorldApplications.map((app, index) => (
                  <span key={index} className="text-xs px-3 py-1.5 bg-amber-500/10 text-amber-300 rounded-full border border-amber-500/20">
                    {app}
                  </span>
                ))}
              </div>
            </div>
          )}

          {/* Mobile Complexity */}
          <div className="flex items-center gap-2 mt-4 md:hidden">
            <div className="complexity-badge">
              <Timer className="w-3 h-3" />
              {algorithm.complexity.time}
            </div>
            <div className="complexity-badge">
              <Layers className="w-3 h-3" />
              {algorithm.complexity.space}
            </div>
          </div>
        </div>

        {/* Tabs */}
        <div className="tabs-container mb-6">
          {tabs.map(tab => {
            const Icon = tab.icon;
            return (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id as typeof activeTab)}
                className={`tab-button ${activeTab === tab.id ? 'active' : ''}`}
              >
                <Icon className="w-4 h-4 inline-block mr-2" />
                <span className="hidden sm:inline">{tab.label}</span>
              </button>
            );
          })}
        </div>

        {/* Tab Content */}
        <AnimatePresence mode="wait">
          <motion.div
            key={activeTab}
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -10 }}
            transition={{ duration: 0.2 }}
          >
            {activeTab === 'visualization' && (
              <div className="space-y-6">
                {/* Visualization */}
                <div className="visualization-container">
                  {algorithm.visualizationType === 'number' ? (
                    <NumberVisualization
                      data={(currentStepData?.visualState?.data || {}) as Record<string, unknown>}
                      step={currentStep}
                    />
                  ) : algorithm.visualizationType === 'array' ? (
                    <ArrayVisualization
                      data={currentStepData?.visualState?.data || { array: [] }}
                    />
                  ) : (
                    <div className="text-center text-zinc-500">
                      <Sparkles className="w-12 h-12 mx-auto mb-4 opacity-50" />
                      <p>Visualization for {algorithm.visualizationType} type</p>
                    </div>
                  )}
                </div>

                {/* Step Controls */}
                <div className="step-controls">
                  <button
                    onClick={() => setCurrentStep(0)}
                    disabled={currentStep === 0}
                    title="Reset"
                  >
                    <SkipBack className="w-4 h-4" />
                  </button>
                  <button
                    onClick={() => setCurrentStep(prev => Math.max(0, prev - 1))}
                    disabled={currentStep === 0}
                    title="Previous"
                  >
                    <ChevronLeft className="w-4 h-4" />
                  </button>
                  <button
                    onClick={() => setIsPlaying(!isPlaying)}
                    className={isPlaying ? 'bg-indigo-600 border-indigo-600 text-white' : ''}
                    title={isPlaying ? 'Pause' : 'Play'}
                  >
                    {isPlaying ? <Pause className="w-4 h-4" /> : <Play className="w-4 h-4" />}
                  </button>
                  <button
                    onClick={() => setCurrentStep(prev => Math.min(algorithm.steps.length - 1, prev + 1))}
                    disabled={currentStep === algorithm.steps.length - 1}
                    title="Next"
                  >
                    <ChevronRight className="w-4 h-4" />
                  </button>
                  <button
                    onClick={() => setCurrentStep(algorithm.steps.length - 1)}
                    disabled={currentStep === algorithm.steps.length - 1}
                    title="End"
                  >
                    <SkipForward className="w-4 h-4" />
                  </button>
                  <span className="step-indicator">
                    Step {currentStep + 1} / {algorithm.steps.length}
                  </span>
                </div>

                {/* Step Description */}
                {currentStepData && (
                  <div className="glass-card p-4">
                    <div className="text-sm text-indigo-400 font-medium mb-2">Current Step</div>
                    <p className="text-zinc-300">{currentStepData.description}</p>
                  </div>
                )}
              </div>
            )}

            {activeTab === 'code' && (
              <div className="code-container">
                <CodeDisplay
                  code={algorithm.code}
                  highlightLines={currentStepData?.codeLineHighlight || []}
                />
              </div>
            )}

            {activeTab === 'explanation' && (
              <div className="space-y-6">
                <div className="glass-card p-6">
                  <h3 className="text-lg font-semibold mb-4 flex items-center gap-2">
                    <BookOpen className="w-5 h-5 text-indigo-400" />
                    How it Works
                  </h3>
                  <p className="text-zinc-300 leading-relaxed">{algorithm.logic}</p>
                </div>

                <div className="glass-card p-6">
                  <h3 className="text-lg font-semibold mb-4">Step by Step</h3>
                  <div className="space-y-3">
                    {algorithm.steps.map((step, index) => (
                      <div
                        key={step.id}
                        className={`flex gap-4 p-3 rounded-lg transition-colors ${
                          index === currentStep
                            ? 'bg-indigo-500/10 border border-indigo-500/30'
                            : 'bg-zinc-800/30'
                        }`}
                      >
                        <div className="shrink-0 w-8 h-8 rounded-full bg-indigo-500/20 flex items-center justify-center text-sm font-bold text-indigo-400">
                          {index + 1}
                        </div>
                        <p className="text-zinc-300 text-sm leading-relaxed pt-1">{step.description}</p>
                      </div>
                    ))}
                  </div>
                </div>

                <div className="glass-card p-6">
                  <h3 className="text-lg font-semibold mb-4">Complexity Analysis</h3>
                  <div className="grid grid-cols-2 gap-4">
                    <div className="p-4 bg-zinc-800/30 rounded-lg">
                      <div className="text-sm text-zinc-400 mb-1">Time Complexity</div>
                      <div className="text-xl font-mono font-bold text-indigo-400">
                        {algorithm.complexity.time}
                      </div>
                    </div>
                    <div className="p-4 bg-zinc-800/30 rounded-lg">
                      <div className="text-sm text-zinc-400 mb-1">Space Complexity</div>
                      <div className="text-xl font-mono font-bold text-purple-400">
                        {algorithm.complexity.space}
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            )}

            {activeTab === 'rust' && (
              <div className="space-y-6">
                <RustFeatureCard
                  feature={algorithm.rustFocus}
                  description={algorithm.rustFeatureDetails}
                  codeExample={algorithm.code}
                />
              </div>
            )}

            {activeTab === 'playground' && algorithm.playground && (
              <div className="space-y-6">
                <RustPlayground
                  task={algorithm.playground.task}
                  template={algorithm.playground.template}
                  expectedOutput={algorithm.playground.expectedOutput}
                  hints={algorithm.playground.hints}
                />
              </div>
            )}
          </motion.div>
        </AnimatePresence>

        {/* Navigation */}
        <div className="flex items-center justify-between mt-8 pt-6 border-t border-zinc-800/50">
          {prevAlgorithm ? (
            <Link
              href={`/algorithms/${getPhaseForAlgorithm(prevAlgorithm.number)?.slug}/${prevAlgorithm.id}`}
              className="flex items-center gap-2 px-4 py-2 rounded-lg bg-zinc-800/50 hover:bg-zinc-700/50 transition-colors group"
            >
              <ArrowLeft className="w-4 h-4 group-hover:-translate-x-1 transition-transform" />
              <span className="hidden sm:inline text-sm">{prevAlgorithm.title}</span>
              <span className="sm:hidden text-sm">Previous</span>
            </Link>
          ) : (
            <div />
          )}
          
          {nextAlgorithm ? (
            <Link
              href={`/algorithms/${getPhaseForAlgorithm(nextAlgorithm.number)?.slug}/${nextAlgorithm.id}`}
              className="flex items-center gap-2 px-4 py-2 rounded-lg bg-zinc-800/50 hover:bg-zinc-700/50 transition-colors group"
            >
              <span className="hidden sm:inline text-sm">{nextAlgorithm.title}</span>
              <span className="sm:hidden text-sm">Next</span>
              <ArrowRight className="w-4 h-4 group-hover:translate-x-1 transition-transform" />
            </Link>
          ) : (
            <div />
          )}
        </div>
      </main>
    </div>
  );
}
