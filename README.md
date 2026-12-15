# fin-ui

English | [简体中文](README.zh-CN.md)

Finance components for [Native Shell (NSH)](https://github.com/huacnlee) apps, drawn and driven in Rust on desktop and mobile. fin-ui covers three kinds of finance work:

- **Research**: K-line charts, financial statements, valuation bands, figures formatted the way analysts read them.
- **Asset management**: allocation, holdings, performance, drawdown and attribution.
- **Quant**: return statistics, risk metrics, factor exposures, correlation and distribution views.

`src/core` is plain Rust with no NSH dependency, so every computation is tested with `cargo test`. `base`, `charts` and `cards` are the NSH components built on it.

## Screenshots

Light theme, captured from the gallery components with English fixture data.

### Research

Quote header, intraday chart, net income bridge and P/E band for a single stock.

![Research: quote header, intraday price and volume, net income waterfall and P/E valuation band](docs/screenshots/research.en.png)

### Asset management

Portfolio summary, performance against a benchmark, allocation against target and a risk check.

![Asset management: portfolio summary, performance chart, allocation donut with targets and risk metrics](docs/screenshots/portfolio.en.png)

### Crypto market

Spot and perpetual quotes, funding rate history and cross-venue funding, and order book depth with liquidation bands.

![Crypto market: BTC and PEPE quotes, funding rate bars, funding heat map across venues and depth chart](docs/screenshots/crypto-market.en.png)

### Crypto trading

Open positions, account margin, trading signals, account performance with drawdown, long/short bias and token supply.

![Crypto trading: positions table, margin usage, signal list, account value chart, long/short gauge and ARB supply](docs/screenshots/crypto-trading.en.png)

### Options

T-shaped option chain around spot, Greeks and the volatility smile by expiry.

![Options: option chain with calls and puts around spot, Greeks table and volatility smile](docs/screenshots/options.en.png)

### Warrants and CBBCs

Warrant quote with gearing and break-even, a ranked warrant list, payoff scenarios and where CBBC call levels sit.

![Warrants and CBBCs: warrant quote card, ranked warrant table, payoff chart and CBBC call level ladder](docs/screenshots/warrants.en.png)

## Status

The crate is on crates.io. The API may still change before 1.0.

## Use

```sh
nsh add fin-ui
```

### NSH Design primitives

The `nsh-design` Cargo feature draws fin-ui's generic primitives (`Card`, `Badge` and the segmented control) with
[NSH Design](https://github.com/aimpact-inc/nsh-design)'s recipes, so they follow the app's control defaults:

```sh
nsh add fin-ui --features nsh-design
```

It is off by default, and the crate then has no dependency on NSH Design. Tables, price colors, missing values, dates and
the other finance-specific parts are fin-ui's own either way.

### Finance catalog for gen-ui

`fin-ui/catalog` exports `financeCatalog`, the NSH implementation of fin-ui's A2UI v1.0 finance catalog
(`aimpact-inc/fin-ui/finance/v1`) for gen-ui's `CatalogRegistry`. It ships only through the GitHub tag, with
`nsh-gen-ui` `v0.2.0` as its dependency; the crates.io crate carries the Rust components alone:

```sh
nsh add github:aimpact-inc/fin-ui --tag v0.5.0
```

```tsx
import { CatalogRegistry } from "nsh-gen-ui";
import { financeCatalog } from "fin-ui/catalog";

const registry = new CatalogRegistry();
registry.register(financeCatalog({ strings, locale: "en" }));
```

The Host side (catalog definition and domain adapters) is `@aimpact-inc/fin-ui-spec` on npm, below.

### Optional NSH Design cards

An app that already uses [NSH Design](https://github.com/aimpact-inc/nsh-design) can choose the finance block surface when registering its catalog.

```tsx
import { cardVariants } from "nsh-design";

const cardClass = cardVariants({ size: "sm", variant: "muted" });
registry.register(financeCatalog({ strings, locale: "en", cardClass }));
```

Omit `cardClass` for the built-in appearance. The host owns this class string. Keep it out of
model output and catalog JSON. The renderer keeps the same content, references and test IDs.
`cardClass` needs no Cargo feature and adds no dependency on NSH Design.

The [test host](catalog/test/App.tsx) switches between its own manifest and an official
preset at runtime. Keep the price direction and narrative colors in a separate token map and
pass it to `setTheme(designTheme("soft", domainTokens, brand))`. To restore the app
manifest use `setTheme(null)`. The catalog stays registered across these changes.

## Gallery

`examples/gallery` is a small NSH app that shows every component in the app theme the components expect (shadcn token
names plus `price-up` / `price-down`). Run it with `nsh run examples/gallery`.

Run `nsh run examples/gallery/KLine.tsx` for a full-window chart. On iOS and Android, `KLine` shows
crosshair, zoom and reset controls below the plot or beside it in a wide landscape layout. The controls
hide when the container is too small for 48-point targets. Set `tools={false}` to hide them or pass
`tools` to show them on desktop. `locale` sets their accessible names and tooltips.

Press the crosshair to inspect a close, then drag the chart to read another session. Zoom centers on the
pin when present. Rotating keeps the zoom relative to the chart width, within the bar-spacing limits.
Reset clears the pin and returns to the latest sessions. The embedding view owns safe-area padding.

## JS/TS contract package

`packages/fin-ui-spec` (`@aimpact-inc/fin-ui-spec`) is the snapshot wire contract for JS and TS consumers that do not run
NSH: JSON Schema for every snapshot, its enums and the display props, TypeScript types (`FinanceSnapshotMap`,
`FinancePropsMap`, `FinanceComponent`, ...), a validator with fin-ui's bounds and cross-field rules, and the finance
limits as `FIN_UI_LIMITS`. It has no dependencies. Its contract files are generated from `src/cards/spec`, and
`cargo test` fails when they are stale; regenerate them with:

```sh
FIN_UI_BLESS=1 cargo test --test spec_package
```

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
