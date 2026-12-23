const ROOT_FONT_SIZE = 16;

/** A length in px, or undefined when the source does not fix one. */
export function cssLength(value: string): number | undefined {
  const m = /^(\d*\.?\d+)(px|rem)$/i.exec(value.trim());
  if (!m) return undefined;
  return Number(m[1]) * (m[2]!.toLowerCase() === 'rem' ? ROOT_FONT_SIZE : 1);
}
