#!/usr/bin/env node
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { CONFIG_FILE, loadConfig } from './config.ts';
import { lint } from './lint.ts';
import type { Report } from './types.ts';

const USAGE = `Usage: apple-design-lint [options] <file or folder>...

  --format <text|json>  output format (default: text)
  --profile <touch|desktop>
                        which sizes to hold the code to (default: touch)
  --config <file>       config file (default: ${CONFIG_FILE} in this folder)
  --help                show this text

Exit codes: 0 no errors, 1 errors found, 2 wrong use`;

function text({ findings, skipped, filesChecked }: Report): string {
  const errors = findings.filter((f) => f.severity === 'error').length;
  return [
    ...findings.map((f) => `${f.file}:${f.line}  ${f.severity}  ${f.rule}\n  ${f.message}\n  ${f.source}`),
    ...skipped.map((s) => `${s.file}  skipped: ${s.reason}`),
    `${filesChecked} files checked, ${errors} errors, ${findings.length - errors} warnings, ${skipped.length} skipped`,
  ].join('\n');
}

function main(): number {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      format: { type: 'string', default: 'text' },
      profile: { type: 'string' },
      config: { type: 'string' },
      help: { type: 'boolean' },
    },
  });
  if (values.help) {
    console.log(USAGE);
    return 0;
  }
  if (!positionals.length) throw new Error('Name at least one file or folder.');
  if (values.format !== 'text' && values.format !== 'json') throw new Error(`Unknown format: ${values.format}`);
  const cwd = process.cwd();
  const paths = positionals.map((p) => resolve(cwd, p));
  const missing = paths.find((p) => !existsSync(p));
  if (missing) throw new Error(`No such file or folder: ${missing}`);

  const report = lint(paths, cwd, loadConfig(cwd, values.config, values.profile));
  console.log(values.format === 'json' ? JSON.stringify(report, null, 2) : text(report));
  return report.findings.some((f) => f.severity === 'error') ? 1 : 0;
}

try {
  process.exitCode = main();
} catch (e) {
  console.error(`${(e as Error).message}\n\n${USAGE}`);
  process.exitCode = 2;
}
