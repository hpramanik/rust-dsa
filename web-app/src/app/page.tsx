'use client';

import Link from 'next/link';
import { allPhases } from '@/lib/algorithms';
import { BookOpen, Code2, Sparkles, Layers, ArrowRight, Zap, Trophy, Target } from 'lucide-react';
import { ResumeProgress } from '@/components/ResumeProgress';

export default function Home() {
  const totalAlgorithms = allPhases.reduce((sum, p) => sum + p.algorithms.length, 0);

  return (
    <div className="min-h-screen">
      {/* Mesh Background */}
      <div className="mesh-background" />

      {/* Hero Section */}
      <section className="hero-section">
        <div className="hero-glow" />
        <div className="container relative z-10">
          {/* Badge */}
          <div className="flex justify-center mb-6">
            <div className="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-linear-to-r from-indigo-500/10 to-purple-500/10 border border-indigo-500/20">
              <Sparkles className="w-4 h-4 text-indigo-400" />
              <span className="text-sm font-medium text-indigo-300">Interactive Learning Platform</span>
            </div>
          </div>

          {/* Title */}
          <h1 className="hero-title">
            Learn Rust Through<br />
            <span className="bg-linear-to-r from-indigo-400 via-purple-400 to-pink-400 bg-clip-text text-transparent">
              Data Structures & Algorithms
            </span>
          </h1>

          {/* Subtitle */}
          <p className="hero-subtitle">
            Master Rust programming by solving 100 carefully crafted DSA problems. 
            Each algorithm teaches specific Rust concepts through interactive visualizations.
          </p>

          {/* CTA Buttons */}
          <div className="flex flex-wrap items-center justify-center gap-4 mb-8">
            <Link 
              href={`/algorithms/${allPhases[0]?.slug}/${allPhases[0]?.algorithms[0]?.id || ''}`}
              className="btn btn-primary"
            >
              Start Learning
              <ArrowRight className="w-4 h-4" />
            </Link>
            <Link href="#phases" className="btn btn-secondary">
              Browse All Phases
            </Link>
          </div>

          {/* Stats */}
          <div className="stats-grid">
            <div className="stat-item">
              <div className="stat-value">{totalAlgorithms}</div>
              <div className="stat-label">Algorithms</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{allPhases.length}</div>
              <div className="stat-label">Phases</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">100%</div>
              <div className="stat-label">Interactive</div>
            </div>
          </div>
        </div>
      </section>

      {/* Resume Progress Section - Shows for returning users */}
      <section className="container -mt-4 relative z-20">
        <ResumeProgress />
      </section>

      {/* Features Section */}
      <section className="py-16 md:py-24">
        <div className="container">
          <div className="text-center mb-12">
            <h2 className="text-2xl md:text-3xl font-bold mb-4">Why Learn Rust with DSA?</h2>
            <p className="text-zinc-400 max-w-2xl mx-auto">
              The best way to learn Rust&apos;s unique features is through hands-on problem solving.
            </p>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            <div className="feature-card animate-fade-in stagger-1">
              <div className="feature-icon">
                <Zap className="w-7 h-7" />
              </div>
              <h3 className="text-lg font-semibold mb-2">Interactive Visualizations</h3>
              <p className="text-zinc-400 text-sm">
                Watch algorithms execute step-by-step with animated visualizations that make complex concepts clear.
              </p>
            </div>

            <div className="feature-card animate-fade-in stagger-2">
              <div className="feature-icon">
                <Code2 className="w-7 h-7" />
              </div>
              <h3 className="text-lg font-semibold mb-2">Rust-First Approach</h3>
              <p className="text-zinc-400 text-sm">
                Each algorithm highlights specific Rust features like ownership, borrowing, pattern matching, and more.
              </p>
            </div>

            <div className="feature-card animate-fade-in stagger-3">
              <div className="feature-icon">
                <Target className="w-7 h-7" />
              </div>
              <h3 className="text-lg font-semibold mb-2">Progressive Learning</h3>
              <p className="text-zinc-400 text-sm">
                10 phases from basics to advanced system programming, each building on previous knowledge.
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Phases Section */}
      <section id="phases" className="py-16 md:py-24 bg-zinc-900/30">
        <div className="container">
          <div className="text-center mb-12">
            <h2 className="text-2xl md:text-3xl font-bold mb-4">
              <span className="bg-linear-to-r from-indigo-400 to-purple-400 bg-clip-text text-transparent">
                10 Phases
              </span>
              {' '}to Rust Mastery
            </h2>
            <p className="text-zinc-400 max-w-2xl mx-auto">
              From basic control flow to unsafe system programming, each phase introduces new Rust concepts.
            </p>
          </div>

          <div className="phase-grid">
            {allPhases.map((phase, index) => {
              const hasAlgorithms = phase.algorithms.length > 0;
              const firstAlgorithm = phase.algorithms[0];

              return (
                <div
                  key={phase.id}
                  className={`phase-card ${!hasAlgorithms ? 'opacity-60' : ''}`}
                  style={{ animationDelay: `${index * 50}ms` }}
                >
                  {/* Header */}
                  <div className="flex items-start justify-between mb-4">
                    <div>
                      <div className="text-xs font-semibold text-indigo-400 uppercase tracking-wider mb-1">
                        Phase {phase.id}
                      </div>
                      <h3 className="text-lg font-bold text-white leading-tight">
                        {phase.name}
                      </h3>
                    </div>
                    <div className="flex items-center justify-center w-10 h-10 rounded-xl bg-linear-to-br from-indigo-500/20 to-purple-500/20 border border-indigo-500/30 text-indigo-400 font-mono text-sm font-bold">
                      {phase.algorithms.length || '—'}
                    </div>
                  </div>

                  {/* Description */}
                  <p className="text-zinc-400 text-sm mb-3 line-clamp-2">
                    {phase.description}
                  </p>

                  {/* Focus */}
                  <div className="flex items-start gap-2 text-xs text-zinc-500 mb-4">
                    <Layers className="w-3 h-3 mt-0.5 shrink-0" />
                    <span className="line-clamp-2">{phase.focus}</span>
                  </div>

                  {/* Progress */}
                  <div className="progress-bar mb-4">
                    <div
                      className="progress-bar-fill"
                      style={{ width: hasAlgorithms ? '100%' : '0%' }}
                    />
                  </div>

                  {/* Action */}
                  {hasAlgorithms && firstAlgorithm ? (
                    <Link
                      href={`/algorithms/${phase.slug}/${firstAlgorithm.id}`}
                      className="inline-flex items-center gap-2 text-sm font-medium text-indigo-400 hover:text-indigo-300 transition-colors group"
                    >
                      Start Phase
                      <ArrowRight className="w-4 h-4 group-hover:translate-x-1 transition-transform" />
                    </Link>
                  ) : (
                    <span className="text-sm text-zinc-600">Coming soon</span>
                  )}
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-16 md:py-24">
        <div className="container">
          <div className="relative overflow-hidden rounded-2xl bg-linear-to-br from-indigo-600/20 to-purple-600/20 border border-indigo-500/30 p-8 md:p-12 text-center">
            <div className="absolute inset-0 bg-[radial-gradient(circle_at_30%_50%,rgba(99,102,241,0.2),transparent_50%)]" />
            <div className="relative z-10">
              <Trophy className="w-12 h-12 text-indigo-400 mx-auto mb-4" />
              <h2 className="text-2xl md:text-3xl font-bold mb-4">
                Ready to Master Rust?
              </h2>
              <p className="text-zinc-400 max-w-xl mx-auto mb-6">
                Start your journey from zero to Rust expert with hands-on algorithm practice.
              </p>
              <Link
                href={`/algorithms/${allPhases[0]?.slug}/${allPhases[0]?.algorithms[0]?.id || ''}`}
                className="btn btn-primary"
              >
                Begin Your Journey
                <ArrowRight className="w-4 h-4" />
              </Link>
            </div>
          </div>
        </div>
      </section>

      {/* Footer */}
      <footer className="py-8 border-t border-zinc-800/50">
        <div className="container">
          <div className="flex flex-col md:flex-row items-center justify-between gap-4 text-sm text-zinc-500">
            <div className="flex items-center gap-2">
              <BookOpen className="w-4 h-4" />
              <span>Rustonomicon of Algorithms</span>
            </div>
            <div>
              Built with ❤️ for Rust learners
            </div>
          </div>
        </div>
      </footer>
    </div>
  );
}
