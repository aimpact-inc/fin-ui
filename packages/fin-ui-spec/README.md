# @aimpact-inc/fin-ui-spec

The finance snapshot wire contract of [fin-ui](https://github.com/aimpact-inc/fin-ui), for JS and TS code that builds
or checks fin-ui snapshots without NSH: data tools, servers and web apps. No dependencies.

- `schema` / `schema.json`: JSON Schema (2020-12) of every snapshot, enum and display props type, with exact wire
  spellings. A required nullable member is in `required` and allows `null`; an optional member is left out of
  `required` and never `null`. Cross-field rules are listed per type as `x-fin-ui-rules`, and
  `x-fin-ui-components` maps each widget component to its props and snapshot types.
- TypeScript types for all of them, plus `FinanceSnapshotMap`, `FinancePropsMap`, `FinanceComponent` and
  `FinanceTypeMap`.
- `validate(type, value)`, `validateSnapshot(component, snapshot)` and `validateProps(component, props)`: structure,
  bounds, formats and cross-field rules (declared keys, unique IDs, date order, unit and currency, aligned series,
  `missingReasons` pointers). Each returns `{ ok: true, value }` or `{ ok: false, issues }`, where an issue is
  `{ path, keyword, message }`.
- `FIN_UI_LIMITS`: fin-ui's finance data and rendering bounds. Host quotas are not part of it.
- `@aimpact-inc/fin-ui-spec/catalog`: `FINANCE_CATALOG`, fin-ui's A2UI v1.0 finance catalog
  (`aimpact-inc/fin-ui/finance/v1`, generated from `catalog/catalog.json`), with each Host-bound component's
  `com_aimpact_genui` declaration.
- `@aimpact-inc/fin-ui-spec/adapters`: the gen-ui Host's domain adapters for that catalog. `financeAdapters({ textEvidence })`
  gives each catalog component its closed snapshot validator, state (`ready`, `partial`, `empty`, `degraded`), evidence
  numbers at the declared pointers and subject codes, all from the bound snapshot. `FINANCE_NUMBER_UNITS` and
  `subjectCodeExemption` are the finance inputs of the Host's number comparator.
- `@aimpact-inc/fin-ui-spec/web-catalog`: `WEB_SOURCED_CATALOG`, the separate catalog of figures read on public web
  pages (`aimpact-inc/fin-ui/finance-web/v1`). `webSourcedAdapter()` from `./adapters` is its adapter, and
  `validate('WebSourcedSnapshot', snapshot)` its validator. They check that every figure, date and currency names a
  quote. The Host checks that the quote is on the page.
- `kline-command.schema.json`: the JSON Schema of the K-line chart's indicator command (`{ op, name?, params?, last? }`),
  to register as an agent's tool. fin-ui's `applyKLineCommand` runs it.
- `kline-drawing-command.schema.json`: the JSON Schema of the K-line chart's drawing command
  (`{ op, kind?, id?, points?, text?, color?, locked?, source? }`), to register as an agent's tool. fin-ui's
  `applyKLineDrawingCommand` runs it.
- `kline-view-command.schema.json`: the JSON Schema of the K-line workbench's view command
  (`{ op, chartType?, priceScale?, period?, volume? }`), to register as an agent's tool. fin-ui's
  `applyKLineViewCommand` runs it.

```js
import { validateSnapshot } from '@aimpact-inc/fin-ui-spec';

const result = validateSnapshot('metric_compare', snapshot);
if (!result.ok) console.error(result.issues);
```

`contract.js`, `contract.d.ts`, `schema.json` and the three `kline-*-command.schema.json` files are generated from fin-ui's Rust (`src/cards/spec`, `src/core/kline/command.rs`, `drawing.rs`, `view.rs`); edit the
Rust and run `FIN_UI_BLESS=1 cargo test --test spec_package` from the repository root. `npm test` runs the validator
tests with Node; `npm run check` type-checks the declarations with Deno.
