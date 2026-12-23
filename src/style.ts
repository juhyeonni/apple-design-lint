import type { Subject } from './types.ts';
import { cssLength, fontWeight, rawColor } from './values.ts';

const COLOR_PROP = /^(color|fill|stroke|tint-color|background|background-color|outline|outline-color|caret-color|accent-color|text-decoration-color|border(-[a-z]+)*)$/;

const SIZE_PROPS = { width: 'width', height: 'height', 'min-width': 'minWidth', 'min-height': 'minHeight' } as const;

/** Reads one CSS-like declaration into the subject. A later declaration replaces an earlier one. */
export function applyDeclaration(s: Subject, prop: string, value: string, line: number): void {
  const at = <T>(v: T | undefined) => (v === undefined ? undefined : { value: v, line });

  if (prop === 'font-size') s.fontSize = at(cssLength(value));
  if (prop === 'font-weight') s.fontWeight = at(fontWeight(value));
  if (prop === 'font') {
    const m = /^(?:(.*?)\s+)?(\d*\.?\d+(?:px|rem))(?:\s*\/|\s)/i.exec(value);
    s.fontSize = at(m ? cssLength(m[2]!) : undefined);
    s.fontWeight = at(m?.[1]?.split(/\s+/).map(fontWeight).find((w) => w !== undefined));
  }
  if (prop === 'color') s.color = at(value);
  if (prop === 'background' || prop === 'background-color') s.background = at(value);
  if (Object.hasOwn(SIZE_PROPS, prop)) s[SIZE_PROPS[prop as keyof typeof SIZE_PROPS]] = at(cssLength(value));
  if (/^(-webkit-|-moz-)?text-size-adjust$/.test(prop) && value === 'none') {
    (s.scaling ??= []).push({ value: { actual: `${prop}: none`, severity: 'error' }, line });
  }
  const raw = COLOR_PROP.test(prop) ? rawColor(value) : undefined;
  if (raw) (s.rawColors ??= []).push({ value: raw, line });
}

export function applyViewport(s: Subject, content: string, line: number): void {
  const maximum = /maximum-scale\s*=\s*([\d.]+)/i.exec(content);
  const blocked = /user-scalable\s*=\s*(no|0)\b/i.exec(content)?.[0] ?? (maximum && Number(maximum[1]) < 2 ? maximum[0] : undefined);
  if (blocked) (s.scaling ??= []).push({ value: { actual: blocked, severity: 'error' }, line });
}

export function mergeSubjects(...subjects: Subject[]): Subject {
  const merged: Subject = Object.assign({}, ...subjects);
  merged.rawColors = subjects.flatMap((s) => s.rawColors ?? []);
  merged.scaling = subjects.flatMap((s) => s.scaling ?? []);
  return merged;
}
