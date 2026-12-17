import { mount, safeArea, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import {
  applyKLineCommand, applyKLineDrawingCommand, applyKLineViewCommand, KLine, KLineToolbar, renderKLineSvg,
  restoreKLineSettings,
  type KLineDrawing, type KLineDrawingKind, type KLineMarker, type KLineSettings,
} from "fin-ui";
import { FIXTURES } from "./fixtures";
import "./palette";

const { subject, currency, bars } = FIXTURES["w04"]!.snapshot;

/** The periods the app offers. The fixture has daily bars only, so the others show a slice of them as a stand-in. */
const PERIODS = ["1D", "1W", "1M"];
const SLICE: Record<string, number> = { "1D": bars.length, "1W": 120, "1M": 60 };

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
  { date: "2026-09-21", event: "dividend", label: "Div 0.85" },
  { date: "2026-10-20", risk: true, label: "Halt" },
];

/** The bars before this date are adjusted for the split on it. */
const ADJUSTED_TO = "2026-10-13";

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
  const drawings = signal<KLineDrawing[]>([]);
  const tool = signal<KLineDrawingKind | null>(null);
  const agentSaid = signal("");
  // The dates on screen, for the screenshot; full screen hides the header and the status line.
  const range = signal<{ from: string; to: string } | null>(null);
  const fullscreen = signal(false);
  const shot = signal("");

  const rows = () => {
    const period = settings().period ?? PERIODS[0]!;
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
      drawings(), { op: "add", kind: "horizontalLine", points: [{ price: last.close }], text: "Last close" }, rows(),
    );
    drawings.set(drawn.drawings);
    agentSaid.set(`agent: area · log · BOLL · ${drawn.id ?? "no line"}`);
  };

  // What an app's Screenshot does: picture what the reader sees, then save or share the SVG.
  const screenshot = () => {
    const svg = renderKLineSvg(
      rows(), settings(), drawings(), { from: range()?.from, to: range()?.to, height: 420 }, { locale: "en", width: 900 },
    );
    shot.set(`screenshot ${range()?.from ?? "?"} to ${range()?.to ?? "?"}, ${Math.round(svg.length / 1024)} KB`);
  };

  return (
    <View class="flex-1 bg-background" style={{
      paddingTop: safeArea().top, paddingBottom: safeArea().bottom,
      paddingLeft: safeArea().left, paddingRight: safeArea().right,
    }}>
      {!fullscreen() && <View class="flex-row items-center justify-between px-3 pt-2">
        <Text class="text-sm font-semibold text-foreground">{subject.code} · {currency}</Text>
        <Button class="rounded-md px-2 py-1" onPress={agentTurn}>
          <Text class="text-xs text-muted-foreground">Ask agent</Text>
        </Button>
      </View>}
      <KLineToolbar
        periods={PERIODS}
        settings={settings()}
        drawingTool={tool() ?? undefined}
        fullscreen={fullscreen()}
        onFullscreenChange={(e) => fullscreen.set(e.fullscreen)}
        onScreenshot={screenshot}
        onSettingsChange={(e) => keep(e.settings)}
        onDrawingToolChange={(e) => tool.set(e.tool ?? null)}
        onClearDrawings={() => drawings.set(applyKLineDrawingCommand(drawings(), { op: "clear" }, rows()).drawings)}
      />
      {!fullscreen() && <Text class="px-3 pb-1 text-xs text-muted-foreground">
        {[
          `${settings().period ?? PERIODS[0]} · ${settings().chartType} · ${settings().priceScale}`,
          `${(settings().indicators ?? []).map((s) => s.name).join(" ")}`,
          `${drawings().length} drawings`,
          dropped() ? `restored without ${dropped()}` : "",
          agentSaid(),
          shot(),
        ].filter(Boolean).join(" · ")}
      </Text>}
      <KLine
        class="flex-1"
        data={rows()}
        chartType={settings().chartType}
        priceScale={settings().priceScale}
        volume={settings().volume}
        indicators={settings().indicators}
        extremes={settings().extremes}
        markers={MARKERS}
        adjustmentCutoff={ADJUSTED_TO}
        accessibilityLabel="Workbench chart"
        upClass="fill-price-up stroke-price-up"
        downClass="fill-price-down stroke-price-down"
        flatClass="fill-muted-foreground stroke-muted-foreground"
        lineClass="fill-chart-1 stroke-chart-1"
        drawings={drawings()}
        drawingTool={tool() ?? undefined}
        onDrawingsChange={(e) => drawings.set(e.drawings)}
        onDrawingComplete={() => tool.set(null)}
        onRangeChange={(e) => range.set({ from: e.from, to: e.to })}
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
});
