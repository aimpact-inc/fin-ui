import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { before, test } from 'node:test';

import { financeTables, init, renderChartSvg } from '../index.js';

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
