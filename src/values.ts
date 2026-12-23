const ROOT_FONT_SIZE = 16;

const WEIGHTS: Record<string, number> = {
  ultralight: 100, extralight: 200, thin: 100, light: 300, normal: 400, regular: 400,
  medium: 500, semibold: 600, bold: 700, extrabold: 800, heavy: 800, black: 900,
};

const NAMED_COLORS: Record<string, string> = {
  white: '#fff', black: '#000', red: '#f00', green: '#008000', blue: '#00f', yellow: '#ff0', orange: '#ffa500',
  purple: '#800080', pink: '#ffc0cb', gray: '#808080', grey: '#808080', silver: '#c0c0c0', navy: '#000080',
  teal: '#008080', cyan: '#0ff', magenta: '#f0f', lime: '#0f0', maroon: '#800000', olive: '#808000', brown: '#a52a2a',
  gold: '#ffd700', indigo: '#4b0082', violet: '#ee82ee', tomato: '#ff6347', crimson: '#dc143c',
};

/** A length in px, or undefined when the source does not fix one. */
export function cssLength(value: string): number | undefined {
  const m = /^(\d*\.?\d+)(px|rem)$/i.exec(value.trim());
  if (!m) return undefined;
  return Number(m[1]) * (m[2]!.toLowerCase() === 'rem' ? ROOT_FONT_SIZE : 1);
}

export function fontWeight(value: string): number | undefined {
  const v = value.trim().toLowerCase();
  return /^\d{3}$/.test(v) ? Number(v) : WEIGHTS[v];
}

type Rgb = [number, number, number];

/** An opaque sRGB color, or undefined when it is not one or cannot be known. */
export function opaqueColor(value: string): Rgb | undefined {
  const v = value.trim().toLowerCase();
  const text = Object.hasOwn(NAMED_COLORS, v) ? NAMED_COLORS[v]! : v;
  const hex = /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/.exec(text)?.[1];
  if (hex) {
    const full = hex.length < 6 ? [...hex].map((c) => c + c).join('') : hex;
    if (full.length === 8 && !full.endsWith('ff')) return undefined;
    return [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16)) as Rgb;
  }
  const fn = /^(rgb|hsl)a?\(([^()]+)\)$/.exec(text);
  if (!fn) return undefined;
  const parts = fn[2]!.split(/[\s,/]+/).filter(Boolean);
  const alpha = parts[3];
  if (alpha !== undefined && alpha !== '1' && alpha !== '100%') return undefined;
  const nums = parts.slice(0, 3).map(parseFloat);
  if (nums.length < 3 || nums.some(Number.isNaN)) return undefined;
  if (fn[1] === 'hsl') return hslToRgb(nums as Rgb);
  return nums.map((n, i) => (parts[i]!.endsWith('%') ? n * 2.55 : n)) as Rgb;
}

function hslToRgb([h, s, l]: Rgb): Rgb {
  const light = l / 100;
  const a = (s / 100) * Math.min(light, 1 - light);
  const channel = (n: number) => {
    const k = (n + h / 30) % 12;
    return 255 * (light - a * Math.max(-1, Math.min(k - 3, 9 - k, 1)));
  };
  return [channel(0), channel(8), channel(4)];
}

export function contrastRatio(a: Rgb, b: Rgb): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

function luminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map((c) => {
    const v = c / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  }) as Rgb;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

const RAW_COLOR = new RegExp(
  `#[0-9a-f]{3,8}\\b|\\b(?:rgb|hsl|hwb|lab|lch|oklab|oklch)a?\\([^()]*\\d[^()]*\\)|(?<![\\w-])(?:${Object.keys(NAMED_COLORS).join('|')})(?![\\w-])`,
  'i',
);

/** The first color written as a value. Colors inside var() or url() do not count. */
export function rawColor(value: string): string | undefined {
  let text = value;
  for (let previous = ''; previous !== text; ) {
    previous = text;
    text = text.replace(/\b(?:var|url)\((?:[^()]|\([^()]*\))*\)/gi, ' ');
  }
  return RAW_COLOR.exec(text)?.[0];
}
