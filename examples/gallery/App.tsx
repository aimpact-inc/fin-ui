import { mount, ScrollView, Text, View } from "nsh";
import { KLine } from "fin-ui";

/** Deterministic sample sessions: a gentle up-trend with noise. */
function sessions(n: number) {
  const rows = [];
  let close = 100;
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  for (let i = 0; i < n; i++) {
    const open = close;
    close = Math.max(1, open * (1 + (rand() - 0.47) * 0.04));
    const high = Math.max(open, close) * (1 + rand() * 0.01);
    const low = Math.min(open, close) * (1 - rand() * 0.01);
    const day = new Date(Date.UTC(2026, 5, 1) + i * 86400000).toISOString().slice(0, 10);
    rows.push({ date: day, open, high, low, close, volume: Math.round(1e6 * (0.5 + rand())) });
  }
  return rows;
}

function App() {
  return (
    <ScrollView class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Text class="text-lg font-semibold text-foreground">fin-ui gallery</Text>
        <KLine
          data={sessions(160)}
          class="h-80 rounded-xl border border-border bg-card"
          upClass="fill-price-up stroke-price-up"
          downClass="fill-price-down stroke-price-down"
          flatClass="fill-muted-foreground stroke-muted-foreground"
          seriesClasses={["stroke-chart-1", "stroke-chart-3", "stroke-chart-4", "stroke-chart-5"]}
          gridClass="stroke-border"
          crosshairClass="stroke-muted-foreground"
          labelClass="text-xs text-muted-foreground"
          tagClass="bg-foreground px-1 rounded-sm"
        />
      </View>
    </ScrollView>
  );
}

mount(App);
