'use client';

import { useState } from 'react';
import { Prism as SyntaxHighlighter } from 'react-syntax-highlighter';
import { vscDarkPlus } from 'react-syntax-highlighter/dist/esm/styles/prism';
import { Copy, Check } from 'lucide-react';

interface CodeDisplayProps {
  code: string;
  highlightLines?: number[];
  language?: string;
  showLineNumbers?: boolean;
}

export function CodeDisplay({
  code,
  highlightLines = [],
  language = 'rust',
  showLineNumbers = true,
}: CodeDisplayProps) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    await navigator.clipboard.writeText(code);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const customStyle = {
    ...vscDarkPlus,
    'pre[class*="language-"]': {
      ...vscDarkPlus['pre[class*="language-"]'],
      background: 'transparent',
      margin: 0,
      padding: '1rem',
      fontSize: '0.875rem',
      lineHeight: '1.7',
    },
    'code[class*="language-"]': {
      ...vscDarkPlus['code[class*="language-"]'],
      background: 'transparent',
    },
  };

  return (
    <div className="relative group">
      {/* Header */}
      <div className="code-header">
        <div className="flex items-center gap-2">
          <div className="flex gap-1.5">
            <div className="w-3 h-3 rounded-full bg-red-500/80" />
            <div className="w-3 h-3 rounded-full bg-yellow-500/80" />
            <div className="w-3 h-3 rounded-full bg-green-500/80" />
          </div>
          <span className="text-xs text-zinc-500 ml-2 font-mono">{language}</span>
        </div>
        <button
          onClick={handleCopy}
          className="p-2 rounded-lg hover:bg-zinc-700/50 transition-colors text-zinc-400 hover:text-white"
          title={copied ? 'Copied!' : 'Copy code'}
        >
          {copied ? (
            <Check className="w-4 h-4 text-green-400" />
          ) : (
            <Copy className="w-4 h-4" />
          )}
        </button>
      </div>

      {/* Code */}
      <div className="code-content overflow-x-auto">
        <SyntaxHighlighter
          language={language}
          style={customStyle}
          showLineNumbers={showLineNumbers}
          wrapLines
          lineProps={(lineNumber) => {
            const isHighlighted = highlightLines.includes(lineNumber);
            return {
              style: isHighlighted
                ? {
                    background: 'linear-gradient(90deg, rgba(99, 102, 241, 0.15), transparent)',
                    borderLeft: '3px solid #6366f1',
                    marginLeft: '-1rem',
                    paddingLeft: 'calc(1rem - 3px)',
                    marginRight: '-1rem',
                    paddingRight: '1rem',
                    display: 'block',
                  }
                : { display: 'block' },
            };
          }}
          customStyle={{
            background: 'transparent',
            margin: 0,
            padding: 0,
          }}
          lineNumberStyle={{
            minWidth: '2.5em',
            paddingRight: '1em',
            color: '#52525b',
            userSelect: 'none',
          }}
        >
          {code.trim()}
        </SyntaxHighlighter>
      </div>
    </div>
  );
}
