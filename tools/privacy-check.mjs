#!/usr/bin/env node
/**
 * NoHitch Privacy, Security & Clean-Room Hygiene Gate.
 * Scans all tracked repository files (including itself and its tests) to
 * prevent personal paths, hostnames, private IP addresses, personal emails,
 * secret/token patterns, raw retail executable addresses, disassembler
 * prefixes, and unallowlisted 64-bit hashes or 64-hex digests from entering
 * the repository.
 *
 * An optional private denylist can be supplied via NOHITCH_DENYLIST_FILE
 * (never committed to this public repository).
 */
import { execSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '..');

// Allowlisted synthetic placeholder values only.
const ALLOWLIST_HEX = new Set([
  '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef',
  '0x0123456789abcdef',
  '0x0000000000000001',
  '0xffffffff887a0006',
]);

function isAllowlistedHex(value) {
  const lower = value.toLowerCase();
  return ALLOWLIST_HEX.has(lower) || /^0xdeadbeef[0-9a-f]{8}$/.test(lower);
}

// Build patterns dynamically so this file passes its own scan cleanly.
const DISASM_PREFIX_PATTERN = new RegExp(
  `\\b(?:${['word', 'off', 'xmmword', 'qword', 'dword', 'sub', 'loc'].map((p) => `${p}_14`).join('|')}|${'j_'}${'j_'})`,
  'i',
);

const USER_PATH_PATTERN = new RegExp(
  `(?:[A-Z]:${'\\\\'}Users${'\\\\'}(?!\\.\\.)|[A-Z]:\\/Users\\/(?!\\.\\.)|\\/Users\\/[A-Za-z0-9._-]+\\/|\\/home\\/[A-Za-z0-9._-]+\\/|[Ff]:${'\\\\'}|[Ff]:\\/)`,
  'i',
);

const HOSTNAME_PATTERN = new RegExp(
  `\\b(?:${'DESKTOP'}-${'[A-Z0-9]{7}'}|${'LAPTOP'}-${'[A-Z0-9]{7}'})\\b`,
  'i',
);

const SECRET_TOKEN_PATTERN = new RegExp(
  `\\b(${'ghp'}_[A-Za-z0-9]{20,}|${'github_pat'}_[A-Za-z0-9_]{20,}|${'sk'}-[A-Za-z0-9]{20,}|${'AKIA'}[0-9A-Z]{16}|BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY)\\b`,
);

const RULES = [
  ['user-path', USER_PATH_PATTERN],
  ['hostname', HOSTNAME_PATTERN],
  ['private-ip', /\b(?:192\.168\.\d{1,3}\.\d{1,3}|10\.\d{1,3}\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b/],
  ['personal-email', /[A-Za-z0-9._%+-]+@(?!users\.noreply\.github\.com|local\b)[A-Za-z0-9.-]+\.[A-Za-z]{2,}/],
  ['secret-token', SECRET_TOKEN_PATTERN],
  ['retail-address', /\b14[0-9a-fA-F]{7}\b/],
  ['disasm-prefix', DISASM_PREFIX_PATTERN],
];

const HEX_DIGEST_RE = /\b[0-9a-fA-F]{64}\b/g;
const HEX64_HASH_RE = /\b0x[0-9a-fA-F]{16}\b/g;

function loadExternalDenylist(denylistFile = process.env.NOHITCH_DENYLIST_FILE) {
  if (!denylistFile || !fs.existsSync(denylistFile)) {
    return [];
  }
  return fs
    .readFileSync(denylistFile, 'utf8')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0 && !line.startsWith('#'))
    .map((term) => term.toLowerCase());
}

export function scanTextForLeaks(text, _relPath = '', options = {}) {
  const findings = [];
  for (const [rule, regex] of RULES) {
    if (regex.test(text)) findings.push(rule);
  }
  const digests = text.match(HEX_DIGEST_RE) || [];
  if (digests.some((h) => !isAllowlistedHex(h))) {
    findings.push('retail-digest');
  }
  const hashes64 = text.match(HEX64_HASH_RE) || [];
  if (hashes64.some((h) => !isAllowlistedHex(h))) {
    findings.push('retail-hex64-hash');
  }
  const denylist = options.denylist ?? loadExternalDenylist(options.denylistFile);
  if (denylist.length > 0) {
    const lower = text.toLowerCase();
    if (denylist.some((term) => lower.includes(term))) {
      findings.push('denylist-match');
    }
  }
  return findings;
}

export function scanRepo(repoDir = REPO_ROOT, options = {}) {
  const files = execSync('git ls-files', { cwd: repoDir, encoding: 'utf8' })
    .trim()
    .split(/\r?\n/)
    .filter(Boolean);
  const denylist = options.denylist ?? loadExternalDenylist(options.denylistFile);
  const violations = {};
  let filesScanned = 0;
  for (const rel of files) {
    if (
      rel.endsWith('.bin') ||
      rel.endsWith('.ico') ||
      rel.endsWith('.lock') ||
      rel.endsWith('package-lock.json')
    ) {
      continue;
    }
    const full = path.join(repoDir, rel);
    if (!fs.existsSync(full)) continue;
    filesScanned++;
    const text = fs.readFileSync(full, 'utf8');
    const hits = scanTextForLeaks(text, rel, { denylist });
    if (hits.length > 0) violations[rel] = hits;
  }
  return { ok: Object.keys(violations).length === 0, filesScanned, violations };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const result = scanRepo();
  console.log(JSON.stringify(result));
  if (!result.ok) process.exit(1);
}
