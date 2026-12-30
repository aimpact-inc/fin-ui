import { mount, safeArea, signal, Text, View, windowSize } from "nsh";
import { Button } from "nsh/base";
import {
  applyKLineCommand, applyKLineDrawingCommand, applyKLineViewCommand, KLine, KLineToolbar, KLineTradeTape,
  KLineWatchlist, OrderBook, renderKLineSvg, restoreKLineSettings,
  type KLineChartType, type KLineDrawing, type KLineDrawingKind, type KLineMarker, type KLinePriceScale, type KLineSettings,
  type KLineTrade,
  type KLineWatchItem, type OrderBookSnapshot,
} from "fin-ui";
import { FIXTURES } from "./fixtures";
import { downClass, locale, t, upClass } from "./language";
import "./palette";

const { subject, currency, bars: BARS } = FIXTURES["w04"]!.snapshot;
type Bar = { date: string; open: number; high: number; low: number; close: number; volume: number };

/**
 * The watchlist. The fixture has one stock's bars, so the other two are stand-ins made from them: scaled, and bent by
 * a slow wave so their lines differ.
 */
const SYMBOLS: { symbol: string; name: string; scale: number; bend: number }[] = [
  { symbol: subject.code, name: t(subject.name, "港湾灯塔控股"), scale: 1, bend: 0 },
  { symbol: "HBPT", name: t("Harbour Port Group", "港湾港口集团"), scale: 0.62, bend: 0.06 },
  { symbol: "LHTX", name: t("Lighthouse Telecom", "灯塔电讯"), scale: 1.8, bend: -0.05 },
];
const round = (v: number) => Math.round(v * 100) / 100;
const BARS_BY: Record<string, Bar[]> = Object.fromEntries(SYMBOLS.map(({ symbol, scale, bend }) => [
  symbol,
  (BARS as Bar[]).map((b, i) => {
    const k = scale * (1 + bend * Math.sin(i / 9));
    return { ...b, open: round(b.open * k), high: round(b.high * k), low: round(b.low * k), close: round(b.close * k) };
  }),
]));
const WATCH: KLineWatchItem[] = SYMBOLS.map(({ symbol, name }) => {
  const bars = BARS_BY[symbol]!;
  const [prev, last] = [bars[bars.length - 2]!.close, bars[bars.length - 1]!.close];
  return { symbol, name, last, changePercent: ((last - prev) / prev) * 100, closes: bars.slice(-30).map((b) => b.close) };
});

/** The book and the tape around a symbol's last close, as a quote feed would send them, a tick of 0.01 apart. */
const book = (symbol: string): OrderBookSnapshot => {
  const last = BARS_BY[symbol]!.at(-1)!.close;
  const level = (i: number, side: number) => ({
    price: round(last + side * (0.01 + 0.01 * i)),
    quantity: 2_000 + 1_300 * ((i * 7 + (side > 0 ? 3 : 0)) % 5),
  });
  return {
    asOf: "2026-11-27T08:00:00Z",
    pair: { base: symbol, quote: currency, venue: "HKEX", contract: "spot" },
    priceDigits: 6,
    baseDecimals: 0,
    quoteDecimals: 2,
    bids: Array.from({ length: 10 }, (_, i) => level(i, -1)),
    asks: Array.from({ length: 10 }, (_, i) => level(i, 1)),
  };
};
const trades = (symbol: string): KLineTrade[] => {
  const last = BARS_BY[symbol]!.at(-1)!.close;
  return Array.from({ length: 40 }, (_, i) => ({
    time: `15:${String(20 + Math.floor(i / 2)).padStart(2, "0")}:${String((i * 17) % 60).padStart(2, "0")}`,
    price: round(last + 0.01 * ((i % 5) - 2)),
    quantity: 400 * (1 + ((i * 3) % 7)),
    side: i % 3 === 0 ? "sell" : "buy",
  }));
};

/** The periods the app offers. The fixture has daily bars only, so the others show a slice of them as a stand-in. */
const PERIODS = ["1D", "1W", "1M"];
const SLICE: Record<string, number> = { "1D": BARS.length, "1W": 120, "1M": 60 };

