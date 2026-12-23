import { existsSync, readFileSync } from 'node:fs';
import { basename, resolve } from 'node:path';
import { PROFILES, type ProfileName } from './profiles.ts';
import { RULE_IDS, type RuleId, type Severity } from './types.ts';

export const CONFIG_FILE = 'apple-design-lint.config.json';

export interface Config {
  profile: ProfileName;
  rules: Partial<Record<RuleId, Severity | 'off'>>;
}

const LEVELS = ['off', 'warning', 'error'];

export function loadConfig(cwd: string, configPath?: string, profile?: string): Config {
  const path = resolve(cwd, configPath ?? CONFIG_FILE);
  if (configPath && !existsSync(path)) throw new Error(`No such config file: ${configPath}`);
  const raw = existsSync(path) ? parse(path) : {};
  return { profile: profileName(profile ?? raw.profile ?? 'touch'), rules: rules(raw.rules ?? {}) };
}

function parse(path: string): Record<string, unknown> {
  let raw: unknown;
  try {
    raw = JSON.parse(readFileSync(path, 'utf8'));
  } catch (e) {
    throw new Error(`${basename(path)}: ${(e as Error).message}`);
  }
  if (!isObject(raw)) throw new Error(`${basename(path)}: expected an object`);
  const unknown = Object.keys(raw).find((k) => k !== 'profile' && k !== 'rules');
  if (unknown) throw new Error(`${basename(path)}: unknown key "${unknown}"`);
  return raw;
}

function profileName(value: unknown): ProfileName {
  if (typeof value === 'string' && Object.hasOwn(PROFILES, value)) return value as ProfileName;
  throw new Error(`Unknown profile "${value}"; use ${Object.keys(PROFILES).join(' or ')}`);
}

function rules(value: unknown): Config['rules'] {
  if (!isObject(value)) throw new Error('"rules" must be an object');
  for (const [id, level] of Object.entries(value)) {
    if (!(RULE_IDS as readonly string[]).includes(id)) throw new Error(`Unknown rule "${id}"; the rules are ${RULE_IDS.join(', ')}`);
    if (!LEVELS.includes(level as string)) throw new Error(`Unknown level "${level}" for ${id}; use ${LEVELS.join(', ')}`);
  }
  return value;
}

function isObject(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null && !Array.isArray(v);
}
