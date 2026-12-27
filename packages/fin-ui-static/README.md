# @aimpact-inc/fin-ui-static

The static projection of [fin-ui](https://github.com/aimpact-inc/fin-ui)'s finance catalog for apps that do not run
NSH: web pages, servers, Cloudflare Workers, email and print. Each catalog item becomes one self-contained SVG (literal
colors, no classes or `id`s, every text escaped), drawn by fin-ui's own Rust code compiled to a WebAssembly module, so
it writes the same figures, labels and price colors as the NSH views. The module has no imports and runs anywhere
WebAssembly does.

- `renderChartSvg(item, options)`: sixteen of the seventeen catalog components, the eight charts (`price_chart`,
  `price_trend`, `relative_trend`, `financial_trend`, `statement_chart`, `statement_sankey`, `peer_comparison`,
  `sector_map`), the seven cards
  (`kpi_strip`, `metric_compare`, `shareholding`, `change_list`, `event_timeline`, `valuation_sensitivity`,
  `security_summary`) and the one-line `figure_chip`. A snapshot that names its `source` ends with its "Source: …" line.
- `financeTables(item, locale)`: every component's Data tables. They are `metric_table`'s projection, since it is a
  table on screen too, and the figures under any other view. Each carries the snapshot's `source` line when it names
  one.
- `renderWebSourcedSvg(snapshot, options)` and `webSourcedTables(snapshot, props, locale)`: a view of figures read on
  public web pages (`WebSourcedSnapshot`). The image and every table title say that the figures are not verified; the
  tables also give each figure's page wording, quote, address and dates. A web-sourced metric table has only tables.
- `renderKLineSvg(data, settings, drawings, view, options)`: the K-line workbench's chart, as its Screenshot pictures
  it. `data` is the bars (`{ date, open, high, low, close, volume? }`, oldest first); `settings` and `drawings` are
  what the workbench saves, so an agent's lines and indicators come out as the reader saw them; `view` picks the
  sessions (`{ session?, from?, to?, height? }`). The three may be left out. `options` is `renderChartSvg`'s.

```js
import { init, renderChartSvg, financeTables } from '@aimpact-inc/fin-ui-static';
import { validateProps, validateSnapshot } from '@aimpact-inc/fin-ui-spec';

await init(); // once, before drawing

const item = { component: 'kpi_strip', props: {}, snapshot };
if (validateSnapshot(item.component, item.snapshot).ok && validateProps(item.component, item.props).ok) {
  const svg = renderChartSvg(item, { locale: 'zh-HK', width: 640, palette: { muted: 'var(--muted)' } });
}
```

## Loading the module

`init()` with no argument loads `fin-ui-static.wasm` next to `index.js`: from disk in Node, with `fetch` elsewhere.
Bundlers that do not copy it can pass it in instead: its URL, its bytes, a `Response`, or a compiled
`WebAssembly.Module`. In a Cloudflare Worker, import it as a module:

```js
import module from '@aimpact-inc/fin-ui-static/fin-ui-static.wasm';
await init(module);
```

The module is about 970 KB, 310 KB gzipped. Compile it once; every call after `init()` is synchronous.

## Errors

A request fin-ui refuses throws a `TypeError` with fin-ui's message:
- an item or options that do not decode;
- `metric_table`, whose projection is its tables;
- a width outside 240 to 4096;
- an empty list (no events, no movers), for which you print the Data table's empty message instead;
- a snapshot a view cannot draw.

Snapshots are Host data: validate them with `@aimpact-inc/fin-ui-spec` first. One that breaks the contract can make
fin-ui stop inside the module. The call then throws an `Error` naming fin-ui-spec, and the next call starts a fresh
instance, so later calls are not affected.

## Options

`locale` (`en`, `zh-Hans`, `zh-Hant`, `zh-HK`) sets the language and the default price convention (`red_up` for
zh-Hans, `green_up` otherwise); `convention` overrides it. `palette` takes the app's tokens: `background`, `foreground`,
`mutedForeground`, `border`, `muted`, `chart` (five colors), `priceUp`, `priceDown`, `heatLow` and `heatHigh`. Any CSS color works,
`var(--…)` included when the SVG is inlined in a page that defines it. `fontFamily` and `label` (what screen readers
say) are optional too.

## Building

`npm run build` compiles the crate in this folder with the workspace's `wasm` profile
(`cargo build --profile wasm --target wasm32-unknown-unknown -p fin-ui-static`) and copies the module here; `npm test`
builds and then checks the module against fin-ui's Rust goldens. `npm pack` builds first.
