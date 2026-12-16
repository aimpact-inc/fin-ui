import type { StandardStringsInput } from "nsh-gen-ui/standard";
import { FIXTURES } from "../../examples/gallery/fixtures.ts";

export const STRINGS = {
  noValue: "No value",
  aiInterpretation: "AI interpretation",
  dataAsOf: (asOf: string) => `Data as of ${asOf}`,
  status: { ready: "Ready", partial: "Partial", empty: "No data", degraded: "Degraded", failed: "Failed" },
  blockFailed: "This block could not be loaded",
  blockDegraded: "Part of this data is missing",
  retry: "Retry",
  cancel: "Cancel",
  upgradeRequired: "Update the app to view this content",
} satisfies StandardStringsInput;

/** Whether the catalog draws `component` in a card frame: every component but the one-line figure chip. */
export const framed = (component: string) => component !== "FigureChip";

export interface Item {
  readonly component: string;
  readonly props: Record<string, unknown>;
  readonly snapshot: Record<string, any>;
  readonly status: "ready" | "degraded" | "failed" | "broken";
}

const pascal = (wire: string) => wire.split("_").map((w) => w[0]!.toUpperCase() + w.slice(1)).join("");

/** One ready block per finance component, from the gallery's first fixture of it. */
const ready: Record<string, Item> = {};
for (const { component, props, snapshot } of Object.values(FIXTURES)) {
  const name = pascal(component);
  if (ready[name]) continue;
  // The figure chip has no frame, so it takes no title.
  const title = name === "FigureChip" ? {} : { title: `${name} title 42%` };
  ready[name] = { component: name, props: { ...props, ...title }, snapshot, status: "ready" };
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
  /** fin-ui's card refuses a snapshot its spec type does not decode: the host's fallback draws instead. */
  kpi_broken: { ...kpi, snapshot: { ...kpi.snapshot, items: "not a list" }, status: "broken" },
  /** The adapter derives degraded from a trailing null; the legend's change since the first date is then blank. */
  trend_missing: { ...trend, snapshot: trailing, status: "degraded" },
  /** The Bot names a metric the snapshot does not declare: the card draws only declared metrics. */
  compare_unknown: { ...compare, props: { ...compare.props, metrics: [declared[0], "made_up_metric"] } },
};
