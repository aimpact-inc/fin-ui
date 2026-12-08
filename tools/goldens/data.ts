import { plugin } from "bun";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const checkout = process.argv[2];
if (!checkout) {
  console.error("Usage: bun tools/goldens/data.ts <byok-sdk-checkout-path>");
  process.exit(1);
}

const financeDir = resolve(checkout, "examples/desktop-bot-app/nsh-app/src/features/conversation/finance");
const LOCALES = ["en", "zh-Hans", "zh-Hant"] as const;
let activeLocale: (typeof LOCALES)[number] = "en";

plugin({
  name: "nsh-data-golden-stub",
  setup(build) {
    build.module("nsh", () => ({
      exports: {
        batch: (fn: () => void) => fn(),
        locale: () => activeLocale,
        localeSettings: () => ({ languages: [activeLocale] }),
        signal: (initial: unknown) => {
          let current = initial;
          const accessor = () => current;
          accessor.set = (next: unknown) => { current = next; };
          return accessor;
        },
        Storage: { getItem: async () => null, setItem: async () => {} },
      },
      loader: "object",
    }));
    build.module("nsh/i18n", () => ({
      exports: {
        availableLocales: () => [...LOCALES],
        setLocale: () => {},
        t: (key: string) => key,
      },
      loader: "object",
    }));
    // widgets/data.ts imports the UI catalog for its non-finance tables.
    // Leave its dataTable builder intact and exclude the transitive view modules.
    build.onLoad({ filter: /[/\\]conversation[/\\]widgets[/\\]catalog\.ts$/ }, () => ({
      contents: `
        const unused = () => { throw new Error("unexpected UI catalog call"); };
        export { unused as componentName, unused as isBlock };
      `,
      loader: "js",
    }));
  },
});

const source = (name: string) => pathToFileURL(resolve(financeDir, name)).href;
const data = await import(source("data.ts"));
const { LABELS } = await import(source("labels.ts"));
const { FINANCE_FIXTURES, financeFixture } = await import(source("goldens.ts"));

type Entry = { input: unknown; output: unknown };
const cases = new Map<string, Entry[]>();
function add(helper: string, input: unknown, output: unknown) {
  const entries = cases.get(helper) ?? [];
  entries.push({ input, output });
  cases.set(helper, entries);
}

const units = ["one", "thousand", "ten_thousand", "million", "hundred_million"];
const nonAmountKinds = ["per_share", "percent", "ratio", "count", "days"];
const measures = [
  ...units.map((unit) => ({ kind: "amount", unit })),
  ...nonAmountKinds.map((kind) => ({ kind, unit: undefined })),
];

const sensitivity = financeFixture("valuation sensitivity");
const relative = financeFixture("six relative series");
if (sensitivity.component !== "valuation_sensitivity" || relative.component !== "relative_trend") {
  throw new Error("Unexpected type of a finance fixture");
}
const grid = sensitivity.snapshot;
const relativeCases = [
  [[100, 100.004], 1], [[100, 99.996], 1], [[1, 1.79769e306], 1],
  [[1e-10, 1e300], 1], [[1, -1e307], 1], [[100, 101], 1], [[100], 0],
  [[1, 1.0078125], 1], [[1, 0.9921875], 1], [[1, 2001.5], 1],
  [[100, null], 1], [[null, 100], 1], [[100], 1], [[], 0],
] as const;
for (const [values, index] of relativeCases) {
  add("rebased", { values, index }, data.rebased(values, index));
}
for (const [value, reference] of [
  [undefined, undefined], [null, grid.reference], [grid.reference!.value, grid.reference],
  [0, grid.reference], [1.0078125, { label: "Ref", value: 1 }],
  [1e300, { label: "Tiny", value: 1e-10 }], [1.79769e306, { label: "One", value: 1 }],
  [100, { label: "Zero", value: 0 }], [100, { label: "Negative", value: -1 }],
] as const) {
  add("reference_change", { value, reference }, data.referenceChange(value, reference));
}

