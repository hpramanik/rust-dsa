'use client';

import { useState, useRef, useCallback, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import {
  Play, RotateCcw, ChevronDown, CheckCircle2, XCircle,
  Lightbulb, Terminal, Loader2, AlertTriangle, Clock,
} from 'lucide-react';

interface PlaygroundProps {
  task: string;
  template: string;
  expectedOutput: string;
  hints?: string[];
}

type Verdict = 'idle' | 'running' | 'correct' | 'wrong' | 'error' | 'timeout' | 'blocked';

interface RunResult {
  stdout: string;
  stderr: string;
  compilationError: boolean;
  timedOut?: boolean;
  success: boolean;
  executionTimeMs: number;
  error?: string;
  blocked?: boolean;
}

export function RustPlayground({ task, template, expectedOutput, hints = [] }: PlaygroundProps) {
  const [code, setCode] = useState(template);
  const [verdict, setVerdict] = useState<Verdict>('idle');
  const [result, setResult] = useState<RunResult | null>(null);
  const [hintsShown, setHintsShown] = useState(0);
  const [failCount, setFailCount] = useState(0);
  const [showOutput, setShowOutput] = useState(false);
  const [showHints, setShowHints] = useState(false);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const lineCountRef = useRef<HTMLDivElement>(null);

  // Sync line numbers with textarea scroll
  const syncScroll = useCallback(() => {
    if (textareaRef.current && lineCountRef.current) {
      lineCountRef.current.scrollTop = textareaRef.current.scrollTop;
    }
  }, []);

  const lineCount = code.split('\n').length;

  // Handle Tab key in textarea
  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Tab') {
      e.preventDefault();
      const ta = textareaRef.current!;
      const start = ta.selectionStart;
      const end = ta.selectionEnd;
      const newCode = code.substring(0, start) + '    ' + code.substring(end);
      setCode(newCode);
      requestAnimationFrame(() => {
        ta.selectionStart = ta.selectionEnd = start + 4;
      });
    }
  };

  const handleReset = () => {
    setCode(template);
    setVerdict('idle');
    setResult(null);
    setShowOutput(false);
    textareaRef.current?.focus();
  };

  const handleRun = useCallback(async () => {
    setVerdict('running');
    setResult(null);
    setShowOutput(false);

    try {
      const res = await fetch('/api/playground/run', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ code }),
      });

      const data: RunResult = await res.json();

      if (!res.ok || data.blocked) {
        setVerdict('blocked');
        setResult(data);
        setShowOutput(true);
        return;
      }

      setResult(data);
      setShowOutput(true);

      if (data.timedOut) {
        setVerdict('timeout');
        return;
      }
      if (data.compilationError || !data.success) {
        setVerdict('error');
        return;
      }

      // Normalize line endings and trim trailing whitespace for comparison
      const normalize = (s: string) =>
        s.replace(/\r\n/g, '\n').replace(/[ \t]+$/gm, '').trim();

      if (normalize(data.stdout) === normalize(expectedOutput)) {
        setVerdict('correct');
      } else {
        setVerdict('wrong');
        setFailCount(c => c + 1);
        // Auto-reveal next hint after 2nd failure
        if (failCount >= 1 && hintsShown < hints.length) {
          setHintsShown(h => h + 1);
          setShowHints(true);
        }
      }
    } catch {
      setVerdict('error');
      setResult({ stdout: '', stderr: 'Network error — could not reach the server.', compilationError: false, success: false, executionTimeMs: 0 });
      setShowOutput(true);
    }
  }, [code, expectedOutput, failCount, hints.length, hintsShown]);

  // Keyboard shortcut: Ctrl+Enter / Cmd+Enter to run
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault();
        if (verdict !== 'running') handleRun();
      }
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [handleRun, verdict]);

  const verdictConfig = {
    correct: {
      icon: CheckCircle2,
      label: 'Correct! Well done!',
      color: 'text-emerald-400',
      bg: 'bg-emerald-500/10 border-emerald-500/30',
      glow: '0 0 30px rgba(16,185,129,0.3)',
    },
    wrong: {
      icon: XCircle,
      label: 'Wrong output — try again!',
      color: 'text-rose-400',
      bg: 'bg-rose-500/10 border-rose-500/30',
      glow: '0 0 30px rgba(239,68,68,0.2)',
    },
    error: {
      icon: AlertTriangle,
      label: 'Compilation / Runtime Error',
      color: 'text-amber-400',
      bg: 'bg-amber-500/10 border-amber-500/30',
      glow: '',
    },
    timeout: {
      icon: Clock,
      label: 'Execution Timed Out (5s limit)',
      color: 'text-orange-400',
      bg: 'bg-orange-500/10 border-orange-500/30',
      glow: '',
    },
    blocked: {
      icon: AlertTriangle,
      label: 'Code Blocked — Unsafe API detected',
      color: 'text-red-400',
      bg: 'bg-red-500/10 border-red-500/30',
      glow: '',
    },
    running: { icon: Loader2, label: 'Running…', color: 'text-indigo-400', bg: '', glow: '' },
    idle: { icon: Terminal, label: '', color: '', bg: '', glow: '' },
  };

  const vc = verdictConfig[verdict];

  return (
    <div className="playground-root space-y-4">
      {/* ── Task Description ── */}
      <div className="glass-card p-5 border border-indigo-500/20">
        <div className="flex items-start gap-3">
          <Terminal className="w-5 h-5 text-indigo-400 shrink-0 mt-0.5" />
          <div>
            <div className="text-xs font-semibold text-indigo-400 uppercase tracking-wider mb-1">
              Your Task
            </div>
            <p className="text-zinc-300 leading-relaxed text-sm">{task}</p>
          </div>
        </div>
        <div className="mt-3 pt-3 border-t border-zinc-700/50 flex items-center gap-2 text-xs text-zinc-500">
          <kbd className="px-1.5 py-0.5 bg-zinc-800 rounded border border-zinc-700 font-mono">Ctrl</kbd>
          <span>+</span>
          <kbd className="px-1.5 py-0.5 bg-zinc-800 rounded border border-zinc-700 font-mono">Enter</kbd>
          <span>to run &nbsp;·&nbsp;</span>
          <kbd className="px-1.5 py-0.5 bg-zinc-800 rounded border border-zinc-700 font-mono">Tab</kbd>
          <span>for 4-space indent</span>
        </div>
      </div>

      {/* ── Editor ── */}
      <AnimatePresence>
        <motion.div
          animate={verdict === 'correct' ? { boxShadow: '0 0 40px rgba(16,185,129,0.35)' } : verdict === 'wrong' ? { boxShadow: '0 0 30px rgba(239,68,68,0.2)' } : { boxShadow: 'none' }}
          transition={{ duration: 0.4 }}
          className="rounded-xl overflow-hidden border border-zinc-700/60"
        >
          {/* Editor header */}
          <div className="flex items-center justify-between px-4 py-2.5 bg-zinc-900/80 border-b border-zinc-700/50">
            <div className="flex items-center gap-2">
              <div className="w-3 h-3 rounded-full bg-rose-500/70" />
              <div className="w-3 h-3 rounded-full bg-amber-500/70" />
              <div className="w-3 h-3 rounded-full bg-emerald-500/70" />
              <span className="ml-2 text-xs text-zinc-500 font-mono">main.rs</span>
            </div>
            <button
              onClick={handleReset}
              className="flex items-center gap-1.5 text-xs text-zinc-500 hover:text-zinc-300 transition-colors"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              Reset
            </button>
          </div>

          {/* Code area */}
          <div className="relative flex bg-zinc-950/90 min-h-[260px] max-h-[480px] overflow-hidden">
            {/* Line numbers */}
            <div
              ref={lineCountRef}
              className="select-none shrink-0 w-12 py-4 text-right pr-3 text-zinc-600 font-mono text-sm leading-6 overflow-hidden"
              aria-hidden
            >
              {Array.from({ length: lineCount }, (_, i) => (
                <div key={i}>{i + 1}</div>
              ))}
            </div>

            {/* Textarea */}
            <textarea
              ref={textareaRef}
              value={code}
              onChange={e => setCode(e.target.value)}
              onKeyDown={handleKeyDown}
              onScroll={syncScroll}
              spellCheck={false}
              autoCapitalize="none"
              autoCorrect="off"
              className="flex-1 resize-none bg-transparent py-4 pr-4 font-mono text-sm leading-6 text-zinc-200 caret-indigo-400 outline-none overflow-auto"
              style={{ tabSize: 4 }}
              disabled={verdict === 'running'}
            />
          </div>
        </motion.div>
      </AnimatePresence>

      {/* ── Action bar ── */}
      <div className="flex items-center gap-3">
        <button
          onClick={handleRun}
          disabled={verdict === 'running'}
          className="flex items-center gap-2 px-5 py-2.5 rounded-lg font-semibold text-sm bg-indigo-600 hover:bg-indigo-500 disabled:opacity-60 disabled:cursor-not-allowed transition-all active:scale-95"
          id="playground-run-btn"
        >
          {verdict === 'running' ? (
            <Loader2 className="w-4 h-4 animate-spin" />
          ) : (
            <Play className="w-4 h-4" />
          )}
          {verdict === 'running' ? 'Compiling…' : 'Run Code'}
        </button>

        {hints.length > 0 && (
          <button
            onClick={() => { setShowHints(v => !v); if (hintsShown === 0) setHintsShown(1); }}
            className="flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm bg-zinc-800/60 hover:bg-zinc-700/60 text-amber-400 transition-colors"
            id="playground-hints-btn"
          >
            <Lightbulb className="w-4 h-4" />
            Hints ({hintsShown}/{hints.length})
          </button>
        )}

        {/* Inline verdict badge */}
        <AnimatePresence>
          {verdict !== 'idle' && verdict !== 'running' && (
            <motion.div
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0 }}
              className={`flex items-center gap-2 px-3 py-2 rounded-lg border text-sm font-semibold ${vc.bg} ${vc.color}`}
            >
              <vc.icon className="w-4 h-4" />
              {vc.label}
            </motion.div>
          )}
        </AnimatePresence>
      </div>

      {/* ── Hints Panel ── */}
      <AnimatePresence>
        {showHints && hintsShown > 0 && (
          <motion.div
            initial={{ opacity: 0, height: 0 }}
            animate={{ opacity: 1, height: 'auto' }}
            exit={{ opacity: 0, height: 0 }}
            className="overflow-hidden"
          >
            <div className="glass-card p-4 border border-amber-500/20 space-y-2">
              <div className="flex items-center gap-2 text-amber-400 font-semibold text-sm mb-3">
                <Lightbulb className="w-4 h-4" />
                Hints
              </div>
              {hints.slice(0, hintsShown).map((hint, i) => (
                <div key={i} className="flex gap-3 text-sm text-zinc-300">
                  <span className="shrink-0 w-5 h-5 rounded-full bg-amber-500/20 text-amber-400 flex items-center justify-center text-xs font-bold">
                    {i + 1}
                  </span>
                  <p>{hint}</p>
                </div>
              ))}
              {hintsShown < hints.length && (
                <button
                  onClick={() => setHintsShown(h => h + 1)}
                  className="text-xs text-amber-400/70 hover:text-amber-400 transition-colors mt-1"
                >
                  Reveal next hint →
                </button>
              )}
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      {/* ── Output Panel ── */}
      <AnimatePresence>
        {showOutput && result && (
          <motion.div
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0 }}
            className="space-y-3"
          >
            {/* Expected vs Actual (only on wrong) */}
            {verdict === 'wrong' && (
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                <div className="glass-card p-4 border border-emerald-500/20">
                  <div className="text-xs font-semibold text-emerald-400 uppercase tracking-wider mb-2">
                    Expected Output
                  </div>
                  <pre className="font-mono text-sm text-zinc-200 whitespace-pre-wrap break-all">
                    {expectedOutput}
                  </pre>
                </div>
                <div className="glass-card p-4 border border-rose-500/20">
                  <div className="text-xs font-semibold text-rose-400 uppercase tracking-wider mb-2">
                    Your Output
                  </div>
                  <pre className="font-mono text-sm text-zinc-200 whitespace-pre-wrap break-all">
                    {result.stdout || <span className="text-zinc-600 italic">(empty)</span>}
                  </pre>
                </div>
              </div>
            )}

            {/* Correct output confirmation */}
            {verdict === 'correct' && (
              <div className="glass-card p-4 border border-emerald-500/30 bg-emerald-500/5">
                <div className="text-xs font-semibold text-emerald-400 uppercase tracking-wider mb-2">
                  Output ✓
                </div>
                <pre className="font-mono text-sm text-zinc-200 whitespace-pre-wrap">
                  {result.stdout}
                </pre>
              </div>
            )}

            {/* Compilation / runtime errors */}
            {(result.compilationError || result.stderr) && (
              <div className="glass-card p-4 border border-amber-500/20">
                <button
                  onClick={() => setShowOutput(v => !v)}
                  className="w-full flex items-center justify-between text-xs font-semibold text-amber-400 uppercase tracking-wider mb-2"
                >
                  <span className="flex items-center gap-2">
                    <AlertTriangle className="w-3.5 h-3.5" />
                    {result.compilationError ? 'Compiler Error' : 'Stderr / Warnings'}
                  </span>
                  <ChevronDown className="w-3.5 h-3.5" />
                </button>
                <pre className="font-mono text-xs text-amber-200/80 whitespace-pre-wrap break-all overflow-auto max-h-64">
                  {result.stderr}
                </pre>
              </div>
            )}

            {/* Execution time */}
            {verdict !== 'error' && verdict !== 'timeout' && (
              <div className="text-xs text-zinc-600 text-right">
                Ran in {result.executionTimeMs}ms
              </div>
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
