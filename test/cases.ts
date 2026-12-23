import type { RuleId } from '../src/types.ts';

/** For each stack and rule: code that breaks the rule, and the same code corrected. */
export interface Stack {
  file: string;
  wrap?: (code: string) => string;
  rules: Partial<Record<RuleId, [bad: string, good: string]>>;
}

const body = (code: string) => `<!doctype html><html lang="en"><head><title>t</title></head><body>${code}</body></html>`;
const component = (code: string) => `export const A = () => (${code});`;

export const STACKS: Record<string, Stack> = {
  css: {
    file: 'a.css',
    rules: {
      'min-font-size': ['.a { font-size: 0.6rem }', '.a { font-size: 0.6875rem }'],
      'thin-font-weight': ['.a { font-weight: 200 }', '.a { font-weight: 400 }'],
      'type-scale': ['.a { font: 500 14px/1.4 system-ui }', '.a { font: 500 15px/1.4 system-ui }'],
      contrast: ['.a { color: #999; background: #fff }', '.a { color: #595959; background: #fff }'],
      'touch-target': ['.icon-button { width: 24px; height: 24px }', '.icon-button { width: 44px; height: 44px }'],
      'hardcoded-color': ['.a { border: 1px solid rgb(0 0 0 / 20%) }', ':root { --line: #ccc } .a { border: 1px solid var(--line, #ccc) }'],
      'text-scaling-disabled': ['html { -webkit-text-size-adjust: none }', 'html { -webkit-text-size-adjust: 100% }'],
    },
  },
  scss: {
    file: 'a.scss',
    rules: {
      'min-font-size': ['.a { &__note { font-size: 9px } }', '.a { &__note { font-size: 11px } }'],
      'hardcoded-color': ['.a { &:hover { color: #123456 } }', '$ink: #123456; .a { &:hover { color: $ink } }'],
    },
  },
  html: {
    file: 'a.html',
    wrap: body,
    rules: {
      'min-font-size': ['<p style="font-size: 9px">x</p>', '<p style="font-size: 13px">x</p>'],
      'thin-font-weight': ['<style>p { font-weight: 300 }</style>', '<style>p { font-weight: 400 }</style>'],
      'type-scale': ['<p class="text-[19px]">x</p>', '<p class="text-[20px]">x</p>'],
      contrast: ['<p style="color: #aaa; background-color: white">x</p>', '<p style="color: #333; background-color: white">x</p>'],
      'touch-target': ['<button style="height: 20px">Save</button>', '<button style="height: 44px">Save</button>'],
      'icon-button-label': ['<button><svg></svg></button>', '<button aria-label="Close"><svg></svg></button>'],
      'hardcoded-color': ['<p style="color: #333">x</p>', '<p style="color: var(--label)">x</p>'],
      'text-scaling-disabled': [
        '<meta name="viewport" content="width=device-width, user-scalable=no">',
        '<meta name="viewport" content="width=device-width, initial-scale=1">',
      ],
    },
  },
  tsx: {
    file: 'a.tsx',
    wrap: component,
    rules: {
      'min-font-size': ['<p style={{ fontSize: 9 }}>x</p>', '<p style={{ fontSize: 13 }}>x</p>'],
      'thin-font-weight': ['<p style={{ fontWeight: 300 }}>x</p>', '<p style={{ fontWeight: 400 }}>x</p>'],
      'type-scale': ["<p style={{ fontSize: '19px' }}>x</p>", "<p style={{ fontSize: '20px' }}>x</p>"],
      contrast: ["<p style={{ color: '#aaa', background: '#fff' }}>x</p>", "<p style={{ color: '#333', background: '#fff' }}>x</p>"],
      'touch-target': ['<button style={{ height: 20 }}>Save</button>', '<button style={{ height: 44 }}>Save</button>'],
      'icon-button-label': ['<button><TrashIcon /></button>', '<button aria-label="Delete"><TrashIcon /></button>'],
      'hardcoded-color': ["<p style={{ color: '#333' }}>x</p>", "<p style={{ color: 'var(--label)' }}>x</p>"],
      'text-scaling-disabled': [
        '<meta name="viewport" content="maximum-scale=1" />',
        '<meta name="viewport" content="maximum-scale=5" />',
      ],
    },
  },
  tailwind: {
    file: 'a.tsx',
    wrap: component,
    rules: {
      'min-font-size': ['<p className="text-[10px]">x</p>', '<p className="text-xs">x</p>'],
      'thin-font-weight': ['<p className="font-light">x</p>', '<p className="font-normal">x</p>'],
      'type-scale': ["<p className={cn('text-sm', extra)}>x</p>", "<p className={cn('text-base', extra)}>x</p>"],
      contrast: ['<p className="text-white bg-[#ffcc00]">x</p>', '<p className="text-black bg-[#ffcc00]">x</p>'],
      'touch-target': ['<button className="size-6">Go</button>', '<button className="size-11">Go</button>'],
      'hardcoded-color': ['<p className="text-[#333]">x</p>', '<p className="text-label">x</p>'],
    },
  },
  'react-native': {
    file: 'a.tsx',
    wrap: (code) => `import { Pressable, StyleSheet, Text } from 'react-native';\n${code}`,
    rules: {
      'min-font-size': ['const s = StyleSheet.create({ a: { fontSize: 9 } });', 'const s = StyleSheet.create({ a: { fontSize: 13 } });'],
      'thin-font-weight': ["const s = StyleSheet.create({ a: { fontWeight: '200' } });", "const s = StyleSheet.create({ a: { fontWeight: '400' } });"],
      'type-scale': ['const s = StyleSheet.create({ a: { fontSize: 14 } });', 'const s = StyleSheet.create({ a: { fontSize: 15 } });'],
      contrast: [
        "const s = StyleSheet.create({ a: { color: '#aaa' } }); const A = () => <Text style={[s.a, { backgroundColor: '#fff' }]}>x</Text>;",
        "const s = StyleSheet.create({ a: { color: '#333' } }); const A = () => <Text style={[s.a, { backgroundColor: '#fff' }]}>x</Text>;",
      ],
      'touch-target': [
        'const s = StyleSheet.create({ a: { height: 24 } }); const A = () => <Pressable style={s.a}><Text>Go</Text></Pressable>;',
        'const s = StyleSheet.create({ a: { height: 24 } }); const A = () => <Pressable hitSlop={12} style={s.a}><Text>Go</Text></Pressable>;',
      ],
      'icon-button-label': [
        'const A = () => <Pressable><Ionicons name="trash" /></Pressable>;',
        'const A = () => <Pressable accessibilityLabel="Delete"><Ionicons name="trash" /></Pressable>;',
      ],
      'hardcoded-color': [
        'const A = () => <Ionicons name="trash" color="#ff0000" />;',
        "const A = () => <Ionicons name=\"trash\" color={PlatformColor('systemRed')} />;",
      ],
      'text-scaling-disabled': [
        'const A = () => <Text allowFontScaling={false}>x</Text>;',
        'const A = () => <Text maxFontSizeMultiplier={2}>x</Text>;',
      ],
    },
  },
  swiftui: {
    file: 'A.swift',
    wrap: (code) => `struct A: View {\n  var body: some View {\n${code}\n  }\n}`,
    rules: {
      'min-font-size': ['Text("x").font(.system(size: 9))', 'Text("x").font(.caption2)'],
      'thin-font-weight': ['Text("x").fontWeight(.light)', 'Text("x").fontWeight(.medium)'],
      'type-scale': ['Text("x").font(.custom("Inter", size: 14, relativeTo: .body))', 'Text("x").font(.custom("Inter", size: 15, relativeTo: .body))'],
      contrast: [
        'Text("x")\n  .foregroundStyle(Color(red: 0.7, green: 0.7, blue: 0.7))\n  .background(Color.white)',
        'Text("x")\n  .foregroundStyle(Color(red: 0.2, green: 0.2, blue: 0.2))\n  .background(Color.white)',
      ],
      'touch-target': [
        'Button { go() } label: { Text("Go").frame(width: 24, height: 24) }',
        'Button { go() } label: { Text("Go").frame(width: 44, height: 44) }',
      ],
      'icon-button-label': [
        'Button(action: remove) { Image(systemName: "trash") }',
        'Button(action: remove) { Image(systemName: "trash") }.accessibilityLabel("Delete")',
      ],
      'hardcoded-color': ['Text("x").foregroundColor(Color(hex: "#336699"))', 'Text("x").foregroundStyle(.secondary)'],
      'text-scaling-disabled': ['VStack { }.dynamicTypeSize(.large)', 'VStack { }.dynamicTypeSize(...DynamicTypeSize.accessibility3)'],
    },
  },
  flutter: {
    file: 'a.dart',
    wrap: (code) => `Widget build(BuildContext context) {\n  return ${code};\n}`,
    rules: {
      'min-font-size': ["Text('x', style: TextStyle(fontSize: 9))", "Text('x', style: TextStyle(fontSize: 13))"],
      'thin-font-weight': ["Text('x', style: TextStyle(fontWeight: FontWeight.w300))", "Text('x', style: TextStyle(fontWeight: FontWeight.w400))"],
      'type-scale': ["Text('x', style: const TextStyle(fontSize: 14.0))", "Text('x', style: const TextStyle(fontSize: 15.0))"],
      contrast: [
        "Text('x', style: TextStyle(color: Color(0xFFAAAAAA), backgroundColor: Colors.white))",
        "Text('x', style: TextStyle(color: Color(0xFF333333), backgroundColor: Colors.white))",
      ],
      'touch-target': [
        "SizedBox(width: 24, height: 24, child: IconButton(tooltip: 'Go', icon: Icon(Icons.add), onPressed: go))",
        "SizedBox(width: 48, height: 48, child: IconButton(tooltip: 'Go', icon: Icon(Icons.add), onPressed: go))",
      ],
      'icon-button-label': [
        'IconButton(icon: Icon(Icons.delete), onPressed: remove)',
        "IconButton(icon: Icon(Icons.delete), tooltip: 'Delete', onPressed: remove)",
      ],
      'hardcoded-color': ['Container(color: const Color(0xFF336699))', 'Container(color: Theme.of(context).colorScheme.primary)'],
      'text-scaling-disabled': [
        'MediaQuery(data: data.copyWith(textScaler: TextScaler.noScaling), child: child)',
        'MediaQuery(data: data.copyWith(textScaler: scaler), child: child)',
      ],
    },
  },
};
