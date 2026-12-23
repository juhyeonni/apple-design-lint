import { type DefaultTreeAdapterTypes, parse } from 'parse5';
import { combine, type Content } from '../label.ts';
import { applyViewport } from '../style.ts';
import { applyClasses } from '../tailwind.ts';
import type { Subject } from '../types.ts';
import { applyStyleText, cssSubjects } from './css.ts';

type Node = DefaultTreeAdapterTypes.ChildNode;
type Element = DefaultTreeAdapterTypes.Element;

export function htmlSubjects(text: string): Subject[] {
  const subjects: Subject[] = [];
  const visit = (node: Node) => {
    if (!('tagName' in node)) return;
    subjects.push(...elementSubjects(node));
    const children = 'content' in node ? (node as DefaultTreeAdapterTypes.Template).content.childNodes : node.childNodes;
    children.forEach(visit);
  };
  (parse(text, { sourceCodeLocationInfo: true }).childNodes as Node[]).forEach(visit);
  return subjects;
}

function elementSubjects(el: Element): Subject[] {
  if (el.tagName === 'style') {
    return el.childNodes.flatMap((n) => ('value' in n ? cssSubjects(n.value, 'css', (n.sourceCodeLocation?.startLine ?? 1) - 1) : []));
  }
  const line = el.sourceCodeLocation?.startLine ?? 1;
  const attr = (name: string) => el.attrs.find((a) => a.name === name)?.value;
  const attrLine = (name: string) => el.sourceCodeLocation?.attrs?.[name]?.startLine ?? line;

  const s: Subject = { interactive: isControl(el.tagName, attr('role'), attr('type')) };
  applyClasses(s, attr('class') ?? '', attrLine('class'));
  applyStyleText(s, attr('style') ?? '', attrLine('style'));
  if (el.tagName === 'meta' && attr('name') === 'viewport') applyViewport(s, attr('content') ?? '', line);
  if (isButton(el.tagName, attr('role')) && !hasLabel(el) && combine(el.childNodes.map(content)) === 'icon') {
    s.unlabeledIconButton = { value: `<${el.tagName}>`, line };
  }
  return [s];
}

export function isControl(tag: string, role?: string, type?: string): boolean {
  if (tag === 'input') return !/^(checkbox|radio|hidden|range)$/.test(type ?? '');
  return ['button', 'select', 'textarea'].includes(tag) || role === 'button';
}

export function isButton(tag: string, role?: string): boolean {
  return tag === 'button' || tag === 'a' || role === 'button';
}

function hasLabel(el: Element): boolean {
  return el.attrs.some((a) => ['aria-label', 'aria-labelledby', 'title', 'alt'].includes(a.name) && a.value.trim() !== '');
}

function content(node: Node): Content {
  if (node.nodeName === '#text') return (node as DefaultTreeAdapterTypes.TextNode).value.trim() ? 'labeled' : 'empty';
  if (!('tagName' in node)) return 'empty';
  if (hasLabel(node)) return 'labeled';
  const inner = combine(node.childNodes.map(content));
  if (node.tagName === 'svg') return node.childNodes.some((n) => n.nodeName === 'title') ? 'labeled' : 'icon';
  if (node.tagName === 'img') return 'icon';
  if (node.tagName === 'i' && inner === 'empty') return 'icon';
  return node.tagName.includes('-') ? 'unknown' : inner;
}
