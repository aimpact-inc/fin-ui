import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { before, test } from 'node:test';

import { financeTables, init, renderChartSvg, renderKLineSvg, renderWebSourcedSvg, webSourcedTables } from '../index.js';
import { WEB_FIXTURES } from '../../../examples/gallery/web-fixtures.ts';

// The Rust goldens of fin-ui's Data tables: each case's item, locale and the tables fin-ui's NSH export gives.
const cases = JSON.parse(await readFile(new URL('../../../tests/fixtures/data/finance_tables.json', import.meta.url)));
const item = (component) => cases.find((c) => c.input.item.component === component).input.item;

before(() => init());

test('financeTables gives the Rust goldens for every case', () => {
  for (const { input, output } of cases) {
    assert.deepEqual(financeTables(input.item, input.locale), output, input.item.name);
  }
});

test('renderChartSvg draws sixteen of the seventeen components and points metric_table at its tables', () => {
  const drawn = new Set();
  for (const { input } of cases) {
    const { component, snapshot } = input.item;
    for (const locale of ['en', 'zh-Hans', 'zh-Hant']) {
      if (component === 'metric_table') {
        assert.throws(() => renderChartSvg(input.item, { locale }), { name: 'TypeError', message: /finance_tables/ });
        continue;
      }
      if ([snapshot.events, snapshot.items].some((list) => Array.isArray(list) && list.length === 0)) {
        assert.throws(() => renderChartSvg(input.item, { locale }), { name: 'TypeError', message: /must not be empty/ });
        continue;
      }
      const svg = renderChartSvg(input.item, { locale });
      assert.ok(svg.startsWith('<svg xmlns="http://www.w3.org/2000/svg"') && svg.endsWith('</svg>'), component);
      drawn.add(component);
    }
  }
  assert.equal(drawn.size, 16);
});

test('renderChartSvg takes the app palette, width and convention', () => {
  const svg = renderChartSvg(item('kpi_strip'), {
    locale: 'en',
    width: 480,
    convention: 'red_up',
    palette: { muted: 'var(--muted)', priceDown: 'var(--price-down)' },
    label: 'A & B',
  });
  assert.match(svg, /^<svg xmlns="http:\/\/www.w3.org\/2000\/svg" width="480"/);
  assert.ok(svg.includes('fill="var(--muted)"'));
  // Red-up: the close's rise takes the price-down token.
  assert.ok(svg.includes('fill="var(--price-down)" font-weight="500">▲ +1.23%</text>'), svg);
  assert.ok(svg.includes('aria-label="A &amp; B"'));
});

test('a request fin-ui refuses throws its message as a TypeError', () => {
  assert.throws(() => renderChartSvg(item('price_chart'), { locale: 'en', width: 10 }), {
    name: 'TypeError',
    message: /width must be 240 to 4096/,
  });
  assert.throws(() => renderChartSvg({ component: 'nope', props: {}, snapshot: {} }, { locale: 'en' }), {
    name: 'TypeError',
    message: /^item: /,
  });
  assert.throws(() => renderChartSvg(item('price_chart'), { locale: 'fr' }), { name: 'TypeError', message: /^options: / });
});

test('a snapshot that breaks the contract cannot break later calls', () => {
  // An amount metric without a unit breaks the Host contract: fin-ui panics, which traps the module.
  const broken = structuredClone(item('peer_comparison'));
  delete broken.snapshot.unit;
  broken.snapshot.metrics[0].kind = 'amount';
  assert.throws(() => financeTables(broken, 'en'), { message: /fin-ui-spec/ });
  // The next call runs in a fresh instance.
  assert.deepEqual(financeTables(cases[0].input.item, cases[0].input.locale), cases[0].output);
});

test('init takes the module as bytes, as a compiled module or by URL', async () => {
  const url = new URL('../fin-ui-static.wasm', import.meta.url);
  const bytes = await readFile(url);
  for (const source of [bytes, await WebAssembly.compile(bytes), url, url.href]) {
    await init(source);
    assert.ok(renderChartSvg(item('change_list'), { locale: 'zh-Hant' }).includes('</svg>'));
  }
});

test('web-sourced views keep their mark, pages and page wording', () => {
  for (const [name, snapshot] of Object.entries(WEB_FIXTURES)) {
    if (name === 'table') {
      assert.throws(() => renderWebSourcedSvg(snapshot, { locale: 'en' }), { name: 'TypeError', message: /web_sourced_tables/ });
    } else {
      const svg = renderWebSourcedSvg(snapshot, { locale: 'zh-HK' });
      assert.ok(svg.includes('>網頁來源 · 未核實</text>') && svg.includes(`>${snapshot.sources[0].site}`), name);
    }
    const tables = webSourcedTables(snapshot, { title: 'T' }, 'zh-HK');
    assert.deepEqual(tables.map((table) => table.title.startsWith('網頁來源 · 未核實 · T')), [true, true, true], name);
    assert.equal(tables[1].rows.length, Object.keys(snapshot.figures).length);
  }
  const { figures: _, ...bare } = WEB_FIXTURES.kpi;
  assert.throws(() => renderWebSourcedSvg(bare, { locale: 'en' }), { name: 'TypeError', message: /^snapshot: / });
});

// Sixty trading sessions from 2026-06-01, weekends skipped, drifting up.
const bars = (() => {
  const out = [];
  for (let day = new Date('2026-06-01T00:00:00Z'); out.length < 60; day.setUTCDate(day.getUTCDate() + 1)) {
    if (day.getUTCDay() % 6 === 0) continue;
    const open = 20 + out.length * 0.1;
    const close = open + (out.length % 3 === 0 ? -0.2 : 0.3);
    out.push({ date: day.toISOString().slice(0, 10), open, high: Math.max(open, close) + 0.4, low: Math.min(open, close) - 0.4, close, volume: 1e6 + out.length * 1e4 });
  }
  return out;
})();

test('renderKLineSvg draws the bars, the indicators and the drawings, defaults filling what is left out', () => {
  const plain = renderKLineSvg(bars, undefined, undefined, undefined, { locale: 'en', width: 720 });
  assert.match(plain, /^<svg xmlns="http:\/\/www.w3.org\/2000\/svg" width="720"/);
  assert.ok(plain.endsWith('</svg>'));
  const drawn = renderKLineSvg(
    bars,
    { chartType: 'line', volume: false, indicators: [{ name: 'ma', params: [5] }] },
    [{ id: 'a', kind: 'horizontalLine', points: [{ date: bars[10].date, price: 22 }], text: 'Support & test', source: 'agent' }],
    { from: bars[20].date, to: bars[59].date, height: 300 },
    { locale: 'zh-Hans', width: 720 },
  );
  assert.ok(drawn.includes('Support &amp; test'), 'the drawing\'s text, escaped');
  assert.notEqual(drawn, plain);
});

test('renderKLineSvg throws fin-ui\'s message for data or a view it cannot draw', () => {
  const options = { locale: 'en' };
  assert.throws(() => renderKLineSvg([], {}, [], {}, options), { name: 'TypeError', message: /no bars/ });
  assert.throws(() => renderKLineSvg(bars, {}, [], { height: 10 }, options), { name: 'TypeError', message: /height must be/ });
  assert.throws(() => renderKLineSvg(bars, {}, [], { from: '2030-01-01' }, options), { name: 'TypeError' });
  assert.throws(() => renderKLineSvg(bars, { chartType: 'pie' }, [], {}, options), { name: 'TypeError', message: /^settings: / });
});
