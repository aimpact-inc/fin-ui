import { expect, test } from "nsh/test";
import {
  applyKLineCommand,
  applyKLineDrawingCommand,
  applyKLineViewCommand,
  chartPalette,
  countText,
  currencyText,
  figureValue,
  financeLabels,
  financeMissingValues,
  financeTables,
  formatChange,
  formatDifference,
  formatFigure,
  formatPercentChange,
  kLineCommandSchema,
  kLineDrawingCommandSchema,
  kLineViewCommandSchema,
  metricFigure,
  percentText,
  periodText,
  priceText,
  qualifiedLabel,
  rebased,
  relativeChange,
  renderChartSvg,
  restoreKLineSettings,
  type FinanceItem,
} from "fin-ui";
import { FIXTURES } from "./fixtures";

test("formatter exports match fin-ui rules", () => {
  expect(formatFigure({ kind: "amount", unit: "one", value: 1.5e12 }, "zh-Hans")).toBe("1.5万亿");
  expect(formatFigure({ kind: "amount", unit: "trillion", value: 1.5 }, "zh-HK")).toBe("1.5萬億");
  expect(formatFigure({ kind: "percent", value: 0.004 }, "en")).toBe("<0.01%");
  expect(formatFigure({ kind: "percent", value: -0.004 }, "en")).toBe("−<0.01%");
  expect(formatFigure({ kind: "amount", unit: "million", value: null }, "en")).toBe("");

  expect(formatDifference({ kind: "percent", current: 1.2, previous: 1.1 }, "en")).toEqual({
    direction: "up",
    text: "▲ +0.1 pp",
  });
  expect(formatPercentChange(1.23)).toEqual({ direction: "up", text: "▲ +1.23%" });
  expect(formatPercentChange(undefined)).toEqual({ direction: null, text: "" });
  expect(formatChange({ kind: "percent" }, -2, "pp", "zh-Hans")).toEqual({
    direction: "down",
    text: "▼ −2 个百分点",
  });

  expect(formatFigure({ kind: "bps", value: 25 }, "en")).toBe("25 bp");
  expect(formatFigure({ kind: "bps", value: -5.5 }, "zh-Hans")).toBe("−5.5 bp");
  expect(formatFigure({ kind: "bps", value: null }, "en")).toBe("");

  expect(formatDifference({ kind: "bps", current: 185, previous: 172.5 }, "en")).toEqual({
    direction: "up",
    text: "▲ +12.5 bp",
  });
  expect(formatDifference({ kind: "bps", current: 168.5, previous: 172.5 }, "zh-Hans")).toEqual({
    direction: "down",
    text: "▼ −4 bp",
  });
  expect(formatDifference({ kind: "bps", current: 180, previous: 180 }, "zh-HK")).toEqual({
    direction: "flat",
    text: "• ±0 bp",
  });
  expect(formatChange({ kind: "bps" }, -7.5, "abs", "en")).toEqual({
    direction: "down",
    text: "▼ −7.5 bp",
  });

  expect(figureValue({ kind: "amount", unit: "hundred_million", value: 1.5 })).toBe(150_000_000);
  expect(figureValue({ kind: "bps", value: 25.5 })).toBe(25.5);
  expect(figureValue({ kind: "percent", value: null })).toBeNull();
  expect(() => formatFigure({ kind: "unknown", value: null } as never, "en")).toThrow();
});

