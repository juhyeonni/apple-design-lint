export type Severity = 'error' | 'warning';

export const RULE_IDS = [
  'min-font-size',
  'thin-font-weight',
  'type-scale',
  'contrast',
  'touch-target',
  'icon-button-label',
  'hardcoded-color',
  'text-scaling-disabled',
] as const;
export type RuleId = (typeof RULE_IDS)[number];

export interface Finding {
  rule: RuleId;
  severity: Severity;
  file: string;
  line: number;
  message: string;
  actual: string;
  expected: string;
  source: string;
}

export interface Located<T> {
  value: T;
  line: number;
}

/** What one style rule or UI element says about itself, in the same terms for every language. Sizes are pt = px = dp. */
export interface Subject {
  fontSize?: Located<number>;
  fontWeight?: Located<number>;
  color?: Located<string>;
  background?: Located<string>;
  width?: Located<number>;
  height?: Located<number>;
  minWidth?: Located<number>;
  minHeight?: Located<number>;
  interactive?: boolean;
  unlabeledIconButton?: Located<string>;
  rawColors?: Located<string>[];
  scaling?: Located<{ actual: string; severity: Severity }>[];
}

export interface Skipped {
  file: string;
  reason: string;
}

export interface Report {
  filesChecked: number;
  findings: Finding[];
  skipped: Skipped[];
}
