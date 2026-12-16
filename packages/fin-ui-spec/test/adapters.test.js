import assert from 'node:assert/strict';
import test from 'node:test';

import { CATALOG_COMPONENTS, FINANCE_CATALOG_ID, financeAdapters, subjectCodeExemption } from '../adapters.js';
import { FINANCE_CATALOG } from '../catalog.js';
import { FIXTURES } from '../../../examples/gallery/fixtures.ts';

const adapters = financeAdapters({ textEvidence: text => (text.includes('0.35') ? [{ value: 0.35, unit: 'plain' }] : []) });
const fixture = component => structuredClone(Object.values(FIXTURES).find(f => f.component === component).snapshot);

test('one adapter per catalog component', () => {
  assert.equal(FINANCE_CATALOG_ID, 'aimpact-inc/fin-ui/finance/v1');
  assert.deepEqual(Object.keys(adapters).sort(), Object.keys(FINANCE_CATALOG.components).sort());
  for (const [name, adapter] of Object.entries(adapters)) assert.equal(adapter.component, CATALOG_COMPONENTS[name]);
});

test('validates the gallery snapshots and rejects one without a subject', () => {
  for (const { component, snapshot } of Object.values(FIXTURES)) {
    const name = Object.keys(CATALOG_COMPONENTS).find(n => CATALOG_COMPONENTS[n] === component);
    assert.deepEqual(adapters[name].validateSnapshot(snapshot), { ok: true }, component);
  }
  const { subject: _, ...bare } = fixture('kpi_strip');
  assert.deepEqual(adapters.KpiStrip.validateSnapshot(bare), { ok: false, error: '/subject: Required' });
});

test('derives degraded from a gap in plotted data and empty from no rows', () => {
  const trend = fixture('price_trend');
  assert.equal(adapters.PriceTrend.deriveStatus(trend), 'ready');
  trend.bars[0].volume = null;
  assert.equal(adapters.PriceTrend.deriveStatus(trend), 'degraded');
  assert.equal(adapters.EventTimeline.deriveStatus({ ...fixture('event_timeline'), events: [] }), 'empty');
});

test('evidence: amounts as written and at full value, percents, and pp changes as plain numbers', () => {
  const kpi = {
    asOf: '2026-12-01', subject: { code: '0700.HK', name: 'Tencent' }, currency: 'HKD', unit: 'million',
    items: [
      { id: 'rev', label: 'Revenue', kind: 'amount', value: 125.5, change: { value: 3.2, unit: 'percent' } },
      { id: 'gm', label: 'Gross margin', kind: 'percent', value: 41.5, change: { value: 1.2, unit: 'pp' } },
    ],
  };
  assert.deepEqual(adapters.KpiStrip.extractEvidence(kpi), [
    { value: 125.5, unit: 'plain' }, { value: 125_500_000, unit: 'plain' }, { value: 41.5, unit: 'percent' },
    { value: 3.2, unit: 'percent' }, { value: 1.2, unit: 'plain' },
  ]);
  const chip = { asOf: '2026-12-01T08:00:00Z', label: 'Market cap', value: 2.5, kind: 'amount', unit: 'trillion', currency: 'HKD' };
  assert.deepEqual(adapters.FigureChip.extractEvidence({ ...chip, change: { value: -0.1, kind: 'abs' } }), [
    { value: 2.5, unit: 'plain' }, { value: 2.5e12, unit: 'plain' }, { value: -0.1, unit: 'plain' }, { value: -1e11, unit: 'plain' },
  ]);
  assert.deepEqual(adapters.FigureChip.extractEvidence({ ...chip, change: { value: 1.2, kind: 'percent' } }).at(-1), {
    value: 1.2,
    unit: 'percent',
  });
  const events = fixture('event_timeline');
  events.events = [{ date: '2026-11-01', type: 'dividend', title: 'Final dividend', terms: 'HK$0.35 per share' }];
  assert.deepEqual(adapters.EventTimeline.extractEvidence(events), [{ value: 0.35, unit: 'plain' }]);
  const sectors = { ...fixture('sector_map'), sectors: [{ name: 'Banks', changePercent: 1.23, netInflow: 12.3 }] };
  delete sectors.missingReasons;
  assert.deepEqual(adapters.SectorMap.extractEvidence(sectors), [
    { value: 1.23, unit: 'percent' }, { value: 12.3, unit: 'plain' }, { value: 1_230_000_000, unit: 'plain' },
  ]);
});

test('subject codes come only from the bound snapshot', () => {
  assert.deepEqual(adapters.KpiStrip.subjectCodes(fixture('kpi_strip')), ['HBLH']);
  const { subject: _, ...figure } = fixture('figure_chip');
  assert.deepEqual(adapters.FigureChip.subjectCodes(fixture('figure_chip')), ['HBLH']);
  assert.deepEqual(adapters.FigureChip.subjectCodes(figure), []);
  // A profile is of its symbol, and draws no figure.
  assert.deepEqual(adapters.SecuritySummary.subjectCodes(fixture('security_summary')), ['HBLH']);
  assert.deepEqual(adapters.SecuritySummary.extractEvidence(fixture('security_summary')), []);
  // A sector map is of no one security.
  assert.deepEqual(adapters.SectorMap.subjectCodes(fixture('sector_map')), []);
  const exempt = subjectCodeExemption(['0700.HK']);
  const token = digits => ({ digits, signed: false, integer: true, unit: 'none' });
  assert.equal(exempt(token('700')), true);
  assert.equal(exempt(token('9999')), false);
});
