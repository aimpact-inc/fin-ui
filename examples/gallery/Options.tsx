import { mount, Scroll, Text, View, type JSX } from "nsh";
import type { Locale } from "fin-ui";
import { GammaExposure, OpenInterest, OptionChain, OptionGreeks, StrategyPayoff, VolSmile } from "fin-ui";
import { optionFixtures } from "./options-fixtures";
import "./palette";

/** The option cards and charts. Change `locale` to see the others. */
const locale = "zh-Hans" as Locale;
const o = optionFixtures(locale === "en" ? "en" : "zh");

function Frame(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function Options() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Frame title="期权链"><OptionChain snapshot={o.chain} locale={locale} /></Frame>
        <Frame title="希腊值"><OptionGreeks snapshot={o.contract} locale={locale} /></Frame>
        <Frame title="波动率微笑"><VolSmile snapshot={o.smile} locale={locale} /></Frame>
        <Frame title="持仓量分布"><OpenInterest snapshot={o.chain} locale={locale} /></Frame>
        <Frame title="Gamma 敞口">
          <GammaExposure snapshot={o.chain} multiplier={100} ratePercent={4} locale={locale} />
        </Frame>
        <Frame title="策略盈亏"><StrategyPayoff snapshot={o.strategy} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Options);
