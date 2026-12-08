import { plugin } from "bun";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const checkoutArg = process.argv[2];
if (!checkoutArg) {
  console.error("Usage: bun tools/goldens/format.ts <byok-sdk-checkout-path>");
  process.exit(1);
}

const checkoutRoot = resolve(checkoutArg);
const formatModulePath = resolve(
  checkoutRoot,
  "examples/desktop-bot-app/nsh-app/src/features/conversation/finance/format.ts",
);

let activeLocale = "en";

// Stub NSH runtime modules in memory so the byok-sdk checkout stays untouched and needs no bun install.
plugin({
  name: "nsh-golden-stub",
  setup(build) {
    build.module("nsh", () => ({
      exports: {
        batch: (fn: () => void) => fn(),
        locale: () => activeLocale,
        localeSettings: () => ({ languages: [activeLocale] }),
        signal: (initial: unknown) => {
          let current = initial;
          const accessor = () => current;
          accessor.set = (next: unknown) => {
            current = next;
          };
          return accessor;
        },
        Storage: {
          getItem: async () => null,
          setItem: async () => {},
        },
      },
      loader: "object",
    }));
    build.module("nsh/i18n", () => ({
      exports: {
        availableLocales: () => ["en", "zh-Hans", "zh-Hant"],
        setLocale: (loc: string | null) => {
          if (loc) activeLocale = loc;
        },
        t: (key: string) => key,
      },
      loader: "object",
    }));
  },
});

type Locale = "en" | "zh-Hans" | "zh-Hant";
type AmountUnit = "one" | "thousand" | "ten_thousand" | "million" | "hundred_million";
type NonAmountKind = "per_share" | "percent" | "ratio" | "count" | "days";
type Measure =
  | { readonly kind: "amount"; readonly unit: AmountUnit }
  | { readonly kind: NonAmountKind; readonly unit?: never };
type FigureValue = number | null | undefined;
type Figure = Measure & { readonly value: FigureValue };
type Comparison = Measure & { readonly current: FigureValue; readonly previous: FigureValue };
type ChangeUnit = "percent" | "pp" | "abs";
interface Delta {
  readonly direction: "up" | "down" | "flat" | null;
  readonly text: string;
}

interface FormatModule {
  figureValue: (figure: Figure) => number | undefined;
  formatFigure: (figure: Figure, locale: Locale) => string;
  formatDifference: (comparison: Comparison, locale: Locale) => Delta;
  formatPercentChange: (value: FigureValue) => Delta;
  formatChange: (measure: Measure, value: FigureValue, unit: ChangeUnit, locale: Locale) => Delta;
}

const fmt = (await import(pathToFileURL(formatModulePath).href)) as FormatModule;

type JsonNumber = number | "-0" | "NaN" | "Infinity" | "-Infinity" | null;

function encodeNumber(value: FigureValue): JsonNumber {
  if (value === null || value === undefined) return null;
  if (Number.isNaN(value)) return "NaN";
  if (value === Infinity) return "Infinity";
  if (value === -Infinity) return "-Infinity";
  if (Object.is(value, -0)) return "-0";
  return value;
}

function measureFields(measure: Measure): { kind: string; unit?: AmountUnit } {
  return measure.kind === "amount" ? { kind: measure.kind, unit: measure.unit } : { kind: measure.kind };
}

interface GoldenEntry {
  readonly input: Record<string, unknown>;
  readonly output: unknown;
}

const LOCALES: readonly Locale[] = ["en", "zh-Hans", "zh-Hant"];
const AMOUNT_UNITS: readonly AmountUnit[] = ["one", "thousand", "ten_thousand", "million", "hundred_million"];
const NON_AMOUNT_KINDS: readonly NonAmountKind[] = ["per_share", "percent", "ratio", "count", "days"];
const CHANGE_UNITS: readonly ChangeUnit[] = ["percent", "pp", "abs"];

const entries: GoldenEntry[] = [];
const seen = new Set<string>();

