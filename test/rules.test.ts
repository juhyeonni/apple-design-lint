import assert from 'node:assert/strict';
import { extname } from 'node:path';
import { test } from 'node:test';
import { lintText } from '../src/lint.ts';
import type { RuleId } from '../src/types.ts';
import { STACKS } from './cases.ts';

const lint = (file: string, code: string) => lintText(code, extname(file), file, { profile: 'touch', rules: {} });
const count = (file: string, code: string, rule: RuleId) => lint(file, code).filter((f) => f.rule === rule).length;

for (const [name, { file, wrap = (c: string) => c, rules }] of Object.entries(STACKS)) {
  for (const [rule, [bad, good]] of Object.entries(rules) as [RuleId, [string, string]][]) {
    test(`${name}: ${rule}`, () => {
      assert.equal(count(file, wrap(bad), rule), 1, `not reported once: ${bad}`);
      assert.equal(count(file, wrap(good), rule), 0, `reported: ${good}`);
    });
  }
}

test('contrast is reported for known colors and silent when the background is unknown', () => {
  const pair = (bg: string) => count('a.css', `.a { color: #aaa; ${bg} }`, 'contrast');
  assert.equal(pair('background: #fff'), 1);
  assert.equal(pair(''), 0);
  assert.equal(pair('background: var(--bg)'), 0);
  assert.equal(pair('background: url(a.png) #fff'), 0);
  assert.equal(pair('background: rgb(255 255 255 / 50%)'), 0);
});

test('contrast asks 3:1 of large or bold text and 4.5:1 of the rest', () => {
  const css = (extra: string) => count('a.css', `.a { color: #808080; background: #fff; ${extra} }`, 'contrast');
  assert.equal(css('font-size: 17px'), 1);
  assert.equal(css('font-size: 20px'), 0);
  assert.equal(css('font-weight: bold'), 0);
});

test('a control under the minimum is an error, one under the default a warning', () => {
  const severity = (h: number) => lint('a.css', `button { height: ${h}px }`).map((f) => f.severity);
  assert.deepEqual(severity(27), ['error']);
  assert.deepEqual(severity(28), ['warning']);
  assert.deepEqual(severity(44), []);
});

test('a small part of a button, a checkbox and a minimum height are not touch targets', () => {
  assert.equal(count('a.css', 'button { height: 20px }', 'touch-target'), 1);
  for (const css of ['.button-icon { height: 16px }', '.btn::before { height: 2px }', 'input[type="checkbox"] { height: 16px }', 'button { min-height: 20px }', 'button { height: 20px; min-height: 44px }']) {
    assert.equal(count('a.css', css, 'touch-target'), 0, css);
  }
});

test('an icon button is only reported when nothing could label it', () => {
  const jsx = (code: string) => count('a.tsx', `import { X } from 'lucide-react'; const A = () => ${code};`, 'icon-button-label');
  assert.equal(jsx('<button><X /></button>'), 1);
  assert.equal(jsx('<button aria-label=""><X /></button>'), 1);
  assert.equal(jsx('<button><img src="a.png" alt="" /></button>'), 1);
  assert.equal(jsx('<button><img src="a.png" alt="Close" /></button>'), 0);
  assert.equal(jsx('<button><X /> Close</button>'), 0);
  assert.equal(jsx('<button><X /><span className="sr-only">Close</span></button>'), 0);
  assert.equal(jsx('<button>{children}</button>'), 0);
  assert.equal(jsx('<button {...props}><X /></button>'), 0);
  assert.equal(jsx('<button><X /><Tooltip /></button>'), 0);
});

test('lines are right inside an HTML style block', () => {
  const [f] = lint('a.html', '<html>\n<style>\n.a {\n  font-size: 9px;\n}\n</style>\n</html>');
  assert.equal(f?.line, 4);
});

test('a style kept in a constant is read once, where it is written', () => {
  const found = lint('a.tsx', 'const s = {\n  fontSize: 9,\n};\nconst A = () => <><p style={s}>x</p><p style={s}>y</p></>;');
  assert.deepEqual(found.map((f) => [f.rule, f.line]), [['min-font-size', 2]]);
});

