import { Button } from "nsh/base";
import { mount, Scroll, signal, Text } from "nsh";
import { BacktestReport } from "fin-ui";
import { BACKTEST } from "./backtest-fixtures";
import "./palette";

/** A report whose engine keeps closing trades: it starts at ten, one page, with the oldest picked. */
function BacktestLive() {
  const closed = signal(10);
  return (
    <Scroll class="flex-1 bg-background p-6">
      <Button testID="close-trade" onPress={() => closed.update((n) => n + 1)}>
        <Text class="text-sm text-foreground">Close a trade</Text>
      </Button>
      <BacktestReport snapshot={{ ...BACKTEST, trades: BACKTEST.trades.slice(0, closed()) }} selected="t1" />
    </Scroll>
  );
}

mount(BacktestLive);
