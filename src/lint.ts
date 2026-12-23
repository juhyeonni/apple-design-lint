import { readdirSync, readFileSync, statSync } from 'node:fs';
import { basename, extname, join, relative } from 'node:path';
import { cssSubjects } from './adapters/css.ts';
import { dartSubjects } from './adapters/dart.ts';
import { htmlSubjects } from './adapters/html.ts';
import { jsxSubjects } from './adapters/jsx.ts';
import { swiftSubjects } from './adapters/swift.ts';
import type { Config } from './config.ts';
import { PROFILES } from './profiles.ts';
import { check, SOURCES } from './rules.ts';
import type { Finding, Report, Subject } from './types.ts';

type Adapter = (text: string) => Subject[];

const ADAPTERS: Record<string, Adapter> = {
  '.css': (t) => cssSubjects(t),
  '.scss': (t) => cssSubjects(t, 'scss'),
  '.html': htmlSubjects,
  '.htm': htmlSubjects,
  '.jsx': (t) => jsxSubjects(t),
  '.tsx': (t) => jsxSubjects(t),
  '.js': (t) => jsxSubjects(t),
  '.mjs': (t) => jsxSubjects(t),
  '.swift': swiftSubjects,
  '.dart': dartSubjects,
  '.ts': (t) => jsxSubjects(t, false),
};

/** UI source types without an adapter. Other files hold no design and are passed over when a folder is walked. */
const UNSUPPORTED_UI = new Set(['.vue', '.svelte', '.astro', '.less', '.sass', '.kt', '.xml', '.xib', '.storyboard']);

const IGNORED_DIRS = new Set(['node_modules', 'dist', 'build', 'coverage', 'Pods', 'DerivedData', 'Carthage']);

function walk(path: string): string[] {
  if (!statSync(path).isDirectory()) return [path];
  return readdirSync(path, { withFileTypes: true })
    .sort((a, b) => a.name.localeCompare(b.name))
    .flatMap((entry) => {
      const child = join(path, entry.name);
      if (entry.isDirectory()) return entry.name.startsWith('.') || IGNORED_DIRS.has(entry.name) ? [] : walk(child);
      const ext = extname(entry.name);
      return entry.isFile() && !entry.name.endsWith('.d.ts') && (ext in ADAPTERS || UNSUPPORTED_UI.has(ext)) ? [child] : [];
    });
}

export function lint(paths: string[], cwd: string, config: Config): Report {
  const report: Report = { filesChecked: 0, findings: [], skipped: [] };
  const files = new Set(paths.flatMap((p) => walk(p)));
  for (const path of files) {
    const file = relative(cwd, path) || basename(path);
    const ext = extname(path);
    if (!(ext in ADAPTERS)) {
      report.skipped.push({ file, reason: `${ext || 'these'} files are not supported` });
      continue;
    }
    try {
      report.findings.push(...lintText(readFileSync(path, 'utf8'), ext, file, config));
      report.filesChecked++;
    } catch (e) {
      report.skipped.push({ file, reason: `could not be parsed: ${(e as Error).message.split('\n')[0]}` });
    }
  }
  return report;
}

export function lintText(text: string, ext: string, file: string, { profile, rules }: Config): Finding[] {
  const seen = new Set<string>();
  return ADAPTERS[ext]!(text)
    .flatMap((s) => check(s, PROFILES[profile]))
    .flatMap((f) => {
      const severity = rules[f.rule] ?? f.severity;
      return severity === 'off' ? [] : [{ ...f, severity, file, source: SOURCES[f.rule]! }];
    })
    .filter((f) => {
      const key = `${f.rule}:${f.line}:${f.message}`;
      return !seen.has(key) && seen.add(key);
    })
    .sort((a, b) => a.line - b.line);
}