test("data helper exports handle periods, scales, rebasing and tables", () => {
  expect(metricFigure({ kind: "amount" }, "million", 1234)).toEqual({
    kind: "amount",
    unit: "million",
    value: 1234,
  });
  expect(formatFigure(metricFigure({ kind: "percent" }, undefined, 0.004), "en")).toBe("<0.01%");
  expect(() => metricFigure({ kind: "amount" }, undefined, 1)).toThrow();

  expect(priceText(12345.678, "en")).toBe("12,345.678");
  expect(currencyText(1.5e12, "zh-Hans")).toBe("1.5万亿");
  expect(countText(999_999, "en")).toBe("1M");
  expect(percentText(0.004, "en")).toBe("<0.01%");

  expect(periodText({ periodType: "TTM", periodEnd: "2026-09-30" }, "zh-HK")).toBe("過去十二個月 2026-09-30");
  // StatementPeriod carries extra `metrics` fields and must still pass.
  expect(periodText(FIXTURES["w02"]!.snapshot.periods[0], "zh-Hans")).toBe("财年 2025-12-31");

  expect(rebased([100, 112.5], 1)).toEqual({ value: 12.5 });
  expect(rebased([1e-10, 1e300], 1)).toEqual({ value: null, outOfRange: "up" });
  expect(relativeChange([100, 112.5], 1, "en")).toEqual({ direction: "up", text: "▲ +12.5%" });
  expect(relativeChange([1e-10, 1e300], 1, "zh-HK")).toEqual({ direction: "up", text: "▲ + 超出範圍" });

  // Extra Host envelope fields are accepted alongside `{ component, props, snapshot }`.
  const w01 = { kind: "widget", specVersion: 1, id: "w01", rev: 1, ...FIXTURES["w01"]! } as FinanceItem;
  const tables = financeTables(w01, "en");
  expect(tables).toHaveLength(1);
  expect(tables[0]!.title).toBe("FY2025 vs FY2024 · Income statement · HKD");
  expect(tables[0]!.rows[0]![0]!.value).toBeUndefined();
  expect(tables[0]!.rows[0]![1]!.value).toBe(48_210_000_000);

  expect(financeMissingValues(FIXTURES["w06"]! as FinanceItem)).toBe(3);
  expect(financeMissingValues(w01)).toBe(0);
});

test("label exports expose localized chrome and qualified labels", () => {
  const hk = financeLabels("zh-HK");
  expect(hk.components.price_chart).toBe("股價");
  expect(hk.reports.income_statement).toBe("損益表");
  expect(hk.periods.TTM).toBe("過去十二個月");
  expect(hk.periods["9M"]).toBe("首九個月");
  expect(hk.events.insider).toBe("權益披露");
  expect(hk.columns.close).toBe("收市");
  expect(hk.columns.revenue).toBe("收益");
  expect(hk.columns.parentNetIncome).toBe("股東應佔溢利");
  expect(hk.benchmark).toBe("基準");

  expect(qualifiedLabel("Revenue", "HKD", "en")).toBe("Revenue (HKD)");
  expect(qualifiedLabel("收益", "HKD", "zh-HK")).toBe("收益（HKD）");
});