const blankBase = grid.values.map((row: (number | null)[]) => [...row]);
const { row: baseRow, column: baseColumn } = grid.base;
blankBase[baseRow]![baseColumn] = null;
const view = (name: string, item: { component: string; props: object; snapshot: object }) => ({
  name, component: item.component, props: item.props, snapshot: item.snapshot,
});
const items = [
  ...FINANCE_FIXTURES.map((name: string) => view(name, financeFixture(name))),
  view("sensitivity with missing base value", { ...sensitivity, snapshot: { ...grid, values: blankBase } }),
  ...relativeCases.slice(0, 5).map(([values], index) =>
    view(`relative display edge ${index}`, {
      ...relative,
      props: { ...relative.props, title: "" },
      snapshot: {
        ...relative.snapshot,
        series: [{ name: "Gain", role: "subject", values }],
      },
    })
  ),
];
for (const item of items) {
  add("finance_missing_values", item, data.financeMissingValues(item));
}
for (const [snapshot, row, column] of [
  [grid, baseRow, baseColumn], [grid, baseRow, baseColumn + 1], [grid, baseRow + 1, baseColumn],
  [{ ...grid, base: undefined }, 0, 0],
] as const) {
  add("is_base_cell", { snapshot, row, column }, data.isBaseCell(snapshot, row, column));
}

for (const { kind, unit } of measures) {
  for (const value of [1234.5, null, undefined]) {
    const metric = { kind };
    add("metric_figure", { metric, unit, value }, data.metricFigure(metric, unit, value));
    if (value !== undefined) {
      const kpi = { id: kind, label: kind, kind, value };
      add("kpi_figure", { kpi, unit }, data.kpiFigure(kpi, unit));
    }
  }
}

for (const locale of LOCALES) {
  activeLocale = locale;
  for (const [name, helper, values] of [
    ["price_text", data.priceText, [0.0435, 1e-21, 12345.678, -123.45]],
    ["currency_text", data.currencyText, [500, 1_005, 1_234_000_000, -250_000_000]],
    ["count_text", data.countText, [950, 995000, 999999, 99999999]],
    ["percent_text", data.percentText, [1.23, -4]],
  ] as const) {
    for (const value of [...values, 0, -0, null, undefined, NaN, Infinity, -Infinity]) {
      add(name, { value, locale }, helper(value, locale));
    }
  }
  for (const periodType of ["FY", "H1"]) {
    const period = { periodType, periodEnd: "2025-12-31" };
    add("period_text", { period, locale }, data.periodText(period, locale));
  }
  for (const [values, index] of relativeCases) {
    add("relative_change", { values, index, locale }, data.relativeChange(values, index, locale));
  }
  for (const { kind, unit } of measures) {
    for (const change of [
      undefined,
      { unit: "abs", value: -1.2 },
      { unit: "percent", value: 1.23, vs: "FY2024" },
      { unit: "percent", value: null },
      ...(kind === "percent" ? [{ unit: "pp", value: 1.36 }] : []),
    ]) {
      const kpi = { id: kind, label: kind, kind, value: 1.2, change };
      add("kpi_change", { kpi, unit, locale }, data.kpiChange(kpi, unit, locale));
    }
    const snapshot = { ...grid, metric: { label: grid.metric.label, kind }, unit };
    for (const value of [1.23, null]) {
      add("cell_text", { snapshot, value, locale }, data.cellText(snapshot, value, locale));
    }
  }
  for (const kind of nonAmountKinds) {
    const axis = { label: "Assumption", kind, values: [1.23, 1234.5] };
    for (const value of axis.values) {
      add("axis_text", { axis, value, locale }, data.axisText(axis, value, locale));
    }
  }
  for (const item of items) {
    add("finance_tables", { item, locale }, data.financeTables(item, locale));
    if (item.component === "metric_table") {
      add("metric_table_model", { item, locale }, data.metricTableModel(item, locale));
    }
  }
  const {
    qualified, labelled, comparedWith, cellAsOf, changeSince, more, at, against, ...strings
  } = LABELS[locale];
  add("labels", { locale }, {
    ...strings,
    qualified: qualified("Revenue", "HKD"),
    labelled: ["", "42 ", "42\uFEFF", "42\u0085"].map((value) => labelled("Value", value)),
    comparedWith: comparedWith("FY2025"),
    cellAsOf: cellAsOf("2025-12-31"),
    changeSince: changeSince("2025-12-31"),
    more: more("3"),
    at: at("WACC 8%", "Growth 2%"),
    against: against("+12.3%", "Last close"),
  });
}

function stringify(entry: Entry) {
  return JSON.stringify(entry, (_key, value) => {
    if (typeof value !== "number") return value;
    if (Object.is(value, -0)) return "-0";
    return Number.isFinite(value) ? value : String(value);
  });
}

const outputDir = fileURLToPath(new URL("../../tests/fixtures/data/", import.meta.url));
mkdirSync(outputDir, { recursive: true });
for (const [name, entries] of cases) {
  writeFileSync(resolve(outputDir, `${name}.json`), `[\n  ${entries.map(stringify).join(",\n  ")}\n]\n`);
  console.log(`${name}: ${entries.length}`);
}