test('react-native: a scaling cap under 200% is reported, and 0 means no cap', () => {
  const rn = (n: number) => count('a.tsx', `const A = () => <Text maxFontSizeMultiplier={${n}}>x</Text>;`, 'text-scaling-disabled');
  assert.equal(rn(1.2), 1);
  assert.equal(rn(0), 0);
});

test('react-native: a pressable style function is read', () => {
  const code = 'const A = () => <Pressable style={({ pressed }) => [{ height: 20 }, pressed && { opacity: 0.5 }]}><Text>Go</Text></Pressable>;';
  assert.equal(count('a.tsx', code, 'touch-target'), 1);
});

const swift = (code: string, rule: RuleId) => count('A.swift', code, rule);
const dart = (code: string, rule: RuleId) => count('a.dart', code, rule);

test('swiftui: a fixed system size is a warning because it does not follow the text size setting', () => {
  const found = lint('A.swift', 'Text("x").font(.system(size: 17))');
  assert.deepEqual(found.map((f) => [f.rule, f.severity]), [['text-scaling-disabled', 'warning']]);
});

test('swiftui: symbols are not text, and comments and strings are not code', () => {
  assert.deepEqual(lint('A.swift', 'Image(systemName: "star").font(.system(size: 9))'), []);
  assert.deepEqual(lint('A.swift', '// Text("x").font(.system(size: 9))\n/* .font(.system(size: 9)) */\nlet s = ".font(.system(size: 9))"'), []);
});

test('swiftui: a labeled button, a padded label and a larger frame are left alone', () => {
  assert.equal(swift('Button { } label: { Image(systemName: "x") }', 'icon-button-label'), 1);
  assert.equal(swift('Button("Add", systemImage: "plus") { add() }', 'icon-button-label'), 0);
  assert.equal(swift('Button { } label: { Label("Add", systemImage: "plus") }', 'icon-button-label'), 0);
  assert.equal(swift('Button { } label: { CustomIcon() }', 'icon-button-label'), 0);
  assert.equal(swift('Button { } label: { Image(systemName: "x").accessibilityLabel("Close") }', 'icon-button-label'), 0);
  assert.equal(swift('Button { } label: { Text("x").frame(height: 20) }', 'touch-target'), 1);
  assert.equal(swift('Button { } label: { Text("x").frame(height: 20).padding(12) }', 'touch-target'), 0);
  assert.equal(swift('Button { } label: { Icon().frame(width: 20, height: 20).frame(width: 44, height: 44) }', 'touch-target'), 0);
});

test('swiftui: a lower text size limit is fine, an upper limit below the accessibility sizes is not', () => {
  assert.equal(swift('A().dynamicTypeSize(...DynamicTypeSize.xLarge)', 'text-scaling-disabled'), 1);
  assert.equal(swift('A().dynamicTypeSize(.small ... .xxLarge)', 'text-scaling-disabled'), 1);
  assert.equal(swift('A().dynamicTypeSize(DynamicTypeSize.large...)', 'text-scaling-disabled'), 0);
});

test('flutter: button styles, theme colors and labeled icons', () => {
  assert.equal(dart('final s = ElevatedButton.styleFrom(minimumSize: Size(64, 24));', 'touch-target'), 0);
  assert.equal(dart('final s = ElevatedButton.styleFrom(fixedSize: const Size(64, 24));', 'touch-target'), 1);
  assert.equal(dart('final s = ElevatedButton.styleFrom(foregroundColor: Colors.white, backgroundColor: Color(0xFFFFCC00));', 'contrast'), 1);
  assert.equal(dart('final c = ColorScheme.light(primary: Color(0xFF336699));', 'hardcoded-color'), 0);
  assert.equal(dart("IconButton(icon: Icon(Icons.add, semanticLabel: 'Add'), onPressed: f)", 'icon-button-label'), 0);
  assert.equal(dart('IconButton(icon: Icon(Icons.add), onPressed: f)', 'icon-button-label'), 1);
  assert.deepEqual(lint('a.dart', "// TextStyle(fontSize: 9)\nfinal s = 'TextStyle(fontSize: 9)';"), []);
});

test('swift and dart: the reported line is the line of the value', () => {
  assert.equal(lint('A.swift', 'Text("x")\n  .bold()\n  .fontWeight(.thin)')[0]?.line, 3);
  assert.equal(lint('a.dart', 'TextStyle(\n  height: 1,\n  fontSize: 9,\n)')[0]?.line, 3);
});
