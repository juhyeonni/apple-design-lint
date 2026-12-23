import type { Profile } from './profiles.ts';
import type { Finding, RuleId, Severity, Subject } from './types.ts';

const HIG = 'https://developer.apple.com/design/human-interface-guidelines/';

export const SOURCES: Partial<Record<RuleId, string>> = {
  'min-font-size': `${HIG}typography#Ensuring-legibility`,
  'type-scale': `${HIG}typography#Specifications`,
};

export type RawFinding = Omit<Finding, 'file' | 'source'>;

const pt = (n: number) => `${Number(n.toFixed(2))}pt`;

function finding(rule: RuleId, severity: Severity, line: number, actual: string, expected: string, message: string): RawFinding {
  return { rule, severity, line, actual, expected, message };
}

function fontSize({ fontSize }: Subject, p: Profile): RawFinding[] {
  if (!fontSize) return [];
  const { value, line } = fontSize;
  if (value < p.textMin) {
    return [finding('min-font-size', 'error', line, pt(value), `at least ${pt(p.textMin)}`,
      `Text is ${pt(value)}; the minimum is ${pt(p.textMin)}.`)];
  }
  if (value >= Math.max(...p.textScale) || p.textScale.includes(value)) return [];
  const nearest = p.textScale.reduce((a, b) => (Math.abs(b - value) < Math.abs(a - value) ? b : a));
  return [finding('type-scale', 'warning', line, pt(value), `one of ${p.textScale.join(', ')}pt`,
    `Text is ${pt(value)}, which is not a text style size; the nearest is ${pt(nearest)}.`)];
}

const CHECKS = [fontSize];

export function check(subject: Subject, profile: Profile): RawFinding[] {
  return CHECKS.flatMap((c) => c(subject, profile));
}
