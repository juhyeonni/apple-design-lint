import postcss, { type Declaration, type Rule } from 'postcss';
import scss from 'postcss-scss';
import type { Subject } from '../types.ts';
import { cssLength } from '../values.ts';

export function cssSubjects(text: string, syntax: 'css' | 'scss' = 'css'): Subject[] {
  const root = syntax === 'scss' ? scss.parse(text) : postcss.parse(text);
  const subjects: Subject[] = [];
  root.walkRules((rule: Rule) => {
    const decls = rule.nodes.filter((n): n is Declaration => n.type === 'decl');
    subjects.push(declarationsSubject(decls));
  });
  return subjects;
}

export function declarationsSubject(decls: Declaration[]): Subject {
  const s: Subject = {};
  for (const d of decls) {
    const line = d.source?.start?.line ?? 1;
    if (d.prop.toLowerCase() === 'font-size') {
      const value = cssLength(d.value);
      s.fontSize = value === undefined ? undefined : { value, line };
    }
  }
  return s;
}
