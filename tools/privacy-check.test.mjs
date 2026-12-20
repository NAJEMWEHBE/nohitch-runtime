import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { scanRepo, scanTextForLeaks } from './privacy-check.mjs';

test('tracked NoHitch repository (including privacy-check files) has zero leaks', () => {
  const res = scanRepo();
  assert.equal(res.ok, true, `Unexpected leaks: ${JSON.stringify(res.violations)}`);
  assert.ok(res.filesScanned > 400);
});

test('known-bad control: catches generic privacy, secret, address, disasm, hash, and denylist patterns', () => {
  assert.deepEqual(scanTextForLeaks('host at ' + ['192', '168', '1', '42'].join('.')), ['private-ip']);
  assert.deepEqual(scanTextForLeaks(['C:', 'Users', 'alice', 'file.txt'].join('\\')), ['user-path']);
  assert.deepEqual(scanTextForLeaks('local ' + ['F', ''].join(':\\') + 'project'), ['user-path']);
  assert.deepEqual(scanTextForLeaks('pc ' + ['DESKTOP', 'AB12C34'].join('-')), ['hostname']);
  assert.deepEqual(scanTextForLeaks('contact ' + ['person', 'example.com'].join('@')), ['personal-email']);
  assert.deepEqual(scanTextForLeaks('token ' + 'ghp_' + '1234567890abcdefghij123456'), ['secret-token']);
  assert.deepEqual(scanTextForLeaks('addr ' + '14' + 'AABBCC0'), ['retail-address']);
  assert.deepEqual(scanTextForLeaks('sym ' + 'word_' + '14' + '0000000'), ['disasm-prefix']);
  assert.deepEqual(scanTextForLeaks('sym ' + 'j_' + 'j_stub'), ['disasm-prefix']);
  assert.deepEqual(scanTextForLeaks('hash ' + '0x' + '12345678' + '9abcdef0'), ['retail-hex64-hash']);
  assert.deepEqual(scanTextForLeaks('digest ' + 'a1b2c3d4'.repeat(8)), ['retail-digest']);

  // Allowlisted synthetic patterns pass.
  assert.deepEqual(scanTextForLeaks('synthetic ' + '0123456789abcdef'.repeat(4)), []);
  assert.deepEqual(scanTextForLeaks('synthetic ' + '0x' + '0123456789abcdef'), []);
  assert.deepEqual(scanTextForLeaks('synthetic ' + '0x' + 'deadbeef00000000'), []);
  assert.deepEqual(scanTextForLeaks('synthetic ' + '0x' + '0000000000000001'), []);
  assert.deepEqual(scanTextForLeaks('dxgi 0xFFFFFFFF887A0006'), []);

  // Optional external denylist loaded only via NOHITCH_DENYLIST_FILE.
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'nohitch-deny-'));
  const denyFile = path.join(tmpDir, 'deny.txt');
  try {
    fs.writeFileSync(denyFile, '# comment line\nsynthetic-blocked-token\n', 'utf8');
    assert.deepEqual(
      scanTextForLeaks('contains SYNTHETIC-BLOCKED-TOKEN here', 'sample.txt', { denylistFile: denyFile }),
      ['denylist-match'],
    );
    assert.deepEqual(
      scanTextForLeaks('clean sample text', 'sample.txt', { denylistFile: denyFile }),
      [],
    );
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});
