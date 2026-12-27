import assert from 'node:assert/strict';
import test from 'node:test';

import { CATALOG_COMPONENTS, WEB_SOURCED_CATALOG_ID, financeAdapters, webSourcedAdapter } from '../adapters.js';
import { FINANCE_COMPONENTS, validate } from '../index.js';
import { WEB_FIXTURES } from '../../../examples/gallery/web-fixtures.ts';

const adapter = webSourcedAdapter();
const fixture = name => structuredClone(WEB_FIXTURES[name]);
/** The `[path, keyword]` of each issue of the fixture `name` after `change`. */
const issues = (name, change) => {
  const snapshot = fixture(name);
  change(snapshot);
  const result = validate('WebSourcedSnapshot', snapshot);
  return result.ok ? [] : result.issues.map(({ path, keyword }) => [path.join(' '), keyword]);
};

test('the web-sourced class stays out of the verified catalog', () => {
  assert.equal(WEB_SOURCED_CATALOG_ID, 'aimpact-inc/fin-ui/finance-web/v1');
  assert.ok(!FINANCE_COMPONENTS.includes('web_sourced'));
  assert.ok(!('WebSourced' in CATALOG_COMPONENTS));
  assert.ok(!('WebSourced' in financeAdapters({ textEvidence: () => [] })));
});

test('accepts each view, with its numbers and codes', () => {
  for (const [name, snapshot] of Object.entries(WEB_FIXTURES)) {
    assert.deepEqual(adapter.validateSnapshot(snapshot), { ok: true }, name);
    assert.equal(adapter.deriveStatus(snapshot), 'ready');
  }
  assert.deepEqual(adapter.extractEvidence(fixture('kpi')), [
    { value: 7518, unit: 'plain' }, { value: 751_800_000_000, unit: 'plain' }, { value: 0.3247, unit: 'plain' },
    { value: 14, unit: 'percent' },
  ]);
  assert.deepEqual(adapter.subjectCodes(fixture('kpi')), ['HBLH']);
  assert.deepEqual(adapter.subjectCodes(fixture('table')), ['HBLH', 'KWNE']);
});

test('holds exactly one view', () => {
  assert.deepEqual(issues('kpi', s => { s.statementChart = fixture('statement').statementChart; }).filter(([, k]) => k === 'one-of'), [
    ['statementChart', 'one-of'],
  ]);
  assert.ok(issues('kpi', s => { delete s.kpiStrip; }).some(([path, keyword]) => path === '' && keyword === 'one-of'));
});

test('every figure, date, period and currency needs its page wording or quote, and nothing else has one', () => {
  const figure = '/statementChart/periods/0/metrics/revenue';
  assert.deepEqual(issues('statement', s => { delete s.figures[figure]; }), [[`figures ${figure}`, 'missing-key']]);
  // Null figures are drawn blank: page wording for one would claim a number the drawing does not show.
  const blank = '/statementChart/periods/1/metrics/parent_net_income';
  assert.deepEqual(issues('statement', s => { s.figures[blank] = s.figures[figure]; }), [[`figures ${blank}`, 'unknown-key']]);
  for (const pointer of ['/statementChart/asOf', '/statementChart/currency', '/statementChart/periods/1/periodEnd']) {
    assert.deepEqual(issues('statement', s => { delete s.citations[pointer]; }), [[`citations ${pointer}`, 'missing-key']]);
  }
  assert.deepEqual(issues('statement', s => { s.figures[figure].cite = 'q99'; }), [[`figures ${figure} cite`, 'enum']]);
  assert.deepEqual(issues('statement', s => { s.quotes[0].sourceId = 's9'; }), [['quotes 0 sourceId', 'enum']]);
  assert.ok(
    issues('kpi', s => { for (const item of s.kpiStrip.items) { item.value = null; delete item.change; } }).some(
      ([path, keyword]) => path === 'figures' && keyword === 'missing-key',
    ),
  );
});

test('takes no data tool source or reasons', () => {
  assert.deepEqual(issues('kpi', s => { s.kpiStrip.source = 'HKEX filings'; }), [['kpiStrip source', 'forbidden']]);
  assert.deepEqual(issues('kpi', s => { s.kpiStrip.missingReasons = { '/items/2/value': 'pending' }; }), [
    ['kpiStrip missingReasons', 'forbidden'],
  ]);
});

test('digits, scale, quote length, address and dates keep the forms the Host sends', () => {
  const figure = '/kpiStrip/items/0/value';
  const digits = text => issues('kpi', s => { s.figures[figure].digits = text; }).length === 0;
  for (const good of ['438', '1,438', '1,234,567.89', '0.3247', '12345']) assert.ok(digits(good), good);
  for (const bad of ['', '-438', '1,43', '1,4389', '438.', '.5', '438億', '4 38']) assert.ok(!digits(bad), bad);
  assert.equal(issues('kpi', s => { s.figures[figure].scale.value = 'lakh'; }).length, 1);
  assert.equal(issues('kpi', s => { s.quotes[0].text = '字'.repeat(200); }).length, 0);
  assert.equal(issues('kpi', s => { s.quotes[0].text = '字'.repeat(201); }).length, 1);
  for (const url of ['javascript:alert(1)', 'https://user:key@example.com/', 'ftp://example.com/', 'https://example.com/a b']) {
    assert.deepEqual(issues('kpi', s => { s.sources[0].url = url; }), [['sources 0 url', 'pattern']], url);
  }
  // A page that states no publish date says null; the capture time is always there.
  assert.deepEqual(issues('kpi', s => { delete s.sources[1].publishedAt; }), [['sources 1 publishedAt', 'required']]);
  assert.deepEqual(issues('kpi', s => { s.sources[0].capturedAt = null; }), [['sources 0 capturedAt', 'type']]);
});