function record(input: Record<string, unknown>, output: unknown): void {
  const key = JSON.stringify(input);
  if (seen.has(key)) return;
  seen.add(key);
  entries.push({ input, output });
}

function addFigure(figure: Figure, locales: readonly Locale[] = LOCALES): void {
  for (const locale of locales) {
    activeLocale = locale;
    const output = fmt.formatFigure(figure, locale);
    record(
      {
        fn: "formatFigure",
        ...measureFields(figure),
        value: encodeNumber(figure.value),
        locale,
      },
      output,
    );
  }
}

function addFigureValue(figure: Figure): void {
  activeLocale = "en";
  const output = fmt.figureValue(figure);
  record(
    {
      fn: "figureValue",
      ...measureFields(figure),
      value: encodeNumber(figure.value),
    },
    encodeNumber(output),
  );
}

function addDifference(comparison: Comparison, locales: readonly Locale[] = LOCALES): void {
  for (const locale of locales) {
    activeLocale = locale;
    const output = fmt.formatDifference(comparison, locale);
    record(
      {
        fn: "formatDifference",
        ...measureFields(comparison),
        current: encodeNumber(comparison.current),
        previous: encodeNumber(comparison.previous),
        locale,
      },
      output,
    );
  }
}

function addPercentChange(value: FigureValue): void {
  activeLocale = "en";
  const output = fmt.formatPercentChange(value);
  record(
    {
      fn: "formatPercentChange",
      value: encodeNumber(value),
    },
    output,
  );
}

function addChange(measure: Measure, value: FigureValue, changeUnit: ChangeUnit, locales: readonly Locale[] = LOCALES): void {
  for (const locale of locales) {
    activeLocale = locale;
    const output = fmt.formatChange(measure, value, changeUnit, locale);
    record(
      {
        fn: "formatChange",
        ...measureFields(measure),
        value: encodeNumber(value),
        changeUnit,
        locale,
      },
      output,
    );
  }
}

// 1. Every case from format.test.ts
addFigure({ kind: "amount", value: 500, unit: "one" });
addFigure({ kind: "amount", value: 5, unit: "thousand" });
addFigure({ kind: "amount", value: 2.5, unit: "ten_thousand" });
addFigure({ kind: "amount", value: 1234, unit: "million" });
addFigure({ kind: "amount", value: 15000, unit: "hundred_million" });
addFigure({ kind: "amount", value: -250, unit: "million" });
addFigure({ kind: "amount", value: 1.005, unit: "thousand" });

addFigure({ kind: "count", value: 950 });
addFigure({ kind: "count", value: 995000 });
addFigure({ kind: "count", value: 999999 });
addFigure({ kind: "count", value: 99999999 });

addFigure({ kind: "per_share", value: 0.0435 });
addFigure({ kind: "per_share", value: 1e-21 });
addFigure({ kind: "per_share", value: 12345.678 });
addFigure({ kind: "percent", value: 1.23 });
addFigure({ kind: "ratio", value: 23.456 });
addFigure({ kind: "days", value: 45 });

addFigure({ kind: "amount", value: null, unit: "million" });
addFigure({ kind: "percent", value: undefined });
addDifference({ kind: "percent", current: null, previous: 1.1 });
addDifference({ kind: "percent", current: 1.2, previous: null });
addPercentChange(undefined);
addPercentChange(null);

addPercentChange(1.23);
addPercentChange(-4);
addPercentChange(-0);

addDifference({ kind: "percent", current: 10, previous: 12 });
addDifference({ kind: "amount", current: 1250, previous: 1000, unit: "million" });
addDifference({ kind: "percent", current: 1.2, previous: 1.1 });
addDifference({ kind: "per_share", current: 1000.2, previous: 1000.1 });
addDifference({ kind: "per_share", current: 0.0002, previous: 0.0001 });
addDifference({ kind: "per_share", current: 1.5e-7, previous: 1e-7 });
addDifference({ kind: "percent", current: 1e-101, previous: 0 });
addDifference({ kind: "percent", current: 1e-101, previous: 1e-101 });

