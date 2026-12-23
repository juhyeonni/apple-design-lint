import { parse } from '@babel/parser';
import type * as t from '@babel/types';
import { combine, type Content } from '../label.ts';
import { applyDeclaration, applyViewport, mergeSubjects } from '../style.ts';
import { applyClasses } from '../tailwind.ts';
import type { Subject } from '../types.ts';
import { isButton, isControl } from './html.ts';

const LABEL_ATTRIBUTES = ['aria-label', 'aria-labelledby', 'title', 'alt', 'accessibilityLabel'];
const ICON_NAME = /^(svg|img|i|Image|Ionicons|MaterialIcons|MaterialCommunityIcons|Feather|AntDesign|Entypo|SymbolView)$|^(Icon|FontAwesome)|Icon$/;
const ICON_MODULE = /icon|lucide/i;
const PLAIN_CONTAINER = /^[a-z][a-z0-9]*$|^(View|Text|Fragment|React\.Fragment)$/;

interface Scope {
  objects: Map<string, t.ObjectExpression>;
  sheets: Map<string, Map<string, t.ObjectExpression>>;
  icons: Set<string>;
}

export function jsxSubjects(text: string, jsx = true): Subject[] {
  const ast = parse(text, { sourceType: 'module', plugins: jsx ? ['jsx', 'typescript'] : ['typescript'] });
  const nodes = allNodes(ast.program);
  const scope = readScope(nodes);
  const sheetStyles = [...scope.sheets.values()].flatMap((sheet) => [...sheet.values()]).map(objectSubject);
  const elements = nodes.filter((n): n is t.JSXElement => n.type === 'JSXElement');
  return [...sheetStyles, ...elements.flatMap((el) => elementSubjects(el, scope))];
}

function allNodes(root: t.Node): t.Node[] {
  const found: t.Node[] = [];
  const visit = (value: unknown) => {
    if (Array.isArray(value)) return value.forEach(visit);
    if (typeof value !== 'object' || value === null || typeof (value as t.Node).type !== 'string') return;
    found.push(value as t.Node);
    for (const [key, child] of Object.entries(value)) if (key !== 'loc' && !key.endsWith('Comments')) visit(child);
  };
  visit(root);
  return found;
}

function readScope(nodes: t.Node[]): Scope {
  const scope: Scope = { objects: new Map(), sheets: new Map(), icons: new Set() };
  for (const n of nodes) {
    if (n.type === 'ImportDeclaration' && ICON_MODULE.test(n.source.value)) {
      n.specifiers.forEach((s) => scope.icons.add(s.local.name));
    }
    if (n.type !== 'VariableDeclarator' || n.id.type !== 'Identifier' || !n.init) continue;
    const init = unwrap(n.init);
    if (init.type === 'ObjectExpression') scope.objects.set(n.id.name, init);
    const sheet = init.type === 'CallExpression' && isStyleSheetCreate(init) ? init.arguments[0] : undefined;
    if (sheet?.type === 'ObjectExpression') scope.sheets.set(n.id.name, new Map(entries(sheet).flatMap(([key, value]) => {
      const v = unwrap(value);
      return v.type === 'ObjectExpression' ? [[key, v] as const] : [];
    })));
  }
  return scope;
}

function isStyleSheetCreate({ callee }: t.CallExpression): boolean {
  return callee.type === 'MemberExpression' && callee.object.type === 'Identifier' && callee.object.name === 'StyleSheet'
    && callee.property.type === 'Identifier' && callee.property.name === 'create';
}

function unwrap(node: t.Node): t.Node {
  return node.type === 'TSAsExpression' || node.type === 'TSSatisfiesExpression' || node.type === 'ParenthesizedExpression'
    ? unwrap(node.expression)
    : node;
}

function entries(object: t.ObjectExpression): [string, t.Node][] {
  return object.properties.flatMap((p): [string, t.Node][] => {
    if (p.type !== 'ObjectProperty' || p.computed) return [];
    const key = p.key.type === 'Identifier' ? p.key.name : p.key.type === 'StringLiteral' ? p.key.value : undefined;
    return key === undefined ? [] : [[key, p.value]];
  });
}

const line = (n: t.Node) => n.loc?.start.line ?? 1;

const UNITLESS = new Set(['font-weight']);

function objectSubject(object: t.ObjectExpression): Subject {
  const s: Subject = {};
  for (const [key, node] of entries(object)) {
    const prop = key.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
    const value = unwrap(node);
    const text = value.type === 'NumericLiteral' ? `${value.value}${UNITLESS.has(prop) ? '' : 'px'}` : staticString(value);
    applyDeclaration(s, prop, text ?? '', line(node));
  }
  return s;
}

function staticString(node: t.Node): string | undefined {
  if (node.type === 'StringLiteral') return node.value;
  if (node.type === 'TemplateLiteral' && !node.expressions.length) return node.quasis[0]?.value.cooked ?? undefined;
  return undefined;
}

/** The style an expression always applies. Parts that depend on a condition are left out. */
function styleSubject(node: t.Node, scope: Scope): Subject {
  const n = unwrap(node);
  if (n.type === 'ObjectExpression') return objectSubject(n);
  if (n.type === 'Identifier' && scope.objects.has(n.name)) return objectSubject(scope.objects.get(n.name)!);
  if (n.type === 'MemberExpression' && n.object.type === 'Identifier' && n.property.type === 'Identifier') {
    const object = scope.sheets.get(n.object.name)?.get(n.property.name);
    if (object) return objectSubject(object);
  }
  if (n.type === 'ArrowFunctionExpression') return styleSubject(n.body, scope);
  if (n.type === 'ArrayExpression') return mergeSubjects(...n.elements.map((e) => (e ? styleSubject(e, scope) : {})));
  if (n.type === 'LogicalExpression' || n.type === 'ConditionalExpression') return {};
  return { color: undefined, background: undefined };
}

