import assert from 'node:assert/strict';
import { test } from 'node:test';
import { project, run } from './helpers.ts';

const CSS = '.a { font-size: 10.5px; }';
const CONFIG = 'apple-design-lint.config.json';
const findings = (dir: string, ...args: string[]) => JSON.parse(run(dir, '--format', 'json', ...args, '.').out).findings;
const errors = (list: any[]) => list.filter((f) => f.severity === 'error');

test('10.5px is an error in touch, the default, and not in desktop', () => {
  const dir = project({ 'a.css': CSS });
  assert.equal(errors(findings(dir)).length, 1);
  assert.equal(errors(findings(dir, '--profile', 'touch')).length, 1);
  assert.equal(errors(findings(dir, '--profile', 'desktop')).length, 0);
});

test('the config file chooses the profile and the flag wins over it', () => {
  const dir = project({ 'a.css': CSS, [CONFIG]: '{"profile":"desktop"}' });
  assert.equal(errors(findings(dir)).length, 0);
  assert.equal(errors(findings(dir, '--profile', 'touch')).length, 1);
});

test('the config file turns a rule off or changes its severity', () => {
  assert.deepEqual(findings(project({ 'a.css': CSS, [CONFIG]: '{"rules":{"min-font-size":"off"}}' })), []);
  const [f] = findings(project({ 'a.css': CSS, [CONFIG]: '{"rules":{"min-font-size":"warning"}}' }));
  assert.equal(f.severity, 'warning');
});

test('--config names another file', () => {
  const dir = project({ 'a.css': CSS, 'other.json': '{"rules":{"min-font-size":"off"}}' });
  assert.deepEqual(findings(dir, '--config', 'other.json'), []);
});

test('a wrong config exits 2 and names the problem', () => {
  const cases: [string, RegExp][] = [
    ['{"rules":{"no-such-rule":"off"}}', /no-such-rule/],
    ['{"rules":{"contrast":"loud"}}', /loud/],
    ['{"profile":"tv"}', /tv/],
    ['{"rulez":{}}', /rulez/],
    ['{', /apple-design-lint\.config\.json/],
  ];
  for (const [config, expected] of cases) {
    const r = run(project({ 'a.css': CSS, [CONFIG]: config }), '.');
    assert.equal(r.code, 2, config);
    assert.match(r.err, expected);
  }
  assert.equal(run(project({ 'a.css': CSS }), '--profile', 'tv', '.').code, 2);
  assert.equal(run(project({ 'a.css': CSS }), '--config', 'none.json', '.').code, 2);
});
