import type { StandardStrings } from "../.gen-ui/catalogs/standard/nsh/index.ts";
import { FIXTURES } from "../../examples/gallery/fixtures.ts";

export const STRINGS: StandardStrings = {
  noValue: "No value",
  aiInterpretation: "AI interpretation",
  dataAsOf: (asOf) => `Data as of ${asOf}`,
  status: { ready: "Ready", partial: "Partial", empty: "No data", degraded: "Degraded", failed: "Failed" },
  blockFailed: "This block could not be loaded",
  blockDegraded: "Part of this data is missing",
  retry: "Retry",
  cancel: "Cancel",
  upgradeRequired: "Update the app to view this content",
};

export interface Item {
  readonly component: string;
  readonly props: Record<string, unknown>;
  readonly snapshot: Record<string, any>;
  readonly status: "ready" | "degraded" | "failed";
}

const pascal = (wire: string) => wire.split("_").map((w) => w[0]!.toUpperCase() + w.slice(1)).join("");

/** One ready block per finance component, from the gallery's first fixture of it. */
const ready: Record<string, Item> = {};
for (const { component, props, snapshot } of Object.values(FIXTURES)) {
  const name = pascal(component);
  if (ready[name]) continue;
  ready[name] = { component: name, props: { ...props, title: `${name} title 42%` }, snapshot, status: "ready" };
}

const kpi = ready.KpiStrip!;
const blank = JSON.parse(JSON.stringify(kpi.snapshot));
blank.items[0].value = null;
blank.items[0].change = { value: null, unit: "percent" };

const trend = ready.RelativeTrend!;
const trailing = JSON.parse(JSON.stringify(trend.snapshot));
trailing.series[0].values[trailing.series[0].values.length - 1] = null;

const compare = ready.MetricCompare!;
const declared = (compare.snapshot.metrics as { id: string }[]).map((m) => m.id);

export const ITEMS: Readonly<Record<string, Item>> = {
  ...ready,
  kpi_missing: { ...kpi, snapshot: blank },
  /** A blank value with a reason sits in a row beside its info cue. */
  kpi_pending: { ...kpi, snapshot: { ...blank, missingReasons: { "/items/0/value": "pending" } } },
  kpi_degraded: { ...kpi, status: "degraded" },
  kpi_failed: { ...kpi, status: "failed" },
  /** The adapter derives degraded from a trailing null; the legend's change since the first date is then blank. */
  trend_missing: { ...trend, snapshot: trailing, status: "degraded" },
  /** The Bot names a metric the snapshot does not declare: the card draws only declared metrics. */
  compare_unknown: { ...compare, props: { ...compare.props, metrics: [declared[0], "made_up_metric"] } },
};
