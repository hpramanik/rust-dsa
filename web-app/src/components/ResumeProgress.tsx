'use client';

import Link from 'next/link';
import { useUserProgress } from '@/hooks/useLocalStorage';
import { ArrowRight, BookOpen, Clock } from 'lucide-react';

export function ResumeProgress() {
  const [progress] = useUserProgress();

  // Don't render if no progress saved or on server
  if (!progress.lastVisitedAlgorithm) {
    return null;
  }

  const { phaseSlug, algorithmId, algorithmNumber, title } = progress.lastVisitedAlgorithm;
  const visitedCount = progress.visitedAlgorithms.length;
  const percentComplete = Math.round((visitedCount / 120) * 100);

  // Format last visited time
  const lastVisited = new Date(progress.lastVisitedAt);
  const timeAgo = getTimeAgo(lastVisited);

  return (
    <div className="glass-card p-6 mb-8 border-l-4 border-indigo-500">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div className="flex-1">
          <div className="flex items-center gap-2 text-sm text-zinc-400 mb-2">
            <Clock className="w-4 h-4" />
            <span>Continue where you left off</span>
            <span className="text-zinc-600">•</span>
            <span>{timeAgo}</span>
          </div>
          <h3 className="text-lg font-semibold text-white mb-1">
            #{algorithmNumber} {title}
          </h3>
          <div className="flex items-center gap-4 text-sm text-zinc-400">
            <div className="flex items-center gap-1">
              <BookOpen className="w-4 h-4" />
              <span>{visitedCount}/120 algorithms explored</span>
            </div>
            <div className="w-32 h-2 bg-zinc-800 rounded-full overflow-hidden">
              <div 
                className="h-full bg-linear-to-r from-indigo-500 to-purple-500 transition-all duration-500"
                style={{ width: `${percentComplete}%` }}
              />
            </div>
            <span className="text-indigo-400 font-medium">{percentComplete}%</span>
          </div>
        </div>
        <Link
          href={`/algorithms/${phaseSlug}/${algorithmId}`}
          className="inline-flex items-center gap-2 px-5 py-3 bg-indigo-600 hover:bg-indigo-500 text-white font-medium rounded-lg transition-colors group"
        >
          Resume Learning
          <ArrowRight className="w-4 h-4 group-hover:translate-x-1 transition-transform" />
        </Link>
      </div>
    </div>
  );
}

function getTimeAgo(date: Date): string {
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / (1000 * 60));
  const diffHours = Math.floor(diffMs / (1000 * 60 * 60));
  const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

  if (diffMins < 1) return 'Just now';
  if (diffMins < 60) return `${diffMins} minute${diffMins === 1 ? '' : 's'} ago`;
  if (diffHours < 24) return `${diffHours} hour${diffHours === 1 ? '' : 's'} ago`;
  if (diffDays < 7) return `${diffDays} day${diffDays === 1 ? '' : 's'} ago`;
  return date.toLocaleDateString();
}
