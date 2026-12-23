import type { Arg } from '../scan.ts';
import { Source } from '../scan.ts';
import type { Located, Subject } from '../types.ts';
import { fontWeight } from '../values.ts';

const COLOR_ARG = /^(color|\w+Color)$/;
const RAW_COLOR = /\bColor\(\s*0x[0-9a-fA-F]+\s*\)|\bColor\.from(?:ARGB|RGBO)\([^()]*\)|\bColors\.(?!transparent\b)\w+/;
const THEME = /(Theme|ThemeData|Scheme)$/;
const TAPPABLE = /^(?:const\s+)?(\w*Button|InkWell|GestureDetector)(?:\.\w+)?\(/;
const BOX = /^(SizedBox|Container)$/;
const SCALING = /\bTextScaler\.noScaling\b|\btextScaleFactor\s*:\s*[\d.]+|\bTextScaler\.linear\(\s*[\d.]+\s*\)|\bmaxScaleFactor\s*:\s*[\d.]+/g;

export function dartSubjects(text: string): Subject[] {
  const src = new Source(text, ["'''", '"""', "'", '"']);
  const calls = [...src.mask.matchAll(/\b([A-Z]\w*|copyWith)(?:\.(\w+))?\(/g)].map((m) => {
    const open = m.index + m[0].length - 1;
    return { name: m[1]!, member: m[2], start: m.index, end: src.close(open), args: src.args(open) };
  });
  const labels = calls.filter((c) => c.name === 'Semantics' || c.name === 'Tooltip');
  const subjects = calls.map(({ name, member, start, args }) => {
    const s = callSubject(src, name, member, args);
    const labeled = labels.some((l) => l.start < start && start < l.end);
    if (!labeled && /^(IconButton|FloatingActionButton)$/.test(name) && isIconOnly(args)) {
      s.unlabeledIconButton = { value: name, line: src.line(start) };
    }
    return s;
  });
  return [...subjects, scalingSubject(src)];
}

function callSubject(src: Source, name: string, member: string | undefined, args: Arg[]): Subject {
  const s: Subject = {};
  const arg = (key: string) => args.find((a) => a.name === key);
  const at = <T>(a: Arg | undefined, value: T | undefined): Located<T> | undefined =>
    a && value !== undefined ? { value, line: src.line(a.start) } : undefined;
  const number = (key: string) => at(arg(key), literal(arg(key)?.text));

  if (name.endsWith('TextStyle') || name === 'copyWith') {
    s.fontSize = number('fontSize');
    s.fontWeight = at(arg('fontWeight'), weight(arg('fontWeight')?.text));
    s.color = at(arg('color'), color(arg('color')?.text));
    s.background = at(arg('backgroundColor'), color(arg('backgroundColor')?.text));
  }
  if (member === 'styleFrom') {
    s.interactive = true;
    s.color = at(arg('foregroundColor'), color(arg('foregroundColor')?.text));
    s.background = at(arg('backgroundColor'), color(arg('backgroundColor')?.text));
    const [fixed, minimum] = [size(arg('fixedSize')?.text), size(arg('minimumSize')?.text)];
    s.width = at(arg('fixedSize'), fixed?.[0]);
    s.height = at(arg('fixedSize'), fixed?.[1]);
    s.minWidth = at(arg('minimumSize'), minimum?.[0]);
    s.minHeight = at(arg('minimumSize'), minimum?.[1]);
  }
  if (BOX.test(name) && TAPPABLE.test(arg('child')?.text ?? '')) {
    s.interactive = true;
    s.width = number('width');
    s.height = number('height');
  }
  if (!THEME.test(name)) {
    for (const a of args.filter((x) => x.name && COLOR_ARG.test(x.name))) {
      const raw = RAW_COLOR.exec(src.code(a));
      if (raw) (s.rawColors ??= []).push({ value: raw[0], line: src.line(a.start + raw.index) });
    }
  }
  return s;
}

function scalingSubject(src: Source): Subject {
  const found = [...src.mask.matchAll(SCALING)].filter((m) => Number(/[\d.]+/.exec(m[0].replace('TextScaler.', ''))?.[0] ?? 0) < 2);
  return { scaling: found.map((m) => ({ value: { actual: m[0], severity: 'error' }, line: src.line(m.index) })) };
}

function isIconOnly(args: Arg[]): boolean {
  if (args.some((a) => a.name === 'tooltip')) return false;
  const content = args.find((a) => a.name === 'icon' || a.name === 'child')?.text ?? '';
  return /^(const\s+)?Icon\(/.test(content) && !content.includes('semanticLabel');
}

function literal(text = ''): number | undefined {
  return /^\d+(\.\d+)?$/.test(text) ? Number(text) : undefined;
}

function weight(text = ''): number | undefined {
  return fontWeight(/^FontWeight\.w?(\w+)$/.exec(text)?.[1] ?? '');
}

function size(text = ''): [number, number] | undefined {
  const m = /^(?:const\s+)?Size\(\s*([\d.]+)\s*,\s*([\d.]+)\s*\)$/.exec(text) ?? /^(?:const\s+)?Size\.square\(\s*(([\d.]+))\s*\)$/.exec(text);
  return m ? [Number(m[1]), Number(m[2])] : undefined;
}

function color(text = ''): string | undefined {
  const hex = /^(?:const\s+)?Color\(\s*0x[fF]{2}([0-9a-fA-F]{6})\s*\)$/.exec(text)?.[1];
  return hex ? `#${hex}` : /^Colors\.(white|black)$/.exec(text)?.[1];
}
