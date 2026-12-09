# fin-ui

Finance components for [Native Shell (NSH)](https://github.com/huacnlee) apps, drawn and driven in Rust on desktop and mobile. fin-ui covers three kinds of finance work:

- **Research**: K-line charts, financial statements, valuation bands, figures formatted the way analysts read them.
- **Asset management**: allocation, holdings, performance, drawdown and attribution.
- **Quant**: return statistics, risk metrics, factor exposures, correlation and distribution views.

`src/core` is plain Rust with no NSH dependency, so every computation is tested with `cargo test`. `base`, `charts` and `cards` are the NSH components built on it.

## Status

0.2.0 is on crates.io. The API may still change before 1.0.

## Use

```sh
nsh add fin-ui
```

## Gallery

`examples/gallery` is a small NSH app that shows every component in the app theme the components expect (shadcn token
names plus `price-up` / `price-down`). Run it with `nsh run examples/gallery`.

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
