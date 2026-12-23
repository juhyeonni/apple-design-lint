import assert from 'node:assert/strict';
import { test } from 'node:test';
import { project, run } from './helpers.ts';

const BAD = '.note {\n  font-size: 9px;\n}\n';
const GOOD = '.note { font-size: 13px; }';

test('a finding has every field', () => {
  const r = run(project({ 'a.css': BAD }), '--format', 'json', '.');
  const { findings } = JSON.parse(r.out);
  assert.equal(findings.length, 1);
  const f = findings[0];
  assert.equal(f.rule, 'min-font-size');
  assert.equal(f.severity, 'error');
  assert.equal(f.file, 'a.css');
  assert.equal(f.line, 2);
  assert.match(f.message, /9/);
  assert.match(f.message, /11/);
  assert.equal(f.actual, '9pt');
  assert.match(f.source, /^https:\/\/developer\.apple\.com\/design\/human-interface-guidelines\//);
});

test('text output shows place, rule and source', () => {
  const r = run(project({ 'a.css': BAD }), '.');
  assert.match(r.out, /a\.css:2/);
  assert.match(r.out, /min-font-size/);
  assert.match(r.out, /https:/);
});

test('exit 1 on an error, 0 on none', () => {
  assert.equal(run(project({ 'a.css': BAD }), '.').code, 1);
  assert.equal(run(project({ 'a.css': GOOD }), '.').code, 0);
});

test('exit 0 when there are only warnings', () => {
  const r = run(project({ 'a.css': '.a { font-size: 14px; }' }), '--format', 'json', '.');
  assert.deepEqual(JSON.parse(r.out).findings.map((f: any) => f.severity), ['warning']);
  assert.equal(r.code, 0);
});

test('exit 2 when used wrongly', () => {
  const dir = project({ 'a.css': GOOD });
  for (const args of [[], ['--nope', '.'], ['missing-dir'], ['--format', 'xml', '.']]) {
    const r = run(dir, ...args);
    assert.equal(r.code, 2, args.join(' '));
    assert.notEqual(r.err, '');
  }
});

test('unsupported and broken files are listed as skipped, dependencies are not read', () => {
  const dir = project({
    'App.vue': '<template/>',
    'broken.css': '.a { color: ',
    'ok.css': GOOD,
    'node_modules/x/x.css': BAD,
  });
  const report = JSON.parse(run(dir, '--format', 'json', '.').out);
  assert.deepEqual(report.skipped.map((s: any) => s.file).sort(), ['App.vue', 'broken.css']);
  assert.equal(report.filesChecked, 1);
  assert.deepEqual(report.findings, []);
  assert.match(run(dir, '.').out, /App\.vue/);
});
