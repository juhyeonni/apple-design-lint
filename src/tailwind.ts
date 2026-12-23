import { applyDeclaration } from './style.ts';
import type { Subject } from './types.ts';

const TEXT: Record<string, number> = {
  xs: 12, sm: 14, base: 16, lg: 18, xl: 20, '2xl': 24, '3xl': 30, '4xl': 36, '5xl': 48, '6xl': 60, '7xl': 72, '8xl': 96, '9xl': 128,
};
const SPACING = 4;

const PROPS: Record<string, string[]> = {
  h: ['height'], w: ['width'], size: ['width', 'height'], 'min-h': ['min-height'], 'min-w': ['min-width'],
  text: ['color'], bg: ['background-color'], border: ['border-color'], fill: ['fill'], stroke: ['stroke'],
};

/** Reads Tailwind's default classes. Classes with a variant such as `md:` are not read. */
export function applyClasses(s: Subject, classes: string, line: number): void {
  for (const name of classes.split(/\s+/)) {
    const set = (prop: string, value: string) => applyDeclaration(s, prop, value, line);
    const weight = /^font-(thin|extralight|light|normal|medium|semibold|bold|extrabold|black)$/.exec(name);
    if (weight) set('font-weight', weight[1]!);

    const m = /^(text|bg|border|fill|stroke|h|w|size|min-h|min-w)-(?:\[([^\]]+)\]|([\w.]+))$/.exec(name);
    if (!m) continue;
    const [, kind, arbitrary, key] = m as unknown as [string, string, string | undefined, string | undefined];
    const props = PROPS[kind]!;
    if (arbitrary !== undefined) {
      const isTextSize = kind === 'text' && /^[\d.]/.test(arbitrary);
      for (const p of isTextSize ? ['font-size'] : props) set(p, arbitrary.replaceAll('_', ' '));
    } else if (kind === 'text' && Object.hasOwn(TEXT, key!)) {
      set('font-size', `${TEXT[key!]}px`);
    } else if (key === 'white' || key === 'black') {
      if (kind === 'text') s.color = { value: key, line };
      if (kind === 'bg') s.background = { value: key, line };
    } else if (/^\d+(\.\d+)?$/.test(key!) && props[0]!.match(/width|height/)) {
      for (const p of props) set(p, `${Number(key) * SPACING}px`);
    } else if (kind === 'bg') {
      s.background = undefined;
    }
  }
}
