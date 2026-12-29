import { mount, Scroll, signal, Text, View } from "nsh";
import { AsOf, BacktestReport, type Locale } from "fin-ui";
import { BACKTEST } from "./backtest-fixtures";
import "./palette";

/** The backtest report. Change `locale` to see the others. */
const locale = "zh-Hans" as Locale;

function Backtest() {
  const picked = signal<string | null>(null);
  return (
    <Scroll class="flex-1 bg-background">
      <View class="p-6">
        <View class="gap-3 rounded-xl border border-border bg-card p-4">
          <Text class="text-sm font-semibold text-card-foreground">均线策略回测</Text>
          <BacktestReport
            snapshot={BACKTEST}
            selected={picked() ?? undefined}
            onTradeSelect={(e) => picked.set(e.id ?? null)}
            locale={locale}
            accessibilityLabel="均线策略的权益曲线"
          />
          <AsOf date={BACKTEST.asOf} locale={locale} />
        </View>
      </View>
    </Scroll>
  );
}

mount(Backtest);
