/** Whether the content of a control tells people what it does. `unknown` means the source cannot say. */
export type Content = 'labeled' | 'icon' | 'unknown' | 'empty';

export function combine(parts: Content[]): Content {
  for (const c of ['labeled', 'unknown', 'icon'] as const) if (parts.includes(c)) return c;
  return 'empty';
}