test("renderChartSvg draws the charts and cards as self-contained SVG and throws for metric_table", () => {
  // Typed without a cast: the catalog's props and the component's props must not share a TS name.
  const figure: FinanceItem = {
    component: "figure_chip",
    props: {},
    snapshot: { asOf: "2026-11-27", label: "Last close", value: 41.85, kind: "per_share", currency: "HKD" },
  };
  expect(renderChartSvg(figure, { locale: "en" }).includes(">41.85 HKD</text>")).toBe(true);
  const profile: FinanceItem = {
    component: "security_summary",
    props: {},
    snapshot: {
      asOf: "2026-11-27",
      symbol: "HBLH",
      names: { en: "Harbour Lighthouse Holdings", zhHans: "港湾灯塔控股", zhHant: "港灣燈塔控股" },
      exchange: "HKEX",
      market: "Main Board",
      currency: "HKD",
    },
  };
  expect(renderChartSvg(profile, { locale: "zh-Hant" }).includes(">港灣燈塔控股</text>")).toBe(true);
  const flows: FinanceItem = {
    component: "statement_sankey",
    props: {},
    snapshot: {
      asOf: "2026-03-27",
      subject: { code: "HBLH", name: "Harbour Lighthouse Holdings" },
      currency: "HKD",
      unit: "million",
      template: "non_bank",
      period: { periodEnd: "2025-12-31", periodType: "FY" },
      nodes: [{ id: "revenue", label: "Revenue" }, { id: "profit", label: "Profit", tone: "accent" }],
      links: [{ source: "revenue", target: "profit", value: 120 }],
    },
  };
  expect(renderChartSvg(flows, { locale: "en" }).includes(">Profit</text>")).toBe(true);
  const sectors: FinanceItem = {
    component: "sector_map",
    props: {},
    snapshot: {
      asOf: "2026-11-27",
      currency: "HKD",
      unit: "hundred_million",
      sectors: [{ name: "Banks", changePercent: 1.23, netInflow: null }],
      missingReasons: { "/sectors/0/netInflow": "not_disclosed" },
    },
  };
  expect(renderChartSvg(sectors, { locale: "en", palette: { heatHigh: "#123456" } }).includes('fill="#123456"')).toBe(true);
  for (const id of [
    "w01", "w02", "w03", "w04", "w05", "w06", "w07", "w08", "w11", "w14", "figure", "security summary", "statement sankey", "sector map",
  ]) {
    const svg = renderChartSvg(FIXTURES[id]! as FinanceItem, { locale: "en" });
    expect(svg.startsWith('<svg xmlns="http://www.w3.org/2000/svg"')).toBe(true);
    expect(svg.endsWith("</svg>")).toBe(true);
  }

  // Axis and bar labels are fin-ui's own figures.
  const price = renderChartSvg(FIXTURES["w05"]! as FinanceItem, { locale: "en", width: 480 });
  expect(price.includes(">2026-03-23</text>")).toBe(true);
  expect(price.includes(`>${priceText(40, "en")}</text>`)).toBe(true);
  const statement = renderChartSvg(FIXTURES["w02"]! as FinanceItem, {
    locale: "zh-Hans",
    palette: { chart: ["#111", "#222", "#333", "#444", "#555"], background: "#fff" },
    label: "A & B",
  });
  expect(statement.includes(`>${formatFigure({ kind: "amount", unit: "million", value: 48_210 }, "zh-Hans")}</text>`)).toBe(true);
  expect(statement.includes('fill="#111"')).toBe(true);
  expect(statement.includes('aria-label="A &amp; B"')).toBe(true);

  // Paper writes every event, not the screen's first three.
  const events = renderChartSvg(FIXTURES["w11"]! as FinanceItem, { locale: "en", palette: { muted: "#eee" } });
  for (const event of FIXTURES["w11"]!.snapshot.events as { title: string }[]) {
    expect(events.includes(`>${event.title}</text>`)).toBe(true);
  }
  expect(events.includes('fill="#eee"')).toBe(true);

  // metric_table is a table on screen too: its projection is its financeTables.
  expect(() => renderChartSvg(FIXTURES["w09"]! as FinanceItem, { locale: "en" })).toThrow();
  expect(() => renderChartSvg(FIXTURES["w05"]! as FinanceItem, { locale: "en", width: 10 })).toThrow();
  expect(() =>
    renderChartSvg(FIXTURES["w05"]! as FinanceItem, { locale: "en", palette: { chart: ["#111"] } }),
  ).toThrow();
});

test("chart palettes are token maps for setTheme", () => {
  const starlight = chartPalette("starlight");
  expect(Object.keys(starlight.light)).toEqual(["chart-1", "chart-2", "chart-3", "chart-4", "chart-5", "heat-low", "heat-high"]);
  expect(Object.keys(starlight.dark)).toEqual(Object.keys(starlight.light));
  expect(starlight.light["heat-high"]).toBe("#f2b705");
  expect(chartPalette("slate").dark["chart-1"]).toBe("#8fb0ff");
});

