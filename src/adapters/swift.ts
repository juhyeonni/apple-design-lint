import type { Arg, Range } from '../scan.ts';
import { Source } from '../scan.ts';
import type { Located, Subject } from '../types.ts';
import { fontWeight } from '../values.ts';

interface Closure extends Range {
  label?: string;
}

interface Call {
  name: string;
  args: Arg[];
  closures: Closure[];
}

const COLOR_MODIFIERS = new Set(['foregroundColor', 'foregroundStyle', 'background', 'tint', 'accentColor', 'fill', 'stroke', 'border', 'listRowBackground']);
const RAW_COLOR = /\b(?:UI|NS)?Color\(\s*(?:\.\w+\s*,\s*)?(?:(?:red|hue|white)\s*:\s*[\d.]|hex\s*:?\s*["\d])/;
const LABEL_VIEWS = /\b(Text|Label)\s*\(|\baccessibilityLabel\s*\(/;
const NEUTRAL_VIEWS = new Set(['Image', 'HStack', 'VStack', 'ZStack', 'Circle', 'Capsule', 'Rectangle', 'RoundedRectangle', 'Color', 'Font', 'Spacer']);

export function swiftSubjects(text: string): Subject[] {
  const src = new Source(text, ['"""', '"']);
  return [...src.mask.matchAll(/(?<![\w.])[A-Za-z_]\w*/g)].flatMap((m) => {
    const calls = readChain(src, m.index, m[0]);
    return calls.length > 1 || m[0] === 'Button' ? [chainSubject(src, calls, m.index)] : [];
  });
}

/** Reads `Base(args) { closure }.modifier(args)...` from the name at `start`. */
function readChain(src: Source, start: number, base: string): Call[] {
  const calls: Call[] = [];
  let i = start;
  for (let name: string | undefined = base; name; ) {
    i += name.length;
    const call: Call = { name, args: [], closures: [] };
    calls.push(call);
    if (src.mask[i] === '(') {
      call.args = src.args(i);
      i = src.close(i) + 1;
    }
    for (let m; (m = /^[ \t]*(?:([a-z]\w*)[ \t]*:[ \t]*)?\{/.exec(src.mask.slice(i, i + 80))); ) {
      const open = i + m[0].length - 1;
      const end = src.close(open);
      call.closures.push({ label: m[1], start: open + 1, end });
      i = end + 1;
    }
    const next: RegExpExecArray | null = /^\s*\??\.(?=[A-Za-z_])/.exec(src.mask.slice(i, i + 400));
    if (next) i += next[0].length;
    name = next ? /^\w+/.exec(src.mask.slice(i, i + 80))?.[0] : undefined;
  }
  return calls;
}

function chainSubject(src: Source, [base, ...modifiers]: Call[], start: number): Subject {
  const s: Subject = {};
  for (const { name, args } of modifiers) {
    const arg = args[0];
    if (!arg) continue;
    const at = <T>(value: T): Located<T> => ({ value, line: src.line(arg.start) });
    if (name === 'font' && base!.name !== 'Image') readFont(s, src, arg);
    if (name === 'fontWeight') s.fontWeight ??= weight(arg.text, src.line(arg.start));
    if (name === 'foregroundColor' || name === 'foregroundStyle') s.color ??= at(color(arg.text) ?? '');
    if (name === 'background') s.background ??= at(color(arg.text) ?? '');
    if (name === 'dynamicTypeSize' && blocksLargeText(arg.text)) {
      (s.scaling ??= []).push(at({ actual: `dynamicTypeSize(${arg.text})`, severity: 'error' }));
    }
    const raw = COLOR_MODIFIERS.has(name) ? RAW_COLOR.exec(arg.text) : null;
    if (raw) {
      const offset = arg.start + raw.index;
      const end = src.close(src.mask.indexOf('(', offset)) + 1;
      (s.rawColors ??= []).push({ value: src.text.slice(offset, end), line: src.line(offset) });
    }
  }
  if (base!.name === 'Button') readButton(s, src, base!, modifiers, start);
  return s;
}

function readFont(s: Subject, src: Source, arg: Arg): void {
  const size = /\b(size|fixedSize)\s*:\s*(\d+(?:\.\d+)?)\s*(?=[,)])/.exec(arg.text);
  if (size) {
    const line = src.line(arg.start + size.index);
    s.fontSize ??= { value: Number(size[2]), line };
    if (size[1] === 'fixedSize' || /\bsystem\s*\(/.test(arg.text)) {
      (s.scaling ??= []).push({ value: { actual: `A fixed size of ${size[2]}`, severity: 'warning' }, line });
    }
  }
  const w = /\bweight\s*[:(]\s*(?:Font\.Weight)?(\.\w+)/.exec(arg.text);
  if (w) s.fontWeight ??= weight(w[1]!, src.line(arg.start + w.index));
}

function weight(text: string, line: number): Located<number> | undefined {
  const value = fontWeight(/\.(\w+)$/.exec(text)?.[1] ?? '');
  return value === undefined ? undefined : { value, line };
}

function blocksLargeText(text: string): boolean {
  const upper = text.includes('...') ? text.split('...')[1]!.trim() : text;
  return /\.\w+$/.test(upper) && !/accessibility\d$/.test(upper);
}

function color(text: string): string | undefined {
  const named = /^(?:Color)?\.(white|black)$/.exec(text)?.[1];
  if (named) return named;
  const hex = /^Color\(\s*hex\s*:\s*(?:"#?|0x)([0-9a-fA-F]{6})"?\s*\)$/.exec(text)?.[1];
  if (hex) return `#${hex}`;
  const rgb = /^Color\(\s*(?:\.sRGB\s*,\s*)?red\s*:\s*([\d.]+)\s*,\s*green\s*:\s*([\d.]+)\s*,\s*blue\s*:\s*([\d.]+)\s*\)$/.exec(text);
  return rgb ? `rgb(${rgb.slice(1).map((n) => Math.round(Number(n) * 255)).join(' ')})` : undefined;
}

function readButton(s: Subject, src: Source, button: Call, modifiers: Call[], start: number): void {
  const named = (name: string) => button.args.find((a) => a.name === name);
  const label: Range | undefined = button.closures.find((c) => c.label === 'label') ?? named('label')
    ?? (named('action') ? button.closures[0] : undefined);
  const has = (name: string) => modifiers.some((m) => m.name === name);

  if (label && !has('accessibilityLabel') && isIconOnly(src.code(label))) {
    s.unlabeledIconButton = { value: 'Button', line: src.line(start) };
  }

  const style = modifiers.find((m) => m.name === 'buttonStyle')?.args[0]?.text ?? '.plain';
  if (!/plain|borderless/.test(style) || (label && /\.padding\b/.test(src.code(label)))) return;
  s.interactive = true;
  const inner = label ? [...src.code(label).matchAll(/\.frame\(/g)].map((m) => src.args(label.start + m.index + m[0].length - 1)) : [];
  const frames = inner.length ? inner : modifiers.filter((m) => m.name === 'frame').map((m) => m.args);
  s.width = largestSide(src, frames, 'width');
  s.height = largestSide(src, frames, 'height');
}

function largestSide(src: Source, frames: Arg[][], side: string): Located<number> | undefined {
  const wanted = new RegExp(`^(min)?${side}$`, 'i');
  const sizes = frames.flat().filter((a) => a.name && wanted.test(a.name));
  if (!sizes.some((a) => a.name === side) || sizes.some((a) => !/^[\d.]+$/.test(a.text))) return undefined;
  return sizes.map((a) => ({ value: Number(a.text), line: src.line(a.start) })).sort((a, b) => b.value - a.value)[0];
}

function isIconOnly(code: string): boolean {
  if (!/\bImage\s*\(/.test(code) || LABEL_VIEWS.test(code)) return false;
  return [...code.matchAll(/(?<![\w.])([A-Z]\w*)/g)].every((m) => NEUTRAL_VIEWS.has(m[1]!));
}
