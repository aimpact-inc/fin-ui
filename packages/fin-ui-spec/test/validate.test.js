import assert from 'node:assert/strict';
import test from 'node:test';

import { FINANCE_COMPONENTS, FIN_UI_LIMITS, validate, validateProps, validateSnapshot } from '../index.js';
import { FIXTURES } from '../../../examples/gallery/fixtures.ts';

test('accepts the gallery widgets of every finance component', () => {
  const seen = new Set();
  for (const [name, { component, props, snapshot }] of Object.entries(FIXTURES)) {
    assert.deepEqual(validateSnapshot(component, snapshot), { ok: true, value: snapshot }, `${name} snapshot`);
    assert.deepEqual(validateProps(component, props), { ok: true, value: props }, `${name} props`);
    seen.add(component);
  }
  assert.deepEqual([...seen].sort(), [...FINANCE_COMPONENTS].sort());
});

test('rejects a previous figure without a previous period', () => {
  const snapshot = structuredClone(FIXTURES.w01.snapshot);
  snapshot.previous = null;
  const result = validateSnapshot('metric_compare', snapshot);
  assert.equal(result.ok, false);
  assert.deepEqual(result.issues[0], {
    path: ['values', Object.keys(snapshot.values)[0], 'previous'],
    keyword: 'period',
    message: 'Must be null while previous is null',
  });
});

test('rejects a series longer than the finance limit', () => {
  const points = Array.from({ length: FIN_UI_LIMITS.SERIES_POINTS + 1 }, (_, day) => [
    new Date(Date.UTC(2020, 0, 1 + day)).toISOString().slice(0, 10),
    1,
  ]);
  const result = validate('PriceChartSnapshot', { asOf: '2026-01-02', subject: { code: 'HBLH', name: 'Harbour Lighthouse Holdings' }, currency: 'HKD', points });
  assert.deepEqual(result.issues, [{ path: ['points'], keyword: 'maxItems', message: 'Expected at most 250 items' }]);
  assert.equal('ARGS_BYTES' in FIN_UI_LIMITS, false);
});

test('counts a label length in code points', () => {
  const metric = label => ({ id: 'revenue', label, kind: 'amount' });
  const rocket = '\u{1F680}';
  assert.equal(validate('Metric', metric(rocket.repeat(FIN_UI_LIMITS.LABEL_CHARS))).ok, true);
  assert.deepEqual(validate('Metric', metric(rocket.repeat(FIN_UI_LIMITS.LABEL_CHARS + 1))).issues, [
    { path: ['label'], keyword: 'maxLength', message: 'Expected at most 120 characters' },
  ]);
});

test('a statement flow runs forward and sends out no more than flows in, within float error', () => {
  const flows = (links) => {
    const snapshot = structuredClone(FIXTURES['statement sankey'].snapshot);
    snapshot.nodes = ['a', 'b', 'c'].map(id => ({ id, label: id.toUpperCase() }));
    snapshot.links = links.map(([source, target, value]) => ({ source, target, value }));
    return validateSnapshot('statement_sankey', snapshot);
  };
  // 0.1 + 0.2 is 0.30000000000000004 in binary: still no more than the 0.3 that flows in.
  assert.equal(flows([['a', 'b', 0.3], ['b', 'c', 0.1], ['b', 'c', 0.2]]).ok, true);
  assert.deepEqual(flows([['a', 'b', 1], ['b', 'b', 1]]).issues, [
    { path: ['links', 1, 'target'], keyword: 'self-link', message: 'Must not flow into its own source' },
  ]);
  assert.deepEqual(flows([['a', 'b', 1], ['b', 'c', 1], ['c', 'b', 1]]).issues, [
    { path: ['links'], keyword: 'cycle', message: 'Links must not form a cycle' },
  ]);
  assert.deepEqual(flows([['a', 'b', 1], ['b', 'c', 1.5]]).issues, [
    { path: ['links'], keyword: 'outflow', message: 'b must not send out more than flows into it' },
  ]);
});
