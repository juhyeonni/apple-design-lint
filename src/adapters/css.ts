import postcss, { type Declaration, type Rule } from 'postcss';
import scss from 'postcss-scss';
import { applyDeclaration } from '../style.ts';
import type { Subject } from '../types.ts';

const CONTROL_ELEMENT = /^(button|select|textarea)(?![\w-])|^input(?![\w-])(?!.*type=["']?(checkbox|radio|hidden|range))|\[role=["']?button/;
const CONTROL_CLASS = /\.([\w-]*(?:btn|button)[\w-]*)/;
const PART_OF_CONTROL = /(btn|button)[\w-]*[-_](icon|label|text|group|row|bar|container|wrapper|spinner|badge|image)$/;

export function cssSubjects(text: string, syntax: 'css' | 'scss' = 'css', lineOffset = 0): Subject[] {
  const root = syntax === 'scss' ? scss.parse(text) : postcss.parse(text);
  const subjects: Subject[] = [];
  root.walkRules((rule: Rule) => {
    const s: Subject = { interactive: rule.selectors.some(isControl) };
    for (const d of rule.nodes.filter((n): n is Declaration => n.type === 'decl')) {
      applyDeclaration(s, d.prop.toLowerCase(), d.value, (d.source?.start?.line ?? 1) + lineOffset);
    }
    subjects.push(s);
  });
  return subjects;
}

/** Reads the content of a style attribute. */
export function applyStyleText(s: Subject, text: string, line: number): void {
  postcss.parse(text).walkDecls((d) => applyDeclaration(s, d.prop.toLowerCase(), d.value, line));
}

function isControl(selector: string): boolean {
  const target = selector.trim().split(/[\s>+~]+/).at(-1) ?? '';
  if (target.includes('::')) return false;
  const className = CONTROL_CLASS.exec(target)?.[1];
  return CONTROL_ELEMENT.test(target) || (className !== undefined && !PART_OF_CONTROL.test(className));
}