function elementSubjects(el: t.JSXElement, scope: Scope): Subject[] {
  const { openingElement: open } = el;
  const name = elementName(open.name);
  const attributes = new Map<string, t.JSXAttribute>();
  for (const a of open.attributes) if (a.type === 'JSXAttribute' && a.name.type === 'JSXIdentifier') attributes.set(a.name.name, a);
  const attr = (key: string) => attributes.get(key);
  const text = (key: string) => attributeString(attr(key));

  const parts: Subject[] = [];
  const classes = attr('className') ?? attr('class');
  const classText = attributeString(classes);
  const classPart: Subject = {};
  if (classes && classText !== undefined) applyClasses(classPart, classText, line(classes));
  parts.push(classPart);
  const style = attr('style')?.value;
  if (style?.type === 'JSXExpressionContainer') parts.push(styleSubject(style.expression, scope));
  const s = mergeSubjects(...parts);

  const role = text('role') ?? text('accessibilityRole');
  s.interactive = isControl(name, role, text('type')) || /^(Pressable|Touchable\w+|TextInput|Button|IconButton)$/.test(name);
  if (attr('hitSlop')) s.interactive = false;

  for (const key of ['color', 'tintColor']) {
    const color = attr(key);
    if (color) applyDeclaration(s, 'tint-color', text(key) ?? '', line(color));
  }
  if (name === 'meta' && text('name') === 'viewport') applyViewport(s, text('content') ?? '', line(open));

  applyFontScaling(s, attr('allowFontScaling'), attr('maxFontSizeMultiplier'));

  const button = isButton(name, role) || /^(Pressable|Touchable\w+|Button|IconButton)$/.test(name);
  const spread = open.attributes.some((a) => a.type === 'JSXSpreadAttribute');
  if (button && !spread && !isLabeled(open) && combine(el.children.map((c) => content(c, scope))) === 'icon') {
    s.unlabeledIconButton = { value: `<${name}>`, line: line(open) };
  }
  return [s, ...(classText === undefined && classes ? conditionalClasses(classes) : [])];
}

function applyFontScaling(s: Subject, allow?: t.JSXAttribute, cap?: t.JSXAttribute): void {
  const literal = (a?: t.JSXAttribute) => (a?.value?.type === 'JSXExpressionContainer' ? a.value.expression : undefined);
  const [allowed, limit] = [literal(allow), literal(cap)];
  if (allow && allowed?.type === 'BooleanLiteral' && !allowed.value) {
    (s.scaling ??= []).push({ value: { actual: 'allowFontScaling={false}', severity: 'error' }, line: line(allow) });
  }
  if (cap && limit?.type === 'NumericLiteral' && limit.value > 0 && limit.value < 2) {
    (s.scaling ??= []).push({ value: { actual: `maxFontSizeMultiplier={${limit.value}}`, severity: 'error' }, line: line(cap) });
  }
}

/** Strings inside an expression such as cn('a', on && 'b') may not apply together, so each is read alone. */
function conditionalClasses(classes: t.JSXAttribute): Subject[] {
  return allNodes(classes).flatMap((n) => {
    const text = n.type === 'StringLiteral' ? n.value : n.type === 'TemplateElement' ? n.value.raw : undefined;
    if (text === undefined) return [];
    const s: Subject = {};
    applyClasses(s, text, line(n));
    return [s];
  });
}

function elementName(n: t.JSXOpeningElement['name']): string {
  if (n.type === 'JSXIdentifier') return n.name;
  if (n.type === 'JSXMemberExpression') return `${elementName(n.object)}.${n.property.name}`;
  return `${n.namespace.name}:${n.name.name}`;
}

function attributeString(a: t.JSXAttribute | undefined): string | undefined {
  if (a?.value?.type === 'StringLiteral') return a.value.value;
  return a?.value?.type === 'JSXExpressionContainer' ? staticString(a.value.expression) : undefined;
}

function isLabeled(open: t.JSXOpeningElement): boolean {
  return open.attributes.some((a) => a.type === 'JSXAttribute' && a.name.type === 'JSXIdentifier'
    && LABEL_ATTRIBUTES.includes(a.name.name) && attributeString(a)?.trim() !== '');
}

function content(node: t.JSXElement['children'][number], scope: Scope): Content {
  if (node.type === 'JSXText') return node.value.trim() ? 'labeled' : 'empty';
  if (node.type === 'JSXExpressionContainer') {
    if (node.expression.type === 'JSXEmptyExpression') return 'empty';
    return staticString(node.expression)?.trim() ? 'labeled' : 'unknown';
  }
  if (node.type === 'JSXFragment') return combine(node.children.map((c) => content(c, scope)));
  if (node.type !== 'JSXElement') return 'unknown';
  if (isLabeled(node.openingElement)) return 'labeled';
  const name = elementName(node.openingElement.name);
  if (ICON_NAME.test(name) || scope.icons.has(name)) {
    const titled = node.children.some((c) => c.type === 'JSXElement' && elementName(c.openingElement.name) === 'title');
    return titled ? 'labeled' : 'icon';
  }
  return PLAIN_CONTAINER.test(name) ? combine(node.children.map((c) => content(c, scope))) : 'unknown';
}
