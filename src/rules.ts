import type { Profile } from './profiles.ts';
import type { Finding, Located, RuleId, Severity, Subject } from './types.ts';
import { contrastRatio, opaqueColor } from './values.ts';

const HIG = 'https://developer.apple.com/design/human-interface-guidelines/';

export const SOURCES: Record<RuleId, string> = {
  'min-font-size': `${HIG}typography#Ensuring-legibility`,
  'thin-font-weight': `${HIG}typography#Ensuring-legibility`,
  'type-scale': `${HIG}typography#Specifications`,
  contrast: `${HIG}accessibility#Vision`,
  'touch-target': `${HIG}accessibility#Mobility`,
  'icon-button-label': `${HIG}voiceover#Descriptions`,
  'hardcoded-color': `${HIG}color#System-colors`,
  'text-scaling-disabled': `${HIG}typography#Supporting-Dynamic-Type`,
};

export type RawFinding = Omit<Finding, 'file' | 'source'>;

const REGULAR = 400;
const BOLD = 700;
const LARGE_TEXT = 18;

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
  const nearest = p.textScale.reduce((a, b) => (Math.abs(b - value) <= Math.abs(a - value) ? b : a));
  return [finding('type-scale', 'warning', line, pt(value), `one of ${p.textScale.join(', ')}pt`,
    `Text is ${pt(value)}, which is not a text style size; the nearest is ${pt(nearest)}.`)];
}

function thinWeight({ fontWeight }: Subject): RawFinding[] {
  if (!fontWeight || fontWeight.value >= REGULAR) return [];
  return [finding('thin-font-weight', 'warning', fontWeight.line, `${fontWeight.value}`, `at least ${REGULAR}`,
    `Font weight is ${fontWeight.value}; use ${REGULAR} (Regular) or heavier.`)];
}

function contrast({ color, background, fontSize, fontWeight }: Subject): RawFinding[] {
  const [text, back] = [color && opaqueColor(color.value), background && opaqueColor(background.value)];
  if (!color || !background || !text || !back) return [];
  const large = (fontSize?.value ?? 0) >= LARGE_TEXT || (fontWeight?.value ?? 0) >= BOLD;
  const minimum = large ? 3 : 4.5;
  const ratio = contrastRatio(text, back);
  if (ratio >= minimum) return [];
  const actual = `${(Math.floor(ratio * 100) / 100).toFixed(2)}:1`;
  return [finding('contrast', 'error', color.line, actual, `at least ${minimum}:1`,
    `${color.value} on ${background.value} has a contrast of ${actual}; ${large ? 'large or bold' : 'this'} text needs ${minimum}:1.`)];
}

function touchTarget(s: Subject, p: Profile): RawFinding[] {
  if (!s.interactive) return [];
  const sides = [largest(s.width, s.minWidth), largest(s.height, s.minHeight)].filter((v) => v !== undefined);
  const small = sides.sort((a, b) => a.value - b.value)[0];
  if (!small || small.value >= p.controlDefault) return [];
  const error = small.value < p.controlMin;
  const limit = error ? p.controlMin : p.controlDefault;
  return [finding('touch-target', error ? 'error' : 'warning', small.line, pt(small.value), `at least ${pt(limit)}`,
    `This control is ${pt(small.value)} on its shorter side; the ${error ? 'minimum' : 'default'} is ${pt(limit)}.`)];
}

/** A minimum alone does not fix the size: the content may be larger. */
function largest(size?: Located<number>, minimum?: Located<number>): Located<number> | undefined {
  return size && minimum && minimum.value > size.value ? minimum : size;
}

function iconButton({ unlabeledIconButton: b }: Subject): RawFinding[] {
  if (!b) return [];
  return [finding('icon-button-label', 'error', b.line, 'no label', 'an accessibility label',
    `${b.value} shows only an icon and has no label for screen readers.`)];
}

function hardcodedColor({ rawColors = [] }: Subject): RawFinding[] {
  return rawColors.map(({ value, line }) => finding('hardcoded-color', 'warning', line, value, 'a color token',
    `${value} is written in place; use a color token so it adapts to dark mode and increased contrast.`));
}

function textScaling({ scaling = [] }: Subject): RawFinding[] {
  return scaling.map(({ value: { actual, severity }, line }) => finding('text-scaling-disabled', severity, line, actual, 'text that can grow to 200%',
    `${actual} keeps text from growing with the reader's text size setting.`));
}

const CHECKS = [fontSize, thinWeight, contrast, touchTarget, iconButton, hardcodedColor, textScaling];

export function check(subject: Subject, profile: Profile): RawFinding[] {
  return CHECKS.flatMap((c) => c(subject, profile));
}
