/** Pattern-level reading of C-like source for languages without a parser here (Swift and Dart). */

export interface Range {
  start: number;
  end: number;
}

export interface Arg extends Range {
  name?: string;
  text: string;
}

export class Source {
  readonly text: string;
  /** The text with comments and string contents blanked out, at the same offsets. */
  readonly mask: string;

  constructor(text: string, quotes: string[]) {
    this.text = text;
    this.mask = maskText(text, quotes);
  }

  line(offset: number): number {
    return this.text.slice(0, offset).split('\n').length;
  }

  slice({ start, end }: Range): string {
    return this.text.slice(start, end);
  }

  code({ start, end }: Range): string {
    return this.mask.slice(start, end);
  }

  /** The offset of the bracket that closes the one at `open`, or the end of the text. */
  close(open: number): number {
    let depth = 0;
    for (let i = open; i < this.mask.length; i++) {
      if ('([{'.includes(this.mask[i]!)) depth++;
      if (')]}'.includes(this.mask[i]!) && --depth === 0) return i;
    }
    return this.mask.length;
  }

  /** The arguments between the bracket at `open` and its partner. */
  args(open: number): Arg[] {
    const end = this.close(open);
    const args: Arg[] = [];
    let start = open + 1;
    for (let i = start; i <= end; i++) {
      if (i < end && '([{'.includes(this.mask[i]!)) i = this.close(i);
      if (i < end && this.mask[i] !== ',') continue;
      const arg = this.arg(start, Math.min(i, end));
      if (arg) args.push(arg);
      start = i + 1;
    }
    return args;
  }

  private arg(from: number, end: number): Arg | undefined {
    const lead = /^\s*(?:([A-Za-z_]\w*)\s*:\s*)?/.exec(this.mask.slice(from, end))!;
    const start = from + lead[0].length;
    return start >= end ? undefined : { name: lead[1], start, end, text: this.text.slice(start, end).trim() };
  }
}

function maskText(text: string, quotes: string[]): string {
  const out = [...Array(text.length).keys()].map((i) => text[i]!);
  const blank = (from: number, to: number) => {
    for (let i = from; i < to; i++) if (out[i] !== '\n') out[i] = ' ';
  };
  const after = (needle: string, from: number) => {
    const i = text.indexOf(needle, from);
    return i < 0 ? text.length : i + needle.length;
  };
  for (let i = 0; i < text.length; ) {
    const start = i;
    const quote = quotes.find((q) => text.startsWith(q, i));
    if (text.startsWith('//', i)) i = after('\n', i);
    else if (text.startsWith('/*', i)) i = after('*/', i);
    else if (quote) {
      i += quote.length;
      while (i < text.length && !text.startsWith(quote, i)) i += text[i] === '\\' ? 2 : 1;
      blank(start + quote.length, Math.min(i, text.length));
      i = Math.min(i + quote.length, text.length);
      continue;
    } else {
      i++;
      continue;
    }
    blank(start, i);
  }
  return out.join('');
}