test("applyKLineCommand changes the indicator list and reads values for an agent", () => {
  const data = Array.from({ length: 30 }, (_, i) => ({
    date: `2026-11-${String(i + 1).padStart(2, "0")}`,
    open: 100 + i,
    high: 101 + i,
    low: 99 + i,
    close: 100.5 + i,
    volume: 1000 + i,
  }));
  const shown = [{ name: "ma" as const, params: [5, 10] }];

  const added = applyKLineCommand(shown, { op: "add", name: "macd" }, data);
  expect(added.ok).toBe(true);
  expect(added.indicators).toEqual([
    { name: "ma", params: [5, 10] },
    { name: "macd", params: [12, 26, 9] },
  ]);

  const again = applyKLineCommand(added.indicators, { op: "add", name: "macd" }, data);
  expect(again.ok).toBe(false);
  expect(again.error?.code).toBe("alreadyShown");
  expect(again.indicators).toEqual(added.indicators);

  const bad = applyKLineCommand(shown, { op: "update", name: "ma", params: [0] }, data);
  expect(bad.error?.code).toBe("badParams");

  const unknown = applyKLineCommand(shown, { op: "add", name: "zigzag" } as never, data);
  expect(unknown.error?.code).toBe("badCommand");

  const ma = applyKLineCommand(shown, { op: "compute", name: "ma", last: 3 }, data);
  expect(ma.dates).toEqual(["2026-11-28", "2026-11-29", "2026-11-30"]);
  expect(ma.lines?.map((l: { label: string }) => l.label)).toEqual(["MA5", "MA10"]);
  // Closes rise by 1 a day, so the 5-day mean trails the close by 2.
  expect(ma.lines?.[0].values).toEqual([125.5, 126.5, 127.5]);

  const list = applyKLineCommand(shown, { op: "list" }, data);
  expect(list.catalog?.map((c: { name: string }) => c.name)).toEqual([
    "ma", "ema", "sma", "boll", "bbi", "sar", "avp", "macd", "rsi", "kdj",
    "bias", "brar", "cci", "dmi", "cr", "psy", "dma", "trix", "obv", "vr", "wr", "mtm", "emv", "ao", "roc", "pvt",
    "vol",
  ]);
  expect(list.catalog?.[3].params.map((p: { name: string }) => p.name)).toEqual(["period", "multiplier"]);
  expect(list.catalog?.[5].params.map((p: { name: string }) => p.name)).toEqual([
    "startPercent", "stepPercent", "maxPercent",
  ]);

  const sar = applyKLineCommand(shown, { op: "compute", name: "sar", last: 2 }, data);
  expect(sar.lines?.map((l: { label: string }) => l.label)).toEqual(["SAR"]);
  expect(sar.lines?.[0].values.length).toBe(2);

  const dmi = applyKLineCommand(shown, { op: "compute", name: "dmi", params: [5, 3], last: 1 }, data);
  expect(dmi.lines?.map((l: { label: string }) => l.label)).toEqual(["PDI", "MDI", "ADX", "ADXR"]);
  const wr = applyKLineCommand(shown, { op: "compute", name: "wr", params: [6, 10], last: 1 }, data);
  expect(wr.lines?.map((l: { label: string }) => l.label)).toEqual(["WR6", "WR10"]);

  const schema = JSON.parse(kLineCommandSchema());
  expect(schema.required).toEqual(["op"]);
});

