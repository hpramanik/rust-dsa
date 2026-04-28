import { NextRequest, NextResponse } from 'next/server';
import { execFile, exec } from 'child_process';
import { promisify } from 'util';
import { mkdtemp, writeFile, rm } from 'fs/promises';
import { join } from 'path';
import { tmpdir } from 'os';
import { randomUUID } from 'crypto';

const execFileAsync = promisify(execFile);
const execAsync = promisify(exec);

// ─── Security blocklist ──────────────────────────────────────────────────────
// Patterns that could allow filesystem access, process spawning, or network use.
const DANGEROUS_PATTERNS: RegExp[] = [
  /std\s*::\s*process\s*::\s*Command/,
  /std\s*::\s*fs/,
  /std\s*::\s*net/,
  /std\s*::\s*os/,
  /include_str\s*!/,
  /include_bytes\s*!/,
  /std\s*::\s*env/,
  /extern\s+crate/,      // prevent loading arbitrary crates
  /#\s*!\s*\[.*feature/,  // nightly feature flags
];

const MAX_CODE_SIZE = 16 * 1024; // 16 KB
const COMPILE_TIMEOUT_MS = 20_000; // 20 s for compilation
const RUN_TIMEOUT_S = 5;           // 5 s for execution

// Path to rustc — adjust if your PATH differs in the server context
const RUSTC_PATH =
  process.env.RUSTC_PATH ||
  '/home/hspx/.cargo/bin/rustc';

function sanitizeCode(code: string): { ok: boolean; reason?: string } {
  if (code.length > MAX_CODE_SIZE) {
    return { ok: false, reason: 'Code exceeds maximum allowed size (16 KB).' };
  }

  for (const pattern of DANGEROUS_PATTERNS) {
    if (pattern.test(code)) {
      return {
        ok: false,
        reason: `Blocked: use of restricted API pattern \`${pattern.source}\`.`,
      };
    }
  }

  // Must have a fn main
  if (!/fn\s+main\s*\(/.test(code)) {
    return { ok: false, reason: 'Code must contain a `fn main()` entry point.' };
  }

  return { ok: true };
}

export async function POST(req: NextRequest) {
  let tmpDir: string | null = null;

  try {
    const body = await req.json();
    const code: string = body?.code ?? '';

    // ── 1. Security check ─────────────────────────────────────────────────
    const check = sanitizeCode(code);
    if (!check.ok) {
      return NextResponse.json(
        { error: check.reason, blocked: true },
        { status: 400 }
      );
    }

    // ── 2. Write to temp dir ──────────────────────────────────────────────
    tmpDir = await mkdtemp(join(tmpdir(), `rust-pg-${randomUUID()}-`));
    const srcFile = join(tmpDir, 'main.rs');
    const binFile = join(tmpDir, 'main');
    await writeFile(srcFile, code, 'utf8');

    // ── 3. Compile ────────────────────────────────────────────────────────
    const compileStart = Date.now();
    let compileStderr = '';
    let compilationError = false;

    try {
      // ulimit: 30s CPU time (no -v since rustc/LLVM needs large virtual address space)
      const { stderr } = await execAsync(
        `ulimit -t 30 && "${RUSTC_PATH}" "${srcFile}" -o "${binFile}" --edition 2021 2>&1`,
        {
          timeout: COMPILE_TIMEOUT_MS,
          shell: '/bin/bash',
        }
      );
      compileStderr = stderr ?? '';
    } catch (err: unknown) {
      const error = err as { stdout?: string; stderr?: string; killed?: boolean; code?: number };
      compilationError = true;
      compileStderr = (error.stdout ?? '') + (error.stderr ?? '');

      return NextResponse.json({
        stdout: '',
        stderr: compileStderr.trim(),
        compilationError: true,
        success: false,
        executionTimeMs: Date.now() - compileStart,
      });
    }

    // ── 4. Run ────────────────────────────────────────────────────────────
    const runStart = Date.now();
    let stdout = '';
    let stderr = '';
    let timedOut = false;

    try {
      const result = await execFileAsync(
        'timeout',
        [String(RUN_TIMEOUT_S), binFile],
        {
          timeout: (RUN_TIMEOUT_S + 2) * 1000,
          maxBuffer: 512 * 1024, // 512 KB output cap
        }
      );
      stdout = result.stdout ?? '';
      stderr = result.stderr ?? '';
    } catch (err: unknown) {
      const error = err as { stdout?: string; stderr?: string; killed?: boolean; code?: number };
      stdout = error.stdout ?? '';
      stderr = error.stderr ?? '';
      if (error.killed || error.code === 124) {
        timedOut = true;
        stderr = `Execution timed out after ${RUN_TIMEOUT_S} seconds.`;
      }
    }

    return NextResponse.json({
      stdout,
      stderr: compileStderr + stderr,
      compilationError,
      timedOut,
      success: !compilationError && !timedOut,
      executionTimeMs: Date.now() - runStart,
    });
  } catch (err: unknown) {
    const error = err as Error;
    console.error('[playground/run] Unhandled error:', error);
    return NextResponse.json(
      { error: 'Internal server error', detail: error?.message },
      { status: 500 }
    );
  } finally {
    // ── 5. Always clean up ────────────────────────────────────────────────
    if (tmpDir) {
      rm(tmpDir, { recursive: true, force: true }).catch(() => {});
    }
  }
}
