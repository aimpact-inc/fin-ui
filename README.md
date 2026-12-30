# fin-ui

English | [简体中文](README.zh-CN.md)

Finance components for [Native Shell (NSH)](https://github.com/longbridge/nsh) apps, drawn and driven in Rust on desktop and mobile. fin-ui covers four kinds of finance work:

- **Research**: K-line charts, financial statements, valuation bands, figures formatted the way analysts read them.
- **Asset management**: allocation, holdings, performance, drawdown and attribution.
- **Quant**: backtest reports, return statistics, risk metrics, factor exposures, correlation and distribution views.
- **Fixed income**: bond quotes, dealer books, credit heatmaps, maturity walls, yield curves, credit events and a price/YTM calculator built on pure-Rust `core::bonds` math.

`src/core` is plain Rust with no NSH dependency, so every computation is tested with `cargo test`. `base`, `charts` and `cards` are the NSH components built on it.

Component docs with previews are on the [fin-ui page of AiphaBee](https://aiphabee.com/developer/fin-ui), the Hong Kong stock research tool that maintains this library.

## Gallery

The [online gallery](https://aimpact-inc.github.io/nsh-gallery/#fin) runs the components themselves in your browser, compiled to WebAssembly from this
repository's `main`. The button in its header switches between English and Chinese, and the pages follow your
system's light or dark theme. The figures are sample data.

| Page | What it shows | Source |
| --- | --- | --- |
| [Workbench](https://aimpact-inc.github.io/nsh-gallery/#fin/workbench) | K-line chart with indicators, drawings, comparison, watchlist, order book and trades | [`Workbench.tsx`](examples/gallery/Workbench.tsx) |
| [Research](https://aimpact-inc.github.io/nsh-gallery/#fin/research) | Quote header, intraday chart, valuation band, peers, money flow, dividends and news | [`Research.tsx`](examples/gallery/Research.tsx) |
| [Portfolio](https://aimpact-inc.github.io/nsh-gallery/#fin/portfolio) | Allocation, holdings, performance, contribution, rebalancing, risk and yield curves | [`Portfolio.tsx`](examples/gallery/Portfolio.tsx) |
| [Backtest](https://aimpact-inc.github.io/nsh-gallery/#fin/backtest) | A strategy's headline figures, equity, drawdown and closed trades | [`Backtest.tsx`](examples/gallery/Backtest.tsx) |
| [Options](https://aimpact-inc.github.io/nsh-gallery/#fin/options) | Option chain, Greeks, volatility smile, open interest, gamma exposure and strategy payoff | [`Options.tsx`](examples/gallery/Options.tsx) |
| [Warrants](https://aimpact-inc.github.io/nsh-gallery/#fin/warrants) | Warrant and CBBC quotes, ranking, payoff, call levels and issuer volatility | [`Warrants.tsx`](examples/gallery/Warrants.tsx) |
| [Bonds](https://aimpact-inc.github.io/nsh-gallery/#fin/bonds) | Bond quotes, dealer books, price/YTM calculator, curves, credit heatmaps and new issues | [`Bonds.tsx`](examples/gallery/Bonds.tsx) |
| [Calendar](https://aimpact-inc.github.io/nsh-gallery/#fin/calendar) | Data releases, rate decisions and speeches by day | [`Calendar.tsx`](examples/gallery/Calendar.tsx) |
| [Tables](https://aimpact-inc.github.io/nsh-gallery/#fin/ledger) | Written tables and headline figures with no card around them | [`Ledger.tsx`](examples/gallery/Ledger.tsx) |
| [More components](https://aimpact-inc.github.io/nsh-gallery/#fin/all) | The finance catalog's charts and cards, crypto, radar, Sankey and the chart palettes | [`App.tsx`](examples/gallery/App.tsx) |

To run it as a native app, clone this repository and install the `nsh` CLI 0.12:

```sh
nsh run examples/gallery                 # More components, with the palette picker
nsh run examples/gallery/Workbench.tsx   # any other page by its file
```

`KLine.tsx` (a full-window chart with made-up ticks) and `WebSourced.tsx` (figures read on web pages) run only this way.
The pages are in Chinese on a device set to Chinese and in English on any other. The app theme the components expect,
shadcn token names plus `price-up` / `price-down`, is in [`nsh.json`](examples/gallery/nsh.json).

### [Research](https://aimpact-inc.github.io/nsh-gallery/#fin/research)

Quote header, intraday chart, net income bridge and P/E band for a single stock.

![Research: quote header, intraday price and volume, net income waterfall and P/E valuation band](docs/screenshots/research.en.png)

### [Asset management](https://aimpact-inc.github.io/nsh-gallery/#fin/portfolio)

Portfolio summary, performance against a benchmark, allocation against target and a risk check.

![Asset management: portfolio summary, performance chart, allocation donut with targets and risk metrics](docs/screenshots/portfolio.en.png)

### [Options](https://aimpact-inc.github.io/nsh-gallery/#fin/options)

T-shaped option chain around spot, Greeks and the volatility smile by expiry.

![Options: option chain with calls and puts around spot, Greeks table and volatility smile](docs/screenshots/options.en.png)

### [Warrants and CBBCs](https://aimpact-inc.github.io/nsh-gallery/#fin/warrants)

Warrant quote with gearing and break-even, a ranked warrant list, payoff scenarios and where CBBC call levels sit.

![Warrants and CBBCs: warrant quote card, ranked warrant table, payoff chart and CBBC call level ladder](docs/screenshots/warrants.en.png)

### [Crypto market](https://aimpact-inc.github.io/nsh-gallery/#fin/all)

Spot and perpetual quotes, funding rate history and cross-venue funding, and order book depth with liquidation bands.

![Crypto market: BTC and PEPE quotes, funding rate bars, funding heat map across venues and depth chart](docs/screenshots/crypto-market.en.png)

### [Crypto trading](https://aimpact-inc.github.io/nsh-gallery/#fin/all)

Open positions, account margin, trading signals, account performance with drawdown, long/short bias and token supply.

![Crypto trading: positions table, margin usage, signal list, account value chart, long/short gauge and ARB supply](docs/screenshots/crypto-trading.en.png)

## Status

fin-ui 0.12 is on crates.io and needs NSH 0.12; apps on NSH 0.11 stay on fin-ui 0.11. The API may still change before
1.0; the [releases](https://github.com/aimpact-inc/fin-ui/releases) list what breaks.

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

fin-ui's A2UI v1.0 finance catalog (`aimpact-inc/fin-ui/finance/v1`) draws through
[gen-ui](https://github.com/aimpact-inc/gen-ui) 0.10, from Rust or from TSX. `fin-ui-catalog` ships on crates.io and
from the GitHub repository; the TSX leaf catalog (`fin-ui/catalog`) installs from GitHub; the crates.io `fin-ui` crate
carries the components alone and does not depend on gen-ui. The tags up to `v0.5.0` hold the catalog for gen-ui 0.2.

A Rust app registers the `fin-ui-catalog` crate (`catalog/rust`) with `gen-ui-nsh`, without JS:

```toml
fin-ui-catalog = "0.12"
gen-ui-nsh = "0.10"
```

```rust
use fin_ui_catalog::{FinanceCatalogOptions, finance_catalog, finance_catalog_definition};
use gen_ui_nsh::{CatalogRegistryHandle, gen_ui_surface};

let registry = CatalogRegistryHandle::with_standard();
registry.with_mut(|r| {
    r.register_native_catalog(finance_catalog_definition(), finance_catalog(FinanceCatalogOptions::default()))
})?;
gen_ui_surface().catalog_registry_id(Some(registry.id()))
```

`FinanceCatalogOptions` sets the locale, the price convention and the event link origins that may open; the surface
supplies the strings, the card class, `on_open_link` and `render_fallback`. To switch them, register the catalog with
the new options in a second registry and give the surface its ID. A snapshot that does not decode returns `Err` to the
surface, which draws `render_fallback` (or the default failed block) and emits a `COMPONENT_ERROR` diagnostic.

A TSX app registers `fin-ui/catalog` as a leaf catalog:

```tsx
import { GenUiSurface, HybridCatalogRegistry } from "nsh-gen-ui";
import { financeCatalog } from "fin-ui/catalog";

const registry = new HybridCatalogRegistry().registerLeafCatalog(financeCatalog({ strings, locale: "en" }));
<GenUiSurface botId={botId} itemKey={itemKey} surface={surface} catalogRegistry={registry} strings={strings} />
```

An option given as a getter over a signal (`get locale() { return locale(); }`) switches the cards on screen. A snapshot
that does not decode draws the surface's `renderFallback` in its block. Event links open through `openLink`, for the
origins in `allowedOrigins`.

Every snapshot may name its data `source` ("HKEX filings"): both registrations draw it as a "Source: …" line
(`SourceLine`) beside the as-of line. `FigureChip` is one verified figure on one line (what it is of, its value, its
move with ▲/▼ and sign in the reader's price colors, its time) with no card frame or title; screen readers hear one
sentence. Used directly, `<FigureChip pressable onPress={…} />` is a button that opens what the app decides.
`StatementSankey` draws one period's flows between the lines of a statement as a Sankey, such as revenue into costs
and profit: the snapshot names its lines, their tones and the links, so the card names none itself. A link may not
flow back into a line it came from, and no line sends out more than flows into it, except the line the flow starts
at. `SectorMap` lists sectors in the tool's rank order as a one-column heatmap: each row is shaded by its price change
around zero in the theme's `heat-low` / `heat-high` tokens and labelled with its signed net inflow (`Banks ·
+12.3亿`); a blank figure stays blank, and the reasons the tool gave follow the map. `SecuritySummary` is a security's
profile, no price: its name in the catalog's language (a snapshot carries `en`,
`zhHans` and `zhHant`; zh-HK reads `zhHant`), symbol, exchange, market and currency. Its frame's subject line uses the
same name; `securityName(names, locale)` gives it to an app.

The Host side (catalog definition and domain adapters) is `@aimpact-inc/fin-ui-spec` on npm, below.

### Web-sourced figures

A second catalog, `aimpact-inc/fin-ui/finance-web/v1`, is for figures that a model read on public web pages. Its one
component, `WebSourced`, holds a KPI strip, a metric table, a statement chart or a peer comparison and draws it with the
same code. Above the drawing it always writes "From the web · not verified", the sites, the data date and the capture
date. Under the drawing, each figure opens the words of the page, the page's own name for the row, the digits as printed
(`32.47 cents → CNY 0.3247`) and the address.

- **It is not part of the finance catalog.** For a renderer that does not declare it, the gen-ui Host replaces the block
  with an upgrade notice; the renderer itself never draws a block of a catalog it does not know. A Rust app registers
  `web_sourced_catalog` beside `finance_catalog`; a TSX app registers `webSourcedCatalog`.
- **The snapshot carries its evidence.** `WebSourcedSnapshot` has one view, how the page prints each figure (`figures`),
  the quotes of each date and currency (`citations`), the `quotes` and the `sources`. A figure without page wording or a
  quote is refused, not drawn.
- **The Host does the checking.** fin-ui checks only that the evidence is complete. The Host that read the page checks
  that each quote is on it and computes each figure from its digits and scale.
- **An address is a link only when the app opens it.** Give its origin in `allowed_origins` / `allowedOrigins`, or `*`
  for an app that opens any page in a panel of its own. In print an address is always text.

`renderWebSourcedSvg` draws a view for print, with the mark and the numbered pages in the image. `webSourcedTables` gives
the view's table, one row per figure with its status, wording, dates, quote and address, and the pages, for CSV,
Markdown and `metric_table`, which has no drawing.

### Optional NSH Design cards

An app that already uses [NSH Design](https://github.com/aimpact-inc/nsh-design) can choose the finance block surface when registering its catalog.

```tsx
import { cardVariants } from "nsh-design";

const cardClass = cardVariants({ size: "sm", variant: "muted" });
registry.registerLeafCatalog(financeCatalog({ strings, locale: "en", cardClass }));
```

Omit `cardClass` for the built-in appearance. The host owns this class string. Keep it out of
model output and catalog JSON. The renderer keeps the same content, references and test IDs.
`cardClass` needs no Cargo feature and adds no dependency on NSH Design.

The [test host](catalog/test/App.tsx) switches between its own manifest and an official
preset at runtime. Keep the price direction and narrative colors in a separate token map and
pass it to `setTheme(designTheme("soft", domainTokens, brand))`. To restore the app
manifest use `setTheme(null)`. The catalog stays registered across these changes.

## Component notes

`RadarChart` puts several measures of one or more subjects on spokes around a center, such as a portfolio's factor
exposures against its benchmark: `axes` lists the spokes (at least three, each with an optional `max` at the outer ring,
the largest value on that spoke by default) and `series` gives each subject's values in axis order. Series take the
chart colors in turn; screen readers hear each series with its values unless the chart has an `accessibilityLabel`.

`GammaExposure` reads an option chain's gamma exposure: how much the delta of its open contracts, in currency, changes
when the underlying moves 1%, by strike and expiry on a heatmap. It takes the snapshot `OptionChain` takes, with the
contract's `multiplier` and optional `ratePercent` and `dividendYieldPercent`, and works out the gammas from the implied
volatilities. Above the grid it names the net, the strikes with the most call and put exposure (the walls) and the price
at which the net changes sign. Calls count as positive and puts as negative, the usual assumption that dealers hold the
calls and are short the puts; open interest does not say who holds what. A cell whose quote lacks an implied volatility,
an open interest or time to expiry is blank and out of every figure, and a line under the grid counts them. The grid
shows the 15 strikes nearest the spot; the figures count them all.

`BacktestReport` reads a strategy's backtest top to bottom: headline figures, the account's equity against its starting
capital over its drawdown, and the closed trades, newest first, ten to a page. The app's engine gives the daily equity
and the trades; fin-ui computes the rest. Net profit, maximum drawdown and the Sharpe ratio (no risk-free rate,
annualized by `periodsPerYear`: 252 for a stock market, 365 for one that never closes) come from the equity, open
positions included. Win rate, profit factor and the average win and loss count closed trades. Pressing a trade sends
`onTradeSelect` with its `id`, or `null` to clear it; hand it back as `selected` to shade its days on the curve, or take
the reader to its bars on a `KLine`.

`EconomicCalendar` lists data releases, rate decisions and speeches by day, each with its importance and its released,
forecast and previous figures; a switch keeps the important ones. The snapshot's `events` may come in any order: they are
sorted by `date` and `time`, both in the `timeZone` the card names, and one without a `time` leads its day. `kind` and
`unit` decide how an event's figures are written. A released figure that has a forecast says how far it came from it, in
plain ink rather than a rise's or a fall's color, since whether more is good depends on the figure.

## Ledger tables

`LedgerTable` and `LedgerFigures` set written text for reading, straight on the page with no card around it. Their
cells are strings, so an app can use them for content that no data tool verified; the finance cards keep taking
snapshots.

```tsx
import { LedgerFigures, LedgerTable } from "fin-ui";

<LedgerFigures items={[{ label: "10-year yield", value: "5.04%", note: "4.19% in January" }]} />
<LedgerTable
  label="Cash and debt"
  columns={[{ label: "Company" }, { label: "Free cash flow", align: "end" }, { label: "Note" }]}
  rows={[["NVIDIA", "+$43.8bn", "Receivables have doubled since January"]]}
/>
```

Columns share the width by what they hold and long text wraps. A ledger never scrolls sideways: where its columns do
not fit, each row becomes an entry with its cells under one another. A ledger whose headers are all blank (label and
value pairs) draws no header row.

## Chart palettes

Charts read their colors from the app's theme by name: `chart-1` to `chart-5` for series and lines, and `heat-low` /
`heat-high` for heatmap fills. A `Heatmap` in a theme without the two heat tokens shows a notice that names them
instead of its grid. `chartPalette(name)` returns a built-in set of all seven as a `{ light, dark }` token map:
`starlight` (blue series, blue to starlight-yellow heatmaps; the default), `violet_teal`, `violet_blue` and `slate`.
In each palette, every series color reaches 4.5:1 on a white or `#222221` card. Lay a palette over the app's own
tokens and pass the result to `setTheme`; the app keeps its primary, surfaces and price colors.

```tsx
import { setTheme } from "nsh";
import { chartPalette } from "fin-ui";
import manifest from "./nsh.json";

const { theme, light, dark } = manifest.theme.cssVars;
const colors = chartPalette("starlight");
setTheme({ cssVars: { theme, light: { ...light, ...colors.light }, dark: { ...dark, ...colors.dark } } });
```

## K-line chart

`KLine` is the chart, `KLineToolbar` its toolbar, and the [Workbench](https://aimpact-inc.github.io/nsh-gallery/#fin/workbench) puts them together with a
watchlist, an order book, trades and an agent.

Run `nsh run examples/gallery/KLine.tsx` for a full-window chart. On iOS and Android, `KLine` shows
crosshair, zoom and reset controls below the plot or beside it in a wide landscape layout. The controls
hide when the container is too small for 48-point targets. Set `tools={false}` to hide them or pass
`tools` to show them on desktop. `locale` sets their accessible names and tooltips.

Press the crosshair to inspect a close, then drag the chart to read another session. Zoom centers on the
pin when present. Rotating keeps the zoom relative to the chart width, within the bar-spacing limits.
Reset clears the pin and returns to the latest sessions. The embedding view owns safe-area padding.

`data` can change while the chart shows it. A tick on the last bar, a new bar, or a page of older bars in front keeps
the reader's place and zoom, and the chart scrolls new bars in while the newest one is on screen. Any other data (a
new symbol or period) starts over. `onReachStart` fires with the oldest bar's `date` when that bar comes on screen,
once for each length of `data`: load an older page then and put it in front. The gallery's `KLine.tsx` does both with
made-up ticks.

`indicators` lists the studies to draw, each a `name` with optional `params`, for example
`[{ name: "ma", params: [5, 10, 20] }, { name: "boll" }, { name: "macd" }, { name: "rsi", params: [6, 14] }]`.
Names are `ma`, `ema`, `sma`, `boll`, `bbi`, `sar`, `avp`, `macd`, `rsi`, `kdj`, `bias`, `brar`, `cci`, `dmi`, `cr`,
`psy`, `dma`, `trix`, `obv`, `vr`, `wr`, `mtm`, `emv`, `ao`, `roc`, `pvt` and `vol`: all 27 of KLineChart's built-ins.
MA, EMA, SMA, BOLL, BBI, SAR (a dot per bar) and AVP draw on the price pane, VOL adds averages to the volume pane, and
every other one gets its own pane below in the order given (AO as a histogram). They compute as KLineChart's built-ins do, with the same defaults; AVP
weights each close by its volume, since the bars carry no turnover. A missing or invalid parameter falls back to the
usual default. When `indicators` is set it replaces `overlay`, `indicator` and the
volume averages.

`chartType` sets how the price pane draws the sessions: `candle` (default), `hollowCandle`, `ohlc`, `line`, `area` or
`heikinAshi`. Line and area charts take `lineClass`, and the area's fill is drawn faint. Heikin-Ashi smooths only the
candles: indicators, the last price, the legend and the crosshair keep the real prices. `priceScale` spaces the price
axis: `linear` (default), `log`, where equal ratios take equal heights (a series with a price at or below zero stays
linear), or `percent`, which labels the axis, the last price and the crosshair's tag as the change from the first
visible close.

An app or an agent changes the `indicators` list with `applyKLineCommand(indicators, command, data)`, exported from `fin-ui`. The
command is `{ op, name?, params?, last? }`: `list`, `add`, `update`, `remove`, `clear`, or `compute`, which reads an
indicator's values over `data` without changing what shows. Commands check parameters strictly and never throw: the
result is `{ ok, indicators, catalog?, lines?, dates?, error? }`, where `indicators` is the list to hand back to the
chart and `error` is `{ code, message }`. `kLineCommandSchema()` returns the command's JSON schema, built from the
indicator catalog, to register as an agent's tool; `@aimpact-inc/fin-ui-spec` ships the same file as
`kline-command.schema.json`.

`drawings` puts drawings on the price pane: `trendLine`, `ray`, `extendedLine`, `horizontalLine`, `horizontalRay`,
`verticalLine`, `parallelChannel`, `rectangle`, `fibRetracement`, `priceRange`, `riskReward` and `text`. `riskReward`
plans a trade: its entry, target and stop in that order, the gain tinted in `upClass` and the loss in `downClass`, with
the reward for each unit of risk (`R/R 2.00`); a target above the entry is a long, one below it a short. Each is
`{ id, kind, points, text?, color?, locked?, source? }`, with its points on bars' dates, so it stays on them as the
chart pans, zooms and loads more bars. `color` picks one of `drawingClasses`, such as
`stroke-chart-2 fill-chart-2 text-chart-2`. An agent changes the list with
`applyKLineDrawingCommand(drawings, command, data)`: `list` (every drawing with its readings, such as where a trend line
reaches the last bar, and the kinds), `add`, `update`, `remove` or `clear`. What it adds is marked `source: "agent"`, a
locked drawing changes only in the update that unlocks it, and `clear` keeps locked drawings. Like the indicator
command, it never throws: the result is `{ ok, drawings, id?, readings?, kinds?, error? }`.
`kLineDrawingCommandSchema()` returns its JSON schema; `@aimpact-inc/fin-ui-spec` ships it as
`kline-drawing-command.schema.json`.

The reader draws too. Set `drawingTool` to a kind and a tap or click places each point, or a drag places two at once;
the tool stays on until the app clears it, often in `onDrawingComplete`. With no tool, a press on a drawing selects it
(`onDrawingSelect`) and shows its handles, a drag moves it or one of its points, Escape lets go of it and Delete removes
it; a locked drawing selects but does not move. Each change arrives as `onDrawingsChange` with the whole list, to keep
and pass back as `drawings`, so the reader's and the agent's drawings are one list.

`KLineToolbar` is the workbench's toolbar: a button for each of the app's `periods`, and menus for the chart type and
price scale with the volume pane and the high and low labels, the indicators by pane, the drawing tools by group, and More (clear the drawings, reset
the chart). It keeps no state. The app holds `settings` (`{ chartType, priceScale, volume, extremes, period?, indicators? }`) and
`drawingTool`, passes them to `KLine` and back to the toolbar, and changes them from `onSettingsChange`,
`onPeriodChange` (load that period's bars), `onDrawingToolChange` and `onClearDrawings`. An agent changes the same
settings with `applyKLineViewCommand(settings, command, periods)`: `get`, `setChartType`, `setPriceScale`,
`setPeriod` (one of `periods`, or `unknownPeriod`), `setVolume`, `setExtremes` and `reset`, which keeps the period. It never throws:
the result is `{ ok, settings, periods?, error? }`. `kLineViewCommandSchema()` returns its JSON schema;
`@aimpact-inc/fin-ui-spec` ships it as `kline-view-command.schema.json`. To keep the settings between visits, save
them as JSON in the app's storage and read them back with `restoreKLineSettings(saved, periods)`: each field is checked
on its own, so a chart type, period or indicator the chart no longer accepts takes its default, is listed in `dropped`,
and the rest are kept. `examples/gallery/Workbench.tsx` puts the toolbar, the chart and an agent's three commands
together.

Three marks help the reader place the bars. A `markers` entry with `risk: true` is a risk note (a trading halt, a
warning flag), a square under the bar's low in `riskClass`, a neutral color. `extremes` labels the highest high and the
lowest low on screen beside their wicks, with a dashed level across the price pane on a chart at least 480 points
wide; it follows the settings' `extremes`, which the toolbar and `setExtremes` turn on and off. `adjustmentCutoff` takes
the date the price adjustment stops at and draws a dashed line between the bar before it and the bar on or after it,
labeled `Adj. cutoff`. The levels, the line and their labels take `referenceClass`.

`volumeProfile` draws how much traded at each price among the bars on screen, as 24 rows of bars from the price pane's
right edge behind the candles, in `volumeProfileClass`. The busiest price, the point of control, is the strongest and is
named (`POC 43.55`); the rows around it that together hold 70% of the volume, the value area, are stronger than the
rest. It follows a pan and a zoom. A bar does not say at which prices it traded, so its volume is spread evenly from its
low to its high: the shorter the bars' period, the closer the profile. `renderKLineSvg` does not draw it yet.

More also has Screenshot, and the toolbar ends with a full-screen button. NSH cannot capture what a canvas paints, so
`onScreenshot` asks the app for a picture and `renderKLineSvg(data, settings, drawings, view, options)` makes one: the
same bars, settings and drawings as one self-contained SVG, over the sessions `view` names (`{ session?, from?, to?,
height? }`) at the `options` of `renderChartSvg`. `KLine`'s `onRangeChange` sends the oldest and newest dates on screen
as the reader pans and zooms, so passing them as `from` and `to` pictures what the reader sees. The app saves the SVG,
or turns it into a PNG where it needs one; an agent can call it to show what it drew. `onFullscreenChange` asks to fill
the window or to leave: the app keeps `fullscreen`, hands it back to the toolbar and lays the workbench out to fill its
window, without making the chart again. On desktop it can also make the window full screen (`nsh/desktop`'s
`toggleFullScreen`).

Beside the chart, `<KLineWatchlist items={…} selected={symbol} onSelect={…} />` lists the symbols the reader follows,
each with its last price, its change to hundredths of a percent and a sparkline of its `closes`; pressing one sends
`onSelect` with its symbol, for the app to load its bars and hand it back as `selected`. `<KLineTradeTape trades={…} />`
shows the latest trades, oldest first as they stream in, newest at the top, a buy's price in a rise's color and a sell's
in a fall's; `rows`, `priceDecimals` and `quantityDecimals` set how many and how they read. With `OrderBook` for the
book, they make the workbench's side panels; the gallery's Workbench keeps each symbol's drawings apart and shows the
panels only when the window is wide.

`compares` draws up to four other instruments over the price as lines, each `{ name, data }` with `data`'s `date` and
`close` (the bars the app already has will do), in `compareClasses` such as `stroke-chart-3 text-chart-3`. Every line
starts at the first close on screen and moves as its instrument did since, and starts over as the reader pans, so it
answers "which did better over this stretch"; the legend gives each one's change. Use it with `priceScale` `percent`,
where the axis reads those changes. A day the other market was shut keeps its last close, and a line ends at its last
point. `renderKLineSvg` does not draw compared instruments.

Several charts link through the app. `onRangeChange` and `onCrosshairChange` tell it the dates a chart shows and the
date under its crosshair; handing them to the other charts as `linkedRange` (`{ from, to }`) and `linkedCrosshair`
makes them show the same stretch and put their crosshair on their last bar on or before that date, whatever their
symbol or period. A chart that takes a linked range or crosshair sends nothing back, so charts linked both ways do not
echo. `KLineToolbar`'s `layouts` (such as `[1, 2, 4]`) adds a menu for how many charts to lay out; it sends
`onLayoutChange` and shows `layout` checked. The gallery's Workbench lays out two side by side or four in a grid.

## Static projection

`renderChartSvg(item, options)` (Rust `cards::print::render_chart_svg`) draws a catalog item's view as one
self-contained SVG: literal colors, no classes, no `id`s, every text escaped. Use it where NSH does not run or cannot
capture what a canvas paints: print documents, shared report pages, email. It covers sixteen of the seventeen catalog
components: the eight charts (`statement_sankey` and `sector_map` among them), the seven cards (`kpi_strip`, `metric_compare`,
`shareholding`, `change_list`, `event_timeline`, `valuation_sensitivity`, `security_summary`) and the one-line
`figure_chip`. `metric_table` is a table on screen too, so its projection is its `financeTables`, the Data table every
component has. A snapshot that names its `source` ends its SVG, and gives each of its Data tables, the same "Source: …"
line the catalog draws beside the as-of line on screen.

A card is drawn whole: `event_timeline` writes every event, not the screen's first three, and a figure the tool left
blank stays blank with its reason written under it, since paper has no cue to press. Pass the app's tokens in
`palette` (`foreground`, `mutedForeground`, `border`, `muted`, `chart`, `priceUp`, `priceDown`, `heatLow`,
`heatHigh`); CSS variables work when the SVG is inlined in a page that defines them. A printed `sector_map` writes each
change beside its swatch, not on it, since the SVG cannot know the page behind a translucent fill. An empty list (no events, no movers) throws: print the Data
table's empty message instead.

`packages/fin-ui-static` (`@aimpact-inc/fin-ui-static`) ships the same projection to apps that do not run NSH: this
code compiled to a WebAssembly module with no imports, and a small loader. It also carries the workbench's
`renderKLineSvg`, so a web page or a server can picture a K-line chart, with its indicators and drawings, without NSH.
See its README.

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