// 2. Zero, -0, negative, missing, NaN, Infinity, -Infinity across all kinds and units
const coreSpecialValues: readonly FigureValue[] = [
  0,
  -0,
  1,
  -1,
  null,
  NaN,
  Infinity,
  -Infinity,
];

for (const unit of AMOUNT_UNITS) {
  for (const value of [...coreSpecialValues, 1.005, -1.005, 1.5, -1.5, 999.995, 1e12, 1e306, Number.MAX_VALUE]) {
    addFigure({ kind: "amount", unit, value });
    addFigureValue({ kind: "amount", unit, value });
  }
}

for (const kind of NON_AMOUNT_KINDS) {
  for (const value of [
    ...coreSpecialValues,
    0.1 + 0.2,
    -12345.678,
    1e-6,
    1e-7,
    1e-100,
    1e-101,
    1e-308,
    Number.MIN_VALUE,
    -Number.MIN_VALUE,
    Number.EPSILON,
    Math.pow(2, 53),
    Math.pow(2, 55),
    Math.pow(2, 60),
    9.999999999999998e20,
    1e21,
    1.5e21,
    1e30,
    Number.MAX_VALUE,
    -Number.MAX_VALUE,
  ]) {
    addFigure({ kind, value });
    addFigureValue({ kind, value });
  }
}

// 3. Rounding at .5 boundaries and scale-promotion boundaries
const roundingBoundaryValues: readonly number[] = [
  // Exact binary64 .5 / .x25 / .x75 ties (distinguishes half-away-from-zero vs half-to-even)
  1125,
  1375,
  1625,
  1875,
  -1125,
  -1625,
  11250,
  13750,
  16250,
  18750,
  1125000,
  1625000,
  112500000,
  162500000,
  // Decimal .xx5 values whose exact binary64 lies slightly below or above
  1005,
  1015,
  2675,
  35855,
  10050,
  26750,
  // Scale promotion thresholds across K / M / B / T and 万 / 亿
  999,
  999.994,
  999.995,
  999.999,
  1000,
  9994,
  9995,
  9999,
  9999.994,
  9999.995,
  9999.999,
  10000,
  999994,
  999994.999,
  999995,
  1000000,
  99994999,
  99995000,
  99999994,
  99999995,
  100000000,
  999994999,
  999995000,
  999999999,
  1000000000,
  999994999999,
  999995000000,
  999999999999,
  1000000000000,
  // toPrecision(15) exact halfway ties
  1000000000000005,
  1000000000000015,
  1000000000000025,
  1000000000000035,
  999999999999999.5,
  999999999999998.5,
  999999999999997.5,
  99999999999999.5,
];

function nextFloat(x: number, delta: number): number {
  const buf = new ArrayBuffer(8);
  const view = new DataView(buf);
  view.setFloat64(0, x);
  view.setBigUint64(0, view.getBigUint64(0) + BigInt(delta));
  return view.getFloat64(0);
}

// IEEE 754 ULP boundaries around powers of 10, 1e21 toFixed cutoff, and normal/subnormal transition
const ulpBoundaryValues: readonly number[] = [
  nextFloat(1, -1),
  nextFloat(1, 1),
  nextFloat(10, -1),
  nextFloat(1e3, -1),
  nextFloat(1e3, 1),
  nextFloat(1e4, -1),
  nextFloat(1e6, -1),
  nextFloat(1e8, -1),
  nextFloat(1e9, -1),
  nextFloat(1e12, -1),
  nextFloat(1e21, -1),
  nextFloat(1e21, 1),
  2.2250738585072014e-308, // smallest positive normal f64
  nextFloat(2.2250738585072014e-308, -1), // largest subnormal f64
];

