# fin-ui

Finance components for [Native Shell (NSH)](https://github.com/huacnlee) apps, drawn and driven in Rust on desktop and mobile. fin-ui covers three kinds of finance work:

- **Research**: K-line charts, financial statements, valuation bands, figures formatted the way analysts read them.
- **Asset management**: allocation, holdings, performance, drawdown and attribution.
- **Quant**: return statistics, risk metrics, factor exposures, correlation and distribution views.

`src/core` is plain Rust with no NSH dependency, so every computation is tested with `cargo test`. `base`, `charts` and `cards` are the NSH components built on it.

## Status

Pre-release. Nothing is published yet and the API will change.

## Use

```sh
nsh add fin-ui
```

## Gallery

`examples/gallery` is a small NSH app that shows every component in the app theme the components expect (shadcn token
names plus `price-up` / `price-down`). Run it with `nsh run examples/gallery`.

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
