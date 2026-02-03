'use client';

import { motion } from 'framer-motion';
import { ExternalLink, Sparkles, Code2 } from 'lucide-react';
import { Prism as SyntaxHighlighter } from 'react-syntax-highlighter';
import { vscDarkPlus } from 'react-syntax-highlighter/dist/esm/styles/prism';

interface RustFeatureCardProps {
  feature: string;
  description: string;
  codeExample?: string;
  docLink?: string;
}

export function RustFeatureCard({
  feature,
  description,
  codeExample,
  docLink,
}: RustFeatureCardProps) {
  const searchQuery = encodeURIComponent(`rust ${feature}`);
  const defaultDocLink = `https://doc.rust-lang.org/std/?search=${searchQuery}`;

  return (
    <motion.div
      className="glass-card overflow-hidden"
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3 }}
    >
      {/* Header */}
      <div className="p-6 border-b border-zinc-800/50">
        <div className="flex items-start justify-between gap-4">
          <div className="flex items-start gap-4">
            <div className="p-3 rounded-xl bg-linear-to-br from-orange-500/20 to-amber-500/20 border border-orange-500/30">
              <Sparkles className="w-6 h-6 text-orange-400" />
            </div>
            <div>
              <h3 className="text-xl font-bold text-white mb-1">
                {feature}
              </h3>
              <div className="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-orange-500/10 border border-orange-500/20">
                <span className="text-xs font-medium text-orange-400">Rust Feature</span>
              </div>
            </div>
          </div>
          <a
            href={docLink || defaultDocLink}
            target="_blank"
            rel="noopener noreferrer"
            className="p-2 rounded-lg hover:bg-zinc-800/50 transition-colors text-zinc-400 hover:text-white"
            title="View Documentation"
          >
            <ExternalLink className="w-5 h-5" />
          </a>
        </div>
      </div>

      {/* Description */}
      <div className="p-6">
        <p className="text-zinc-300 leading-relaxed">{description}</p>
      </div>

      {/* Code Example */}
      {codeExample && (
        <div className="border-t border-zinc-800/50">
          <div className="flex items-center gap-2 px-6 py-3 bg-zinc-900/50">
            <Code2 className="w-4 h-4 text-zinc-500" />
            <span className="text-sm font-medium text-zinc-400">Example Code</span>
          </div>
          <div className="p-4 bg-zinc-900/30 overflow-x-auto">
            <SyntaxHighlighter
              language="rust"
              style={vscDarkPlus}
              customStyle={{
                background: 'transparent',
                margin: 0,
                padding: 0,
                fontSize: '0.8125rem',
                lineHeight: '1.6',
              }}
            >
              {codeExample.trim()}
            </SyntaxHighlighter>
          </div>
        </div>
      )}

      {/* Learn More */}
      <div className="p-4 border-t border-zinc-800/50 bg-zinc-900/30">
        <a
          href={docLink || defaultDocLink}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-flex items-center gap-2 text-sm font-medium text-indigo-400 hover:text-indigo-300 transition-colors group"
        >
          Learn more about {feature}
          <ExternalLink className="w-4 h-4 group-hover:translate-x-0.5 group-hover:-translate-y-0.5 transition-transform" />
        </a>
      </div>
    </motion.div>
  );
}