for (const value of [...roundingBoundaryValues, ...ulpBoundaryValues]) {
  addFigure({ kind: "count", value });
  addFigure({ kind: "amount", unit: "one", value });
  addFigureValue({ kind: "amount", unit: "one", value });
}
for (const value of ulpBoundaryValues) {
  addFigure({ kind: "per_share", value });
}
// Amount multiplication that stays finite before toPrecision(15) and overflows to Infinity after
addFigure({ kind: "amount", unit: "hundred_million", value: 1.797693134862315e300 });
addFigure({ kind: "amount", unit: "hundred_million", value: -1.797693134862315e300 });
addFigureValue({ kind: "amount", unit: "hundred_million", value: 1.797693134862315e300 });
addFigureValue({ kind: "amount", unit: "hundred_million", value: -1.797693134862315e300 });

// 4. formatDifference edge cases across measures, signs, precision limits, and non-finite inputs
const differencePairs: readonly (readonly [FigureValue, FigureValue])[] = [
  [0, 0],
  [-0, 0],
  [0, -0],
  [0.3, 0.1],
  [0.1, 0.3],
  [2.5, 0],
  [0, 2.5],
  [1.125, 0],
  [1.625, 0],
  [1e-100, 0],
  [0, 1e-100],
  [1e-100, 1e-100],
  [1e-101, 0],
  [0, 1e-101],
  [1e25, 1e24],
  [1e25, 0.1],
  [Number.MAX_VALUE, -Number.MAX_VALUE],
  [NaN, 1],
  [1, NaN],
  [Infinity, 1],
  [1, Infinity],
  [Infinity, Infinity],
  [null, null],
];

for (const [current, previous] of differencePairs) {
  addDifference({ kind: "percent", current, previous });
  addDifference({ kind: "per_share", current, previous });
  addDifference({ kind: "amount", unit: "thousand", current, previous });
}
for (const unit of AMOUNT_UNITS) {
  addDifference({ kind: "amount", unit, current: 2.5, previous: 1.25 });
  addDifference({ kind: "amount", unit, current: 1.25, previous: 2.5 });
}
addDifference({ kind: "ratio", current: 25.5, previous: 20.25 });
addDifference({ kind: "count", current: 1_500_000, previous: 500_001 });
addDifference({ kind: "days", current: 30, previous: 45 });

// 5. formatPercentChange edge cases
for (const value of [
  0,
  -0,
  0.0001,
  -0.0001,
  12.3456789,
  -12.3456789,
  1000000,
  -1000000,
  1e-21,
  1e21,
  Number.MIN_VALUE,
  Number.MAX_VALUE,
  NaN,
  Infinity,
  -Infinity,
  null,
]) {
  addPercentChange(value);
}

// 6. formatChange across all ChangeUnits, representative measures, values, and locales
const changeMeasures: readonly Measure[] = [
  { kind: "amount", unit: "one" },
  { kind: "amount", unit: "thousand" },
  { kind: "amount", unit: "ten_thousand" },
  { kind: "amount", unit: "million" },
  { kind: "amount", unit: "hundred_million" },
  { kind: "per_share" },
  { kind: "percent" },
  { kind: "ratio" },
  { kind: "count" },
  { kind: "days" },
];
const changeValues: readonly FigureValue[] = [0, -0, 1.23, -4.5, 1125, -999999, null, NaN, Infinity, -Infinity];

for (const measure of changeMeasures) {
  for (const changeUnit of CHANGE_UNITS) {
    for (const value of changeValues) {
      addChange(measure, value, changeUnit);
    }
  }
}

const scriptDir = dirname(fileURLToPath(import.meta.url));
const outPath = resolve(scriptDir, "../../tests/fixtures/format.json");
mkdirSync(dirname(outPath), { recursive: true });
const lines = entries.map((entry) => `  ${JSON.stringify(entry)}`);
writeFileSync(outPath, `[\n${lines.join(",\n")}\n]\n`, "utf8");
console.log(`Wrote ${entries.length} golden cases to ${outPath}`);