/**
 * What a previous visit saved, as an app would read it from its storage: the chart type and the indicators come back,
 * and the scale it saved is one the chart does not know, so that field alone takes its default.
 */
const SAVED = JSON.stringify({
  chartType: "hollowCandle",
  priceScale: "cubic",
  volume: true,
  period: "1D",
  indicators: [{ name: "ma", params: [5, 20] }, { name: "macd" }],
});

/** A dividend, and a risk note the way an exchange's trading halt would come in. */
const MARKERS: KLineMarker[] = [
  { date: "2026-09-21", event: "dividend", label: t("Div 0.85", "派息 0.85") },
  { date: "2026-10-20", risk: true, label: t("Halt", "停牌") },
];

/** The bars before this date are adjusted for the split on it. */
const ADJUSTED_TO = "2026-10-13";

/** The chart type and the scale as the status line names them: the settings' own values in English. */
const TYPE_ZH: Record<KLineChartType, string> = {
  candle: "蜡烛图", hollowCandle: "空心蜡烛", ohlc: "美国线", line: "折线", area: "面积图", heikinAshi: "平均K线",
};
const SCALE_ZH: Record<KLinePriceScale, string> = { linear: "普通坐标", log: "对数坐标", percent: "百分比坐标" };

mount(() => {
  const restored = restoreKLineSettings(JSON.parse(SAVED), PERIODS);
  const settings = signal<KLineSettings>(restored.settings);
  const dropped = signal(restored.dropped.map((d) => d.field).join(", "));
  // Where an app would write to its storage: every change of the settings.
  const saved = signal(SAVED);
  const keep = (next: KLineSettings) => {
    settings.set(next);
    saved.set(JSON.stringify(next));
  };
  // The symbol on the chart, and each symbol's own drawings.
  const symbol = signal(subject.code);
  const drawingsBy = signal<Record<string, KLineDrawing[]>>({});
  const drawings = () => drawingsBy()[symbol()] ?? [];
  const setDrawings = (next: KLineDrawing[]) => drawingsBy.set({ ...drawingsBy(), [symbol()]: next });
  // The watchlist and the book sit beside the chart when the window is wide enough.
  const wide = () => windowSize().width >= 760;
  const tool = signal<KLineDrawingKind | null>(null);
  // The other symbols over the chart, as changes from the first bar on screen.
  const comparing = signal(false);
  const agentSaid = signal("");
  // The dates on screen, for the screenshot; full screen hides the header and the status line.
  const range = signal<{ from: string; to: string } | null>(null);
  const fullscreen = signal(false);
  // How many charts, and what each last told the others: the dates it shows and the date under its crosshair.
  const layout = signal(1);
  const linkedRange = signal<{ chart: number; from: string; to: string } | null>(null);
  const linkedCross = signal<{ chart: number; date: string | null } | null>(null);
  const shot = signal("");
  // The volume by price of the bars on screen.
  const byPrice = signal(false);

  const typeName = () => {
    const type = settings().chartType ?? "candle";
    return t(type, TYPE_ZH[type]);
  };
  const scaleName = () => {
    const scale = settings().priceScale ?? "linear";
    return t(scale, SCALE_ZH[scale]);
  };

  const rows = () => {
    const period = settings().period ?? PERIODS[0]!;
    const bars = BARS_BY[symbol()]!;
    return bars.slice(bars.length - SLICE[period]!);
  };

  // What an agent's tools do: one command each, against the state the app keeps.
  const agentTurn = () => {
    const view = applyKLineViewCommand(settings(), { op: "setChartType", chartType: "area" }, PERIODS);
    const scaled = applyKLineViewCommand(view.settings, { op: "setPriceScale", priceScale: "log" }, PERIODS);
    const studies = applyKLineCommand(scaled.settings.indicators ?? [], { op: "add", name: "boll" }, rows());
    keep({ ...scaled.settings, indicators: studies.ok ? studies.indicators : scaled.settings.indicators });
    const last = rows()[rows().length - 1]!;
    const drawn = applyKLineDrawingCommand(
      drawings(), { op: "add", kind: "horizontalLine", points: [{ price: last.close }], text: t("Last close", "最新收盘") }, rows(),
    );
    setDrawings(drawn.drawings);
    agentSaid.set(t(`agent: area · log · BOLL · ${drawn.id ?? "no line"}`, `助手：面积图 · 对数坐标 · BOLL · ${drawn.id ?? "未画线"}`));
  };

  // The first chart is the workbench's; the others show the other symbols, then the first symbol as a line, all
  // following the first chart's settings and each other's dates and crosshair.
  const symbolOf = (i: number) => {
    if (i === 0 || i === 3) return symbol();
    const others = SYMBOLS.map((s) => s.symbol).filter((s) => s !== symbol());
    return others[i - 1]!;
  };
  const rowsOf = (i: number) => {
    if (i === 0) return rows();
    const bars = BARS_BY[symbolOf(i)]!;
    return bars.slice(bars.length - SLICE[settings().period ?? PERIODS[0]!]!);
  };
  const chart = (i: number) => (
    <View class="flex-1" testID={`chart-${i + 1}`}>
      {layout() > 1 && <Text class="px-2 pt-1 text-xs text-muted-foreground">{symbolOf(i)}</Text>}
      <KLine
        class="flex-1"
        locale={locale}
        data={rowsOf(i)}
        chartType={i === 3 ? "line" : settings().chartType}
        priceScale={i === 0 && comparing() ? "percent" : settings().priceScale}
        compares={i === 0 && comparing()
          ? SYMBOLS.filter((s) => s.symbol !== symbol()).map((s) => ({ name: s.symbol, data: BARS_BY[s.symbol]! }))
          : []}
        compareClasses={["stroke-chart-2 text-chart-2", "stroke-chart-4 text-chart-4"]}
        volume={settings().volume}
        indicators={settings().indicators}
        extremes={settings().extremes}
        volumeProfile={byPrice()}
        volumeProfileClass="fill-chart-3 text-chart-3"
        markers={i === 0 ? MARKERS : []}
        adjustmentCutoff={i === 0 ? ADJUSTED_TO : undefined}
        accessibilityLabel={i === 0 ? t("Workbench chart", "工作台图表") : t(`Chart ${i + 1}`, `图表 ${i + 1}`)}
        upClass={upClass}
        downClass={downClass}
        flatClass="fill-muted-foreground stroke-muted-foreground"
        lineClass="fill-chart-1 stroke-chart-1"
        drawings={i === 0 ? drawings() : []}
        drawingTool={i === 0 ? tool() ?? undefined : undefined}
        onDrawingsChange={(e) => i === 0 && setDrawings(e.drawings)}
        onDrawingComplete={() => tool.set(null)}
        onRangeChange={(e) => {
          if (i === 0) range.set({ from: e.from, to: e.to });
          if (layout() > 1) linkedRange.set({ chart: i, from: e.from, to: e.to });
        }}
        onCrosshairChange={(e) => linkedCross.set({ chart: i, date: e.date ?? null })}
        linkedRange={linkedRange() && linkedRange()!.chart !== i
          ? { from: linkedRange()!.from, to: linkedRange()!.to }
          : undefined}
        linkedCrosshair={linkedCross() && linkedCross()!.chart !== i ? linkedCross()!.date ?? undefined : undefined}
        drawingClasses={["stroke-chart-2 fill-chart-2 text-chart-2", "stroke-chart-4 fill-chart-4 text-chart-4"]}
        seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
        gridClass="stroke-border"
        crosshairClass="stroke-muted-foreground"
        labelClass="text-xs text-muted-foreground"
        tagClass="bg-muted px-1 rounded-sm"
        markerClass="fill-chart-3 text-chart-3"
        riskClass="fill-muted-foreground text-muted-foreground"
        referenceClass="stroke-muted-foreground text-xs text-muted-foreground"
      />
    </View>
  );
  // One chart, two side by side, or four in a two-by-two grid.
  const grid = () => {
    const n = layout();
    if (n === 1) return chart(0);
    if (n === 2) return <View class="flex-1 flex-row">{chart(0)}{chart(1)}</View>;
    return (
      <View class="flex-1">
        <View class="flex-1 flex-row">{chart(0)}{chart(1)}</View>
        <View class="flex-1 flex-row">{chart(2)}{chart(3)}</View>
      </View>
    );
  };

  // What an app's Screenshot does: picture what the reader sees, then save or share the SVG.
  const screenshot = () => {
    const svg = renderKLineSvg(
      rows(), settings(), drawings(), { from: range()?.from, to: range()?.to, height: 420 }, { locale, width: 900 },
    );
    const [from, to, size] = [range()?.from ?? "?", range()?.to ?? "?", Math.round(svg.length / 1024)];
    shot.set(t(`screenshot ${from} to ${to}, ${size} KB`, `截图 ${from} 至 ${to}，${size} KB`));
  };

  return (
    <View class="flex-1 bg-background" style={{
      paddingTop: safeArea().top, paddingBottom: safeArea().bottom,
      paddingLeft: safeArea().left, paddingRight: safeArea().right,
    }}>
      {!fullscreen() && <View class="flex-row items-center justify-between px-3 pt-2">
        <Text class="text-sm font-semibold text-foreground">{symbol()} · {currency}</Text>
        <View class="flex-row">
          <Button class="rounded-md px-2 py-1" onPress={() => byPrice.set(!byPrice())}>
            <Text class="text-xs text-muted-foreground">{byPrice() ? t("Hide volume by price", "隐藏价位成交量") : t("Volume by price", "价位成交量")}</Text>
          </Button>
          <Button class="rounded-md px-2 py-1" onPress={() => comparing.set(!comparing())}>
            <Text class="text-xs text-muted-foreground">{comparing() ? t("Stop comparing", "取消对比") : t("Compare", "对比")}</Text>
          </Button>
          <Button class="rounded-md px-2 py-1" onPress={agentTurn}>
            <Text class="text-xs text-muted-foreground">{t("Ask agent", "问助手")}</Text>
          </Button>
        </View>
      </View>}
      <KLineToolbar
        locale={locale}
        periods={PERIODS}
        settings={settings()}
        drawingTool={tool() ?? undefined}
        fullscreen={fullscreen()}
        layouts={wide() ? [1, 2, 4] : []}
        layout={layout()}
        onLayoutChange={(e) => {
          layout.set(e.charts);
          linkedRange.set(null);
          linkedCross.set(null);
        }}
        onFullscreenChange={(e) => fullscreen.set(e.fullscreen)}
        onScreenshot={screenshot}
        onSettingsChange={(e) => keep(e.settings)}
        onDrawingToolChange={(e) => tool.set(e.tool ?? null)}
        onClearDrawings={() => setDrawings(applyKLineDrawingCommand(drawings(), { op: "clear" }, rows()).drawings)}
      />
      {!fullscreen() && <Text class="px-3 pb-1 text-xs text-muted-foreground">
        {[
          `${settings().period ?? PERIODS[0]} · ${typeName()} · ${scaleName()}`,
          `${(settings().indicators ?? []).map((s) => s.name).join(" ")}`,
          t(`${drawings().length} drawings`, `${drawings().length} 条画线`),
          dropped() ? t(`restored without ${dropped()}`, `恢复时忽略 ${dropped()}`) : "",
          agentSaid(),
          shot(),
          layout() > 1 ? t(`${layout()} charts`, `${layout()} 图`) : "",
          linkedCross()?.date ? t(
            `crosshair ${linkedCross()!.date} on chart ${linkedCross()!.chart + 1}`,
            `十字线 ${linkedCross()!.date}，图表 ${linkedCross()!.chart + 1}`,
          ) : "",
        ].filter(Boolean).join(" · ")}
      </Text>}
      <View class="flex-1 flex-row">
        {wide() && !fullscreen() && <KLineWatchlist
          class="w-48 border-r border-border"
          locale={locale}
          items={WATCH}
          selected={symbol()}
          accessibilityLabel={t("Watchlist", "自选")}
          onSelect={(e) => symbol.set(e.symbol)}
        />}
        {grid()}
        {wide() && !fullscreen() && <View class="w-56 gap-3 border-l border-border p-2">
          <OrderBook snapshot={book(symbol())} levels={5} locale={locale} accessibilityLabel={t("Order book", "盘口")} />
          <KLineTradeTape class="flex-1" trades={trades(symbol())} rows={12} locale={locale} accessibilityLabel={t("Trades", "逐笔成交")} />
        </View>}
      </View>
    </View>
  );
});
