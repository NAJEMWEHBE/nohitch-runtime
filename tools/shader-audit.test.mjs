import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { auditShadersDir } from './shader-audit.mjs';

const SYNTHETIC_VALID = `#include "nohitch_slots.hlsli"
RWByteAddressBuffer outBuf : register(u0, space1);
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    precise float r = 0.5f;
    precise float g = 0.5f;
    precise float b = 0.5f;
    uint packed = (asuint(r) & 510u) | ((asuint(g) & 510u) << 9u) | ((asuint(b) & 510u) << 18u);
    uint slot = min(id.x, NOHITCH_NULL_SLOT);
    outBuf.Store(slot * 4u, packed);
}
`;

test('passes on synthetic valid unified-slot HLSL shader fixture', () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'nohitch-shader-valid-'));
  try {
    fs.writeFileSync(path.join(tmp, '0000000000000001.compute.hlsl'), SYNTHETIC_VALID);
    const report = auditShadersDir(tmp);
    assert.equal(report.ok, true);
    assert.equal(report.totalShaders, 1);
    assert.equal(report.precisionFaults, 0);
    assert.equal(report.rootSigViolations, 0);
    assert.equal(report.orphanCompanions.length, 0);
    assert.equal(report.hardcodedNvNullCount, 0);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test('known-bad control: fails when RGB9E5 encode lines lose precise', () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'nohitch-shader-partial-'));
  try {
    const broken = SYNTHETIC_VALID.replace(/precise\s+/g, '');
    fs.writeFileSync(path.join(tmp, '0000000000000001.compute.hlsl'), broken);
    const report = auditShadersDir(tmp);
    assert.equal(report.ok, false);
    assert.equal(report.precisionFaults, 1);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test('known-bad control: fails when an embedded RootSignature or orphan .views exists', () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'nohitch-shader-rootsig-'));
  try {
    fs.writeFileSync(
      path.join(tmp, 'deadbeef00000001.compute.hlsl'),
      '[RootSignature("CBV(b0)")]\nvoid main() {}\n'
    );
    fs.writeFileSync(path.join(tmp, 'deadbeef00000002.compute.views'), '');
    const report = auditShadersDir(tmp);
    assert.equal(report.ok, false);
    assert.equal(report.rootSigViolations, 1);
    assert.equal(report.orphanCompanions.length, 1);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});