test("applyKLineDrawingCommand draws on the chart for an agent and reads the drawings back", () => {
  const data = Array.from({ length: 30 }, (_, i) => ({
    date: `2026-11-${String(i + 1).padStart(2, "0")}`,
    open: 100 + i,
    high: 101 + i,
    low: 99 + i,
    close: 100.5 + i,
  }));

  const ray = applyKLineDrawingCommand(
    [],
    { op: "add", kind: "ray", points: [{ date: "2026-11-01", price: 100 }, { date: "2026-11-11", price: 110 }] },
    data,
  );
  expect(ray.ok).toBe(true);
  expect(ray.id).toBe("d1");
  expect(ray.drawings[0]).toEqual({
    id: "d1",
    kind: "ray",
    points: [{ date: "2026-11-01", price: 100 }, { date: "2026-11-11", price: 110 }],
    color: 0,
    locked: false,
    source: "agent",
  });

  const level = applyKLineDrawingCommand(ray.drawings, { op: "add", kind: "horizontalLine", points: [{ price: 120 }], text: "Resistance", color: 1 }, data);
  expect(level.id).toBe("d2");

  // The ray rises 1 a bar, so it reaches the 30th bar at 129.
  const list = applyKLineDrawingCommand(level.drawings, { op: "list" }, data);
  expect(list.readings).toEqual([
    { id: "d1", values: [{ label: "atLast", value: 129 }] },
    { id: "d2", values: [{ label: "price", value: 120 }] },
  ]);
  expect(list.kinds?.length).toBe(11);

  const locked = applyKLineDrawingCommand(level.drawings, { op: "update", id: "d2", locked: true }, data);
  const refused = applyKLineDrawingCommand(locked.drawings, { op: "remove", id: "d2" }, data);
  expect(refused.error?.code).toBe("locked");
  const cleared = applyKLineDrawingCommand(locked.drawings, { op: "clear" }, data);
  expect(cleared.drawings.map((d: { id: string }) => d.id)).toEqual(["d2"]);

  const missing = applyKLineDrawingCommand([], { op: "add", kind: "trendLine", points: [{ date: "2026-12-25", price: 1 }, { date: "2026-11-02", price: 2 }] }, data);
  expect(missing.error?.code).toBe("noBar");
  const unknown = applyKLineDrawingCommand([], { op: "add", kind: "pitchfork", points: [] } as never, data);
  expect(unknown.error?.code).toBe("badCommand");

  const schema = JSON.parse(kLineDrawingCommandSchema());
  expect(schema.properties.kind.enum).toContain("fibRetracement");
});

test("applyKLineViewCommand changes how the chart looks for an agent", () => {
  const periods = ["1D", "1W"];
  const start = restoreKLineSettings(null, periods).settings;
  expect(start).toEqual({
    chartType: "candle", priceScale: "linear", volume: true, extremes: true, indicators: [{ name: "ma", params: null }],
  });

  const area = applyKLineViewCommand(start, { op: "setChartType", chartType: "area" }, periods);
  expect(area.ok).toBe(true);
  expect(area.settings.chartType).toBe("area");
  const week = applyKLineViewCommand(area.settings, { op: "setPeriod", period: "1W" }, periods);
  expect(week.settings.period).toBe("1W");
  const plain = applyKLineViewCommand(week.settings, { op: "setExtremes", extremes: false }, periods);
  expect(plain.settings.extremes).toBe(false);
  const got = applyKLineViewCommand(week.settings, { op: "get" }, periods);
  expect(got.periods).toEqual(periods);

  const hour = applyKLineViewCommand(week.settings, { op: "setPeriod", period: "1h" }, periods);
  expect(hour.ok).toBe(false);
  expect(hour.error?.code).toBe("unknownPeriod");
  expect(hour.settings).toEqual(week.settings);
  const renko = applyKLineViewCommand(start, { op: "setChartType", chartType: "renko" } as never, periods);
  expect(renko.error?.code).toBe("badCommand");

  const reset = applyKLineViewCommand(week.settings, { op: "reset" }, periods);
  expect(reset.settings).toEqual({ ...start, period: "1W" });

  const restored = restoreKLineSettings(
    { chartType: "ohlc", priceScale: "log", period: "4h", indicators: [{ name: "rsi", params: [14] }, { name: "zigzag" }] },
    periods,
  );
  expect(restored.settings).toEqual({
    chartType: "ohlc", priceScale: "log", volume: true, extremes: true, indicators: [{ name: "rsi", params: [14] }],
  });
  expect(restored.dropped.map((d: { field: string }) => d.field)).toEqual(["period", "indicators"]);

  const schema = JSON.parse(kLineViewCommandSchema());
  expect(schema.properties.op.enum).toContain("setPriceScale");
});
