import { mount, platform, safeArea, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { KLine, type KLineDrawing } from "fin-ui";
import { FIXTURES } from "./fixtures";
import "./palette";

const { subject, currency, bars, asOf } = FIXTURES["w04"]!.snapshot;

type Row = (typeof bars)[number];

/** Rows shown at first; the rest arrive as older pages when the oldest bar comes on screen. */
const FIRST = 60;
/** Rows in one older page. */
const PAGE = 30;
/** A tick moves the last close; every so many ticks a new session opens. */
const TICK_MS = 1000;
const TICKS_PER_BAR = 8;
/** The chart types and price scales the header steps through. */
const CHART_TYPES = ["candle", "hollowCandle", "ohlc", "line", "area", "heikinAshi"] as const;
const PRICE_SCALES = ["linear", "log", "percent"] as const;
/** The drawing tools the draw button steps through; `null` is off. */
const DRAW_TOOLS = [null, "trendLine", "horizontalLine", "rectangle", "fibRetracement", "text"] as const;

/** A trend line under the latest lows, a Fibonacci retracement of the last swing and a note: what an agent might draw. */
function demoDrawings(rows: readonly Row[]): KLineDrawing[] {
  const n = rows.length;
  if (n < 40) return [];
  const a = rows[n - 40]!;
  const b = rows[n - 8]!;
  const swing = rows.slice(n - 40);
  const high = swing.reduce((m, r) => ((r.high ?? r.close) > (m.high ?? m.close) ? r : m));
  const low = swing.reduce((m, r) => ((r.low ?? r.close) < (m.low ?? m.close) ? r : m));
  return [
    { id: "d1", kind: "trendLine" as const, points: [{ date: a.date, price: a.low ?? a.close }, { date: b.date, price: b.low ?? b.close }] },
    {
      id: "d2",
      kind: "fibRetracement" as const,
      points: [{ date: high.date, price: high.high ?? high.close }, { date: low.date, price: low.low ?? low.close }],
      color: 1,
    },
    { id: "d3", kind: "text" as const, points: [{ date: b.date, price: b.high ?? b.close }], text: "Agent note", color: 1 },
  ];
}

/** The weekday after `date` (`YYYY-MM-DD`), for the demo's made-up sessions. */
function nextSession(date: string): string {
  const d = new Date(`${date}T00:00:00Z`);
  do d.setUTCDate(d.getUTCDate() + 1);
  while (d.getUTCDay() === 0 || d.getUTCDay() === 6);
  return d.toISOString().slice(0, 10);
}

mount(() => {
  // A live feed in miniature: pages of history in front, ticks on the last bar, new bars at the end.
  let loaded = Math.max(0, bars.length - FIRST);
  const rows = signal<Row[]>(bars.slice(loaded));
  const live = signal(true);
  const chartType = signal(0);
  const priceScale = signal(0);
  // The chart hands back the reader's drawings; the app keeps them and passes them back.
  const drawings = signal(demoDrawings(bars));
  const tool = signal(0);
  const selected = signal<string | null>(null);
  let ticks = 0;

  setInterval(() => {
    if (!live()) return;
    const current = rows();
    const last = current[current.length - 1]!;
    ticks += 1;
    if (ticks % TICKS_PER_BAR === 0) {
      const open = last.close;
      rows.set([...current, { ...last, date: nextSession(last.date), open, high: open, low: open, close: open, volume: 0 }]);
      return;
    }
    const close = Math.round(last.close * (1 + (Math.random() - 0.5) * 0.004) * 100) / 100;
    const high = Math.max(last.high ?? close, close);
    const low = Math.min(last.low ?? close, close);
    const volume = (last.volume ?? 0) + Math.round(Math.random() * 200_000);
    rows.set([...current.slice(0, -1), { ...last, close, high, low, volume }]);
  }, TICK_MS);

  const loadOlder = () => {
    if (loaded === 0) return;
    const from = Math.max(0, loaded - PAGE);
    rows.set([...bars.slice(from, loaded), ...rows()]);
    loaded = from;
  };

  return (
    <View class="flex-1 bg-background" style={{
      paddingTop: safeArea().top, paddingBottom: safeArea().bottom,
      paddingLeft: safeArea().left, paddingRight: safeArea().right,
    }}>
      <View class="flex-row items-center justify-between px-3 py-2">
        <Text class="text-sm font-semibold text-foreground">{subject.code} · {currency}</Text>
        <View class="flex-row items-center gap-1">
          <Button class="rounded-md px-2 py-1" onPress={() => chartType.set((chartType() + 1) % CHART_TYPES.length)}>
            <Text class="text-xs text-muted-foreground">{CHART_TYPES[chartType()]}</Text>
          </Button>
          <Button class="rounded-md px-2 py-1" onPress={() => priceScale.set((priceScale() + 1) % PRICE_SCALES.length)}>
            <Text class="text-xs text-muted-foreground">{PRICE_SCALES[priceScale()]}</Text>
          </Button>
          <Button class="rounded-md px-2 py-1" onPress={() => tool.set((tool() + 1) % DRAW_TOOLS.length)}>
            <Text class="text-xs text-muted-foreground">{`draw: ${DRAW_TOOLS[tool()] ?? "off"}`}</Text>
          </Button>
          <Button class="rounded-md px-2 py-1" onPress={() => live.set(!live())}>
            <Text class="text-xs text-muted-foreground">{live() ? "Live · pause" : `Paused · as of ${asOf}`}</Text>
          </Button>
        </View>
      </View>
      <Text class="px-3 pb-1 text-xs text-muted-foreground">
        {`${drawings().length} drawings${selected() ? ` · ${selected()} selected` : ""}`}
      </Text>
      <KLine
        class="flex-1"
        data={rows()}
        onReachStart={loadOlder}
        chartType={CHART_TYPES[chartType()]}
        priceScale={PRICE_SCALES[priceScale()]}
        indicators={[{ name: "ma", params: [5, 10, 20] }, { name: "vol" }, { name: "macd" }, { name: "rsi", params: [6, 14] }]}
        tools={platform.desktop || undefined}
        accessibilityLabel="Price history"
        upClass="fill-price-up stroke-price-up"
        downClass="fill-price-down stroke-price-down"
        flatClass="fill-muted-foreground stroke-muted-foreground"
        lineClass="fill-chart-1 stroke-chart-1"
        drawings={drawings()}
        drawingTool={DRAW_TOOLS[tool()] ?? undefined}
        onDrawingsChange={(e) => drawings.set(e.drawings)}
        onDrawingSelect={(e) => selected.set(e.id ?? null)}
        onDrawingComplete={() => tool.set(0)}
        drawingClasses={["stroke-chart-2 fill-chart-2 text-chart-2", "stroke-chart-4 fill-chart-4 text-chart-4"]}
        seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
        gridClass="stroke-border"
        crosshairClass="stroke-muted-foreground"
        labelClass="text-xs text-muted-foreground"
        tagClass="bg-muted px-1 rounded-sm"
      />
    </View>
  );
});
