import { mount, Scroll, Text, View, type JSX } from "nsh";
import { GammaExposure, OpenInterest, OptionChain, OptionGreeks, StrategyPayoff, VolSmile } from "fin-ui";
import { optionFixtures } from "./options-fixtures";
import { lang, locale, t } from "./language";
import "./palette";

/** The option cards and charts. */
const o = optionFixtures(lang);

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
        <Frame title={t("Option chain", "期权链")}><OptionChain snapshot={o.chain} locale={locale} /></Frame>
        <Frame title={t("Greeks", "希腊值")}><OptionGreeks snapshot={o.contract} locale={locale} /></Frame>
        <Frame title={t("Volatility smile", "波动率微笑")}><VolSmile snapshot={o.smile} locale={locale} /></Frame>
        <Frame title={t("Open interest by strike", "持仓量分布")}><OpenInterest snapshot={o.chain} locale={locale} /></Frame>
        <Frame title={t("Gamma exposure", "Gamma 敞口")}>
          <GammaExposure snapshot={o.chain} multiplier={100} ratePercent={4} locale={locale} />
        </Frame>
        <Frame title={t("Strategy payoff", "策略盈亏")}><StrategyPayoff snapshot={o.strategy} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Options);
