import { mount, Scroll, Text, View, type JSX } from "nsh";
import { Allocation, CashflowList, Contribution, Holdings, NavChart, PortfolioSummary, Rebalance, RiskPanel, YieldCurve } from "fin-ui";
import { portfolioFixtures } from "./portfolio-fixtures";
import { lang, locale, t } from "./language";
import "./palette";

/** The asset-management cards. */
const p = portfolioFixtures(lang);

function Frame(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function Portfolio() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Frame title={t("My portfolio", "我的组合")}><PortfolioSummary snapshot={p.summary} locale={locale} /></Frame>
        <Frame title={t("Performance", "收益走势")}><NavChart snapshot={p.nav} locale={locale} /></Frame>
        <Frame title={t("Asset allocation", "资产配置")}><Allocation snapshot={p.allocation} locale={locale} /></Frame>
        <Frame title={t("Holdings", "持仓")}><Holdings snapshot={p.holdings} locale={locale} /></Frame>
        <Frame title={t("Where the return came from", "收益从哪来")}><Contribution snapshot={p.contribution} locale={locale} /></Frame>
        <Frame title={t("Risk check", "风险体检")}><RiskPanel snapshot={p.risk} locale={locale} /></Frame>
        <Frame title={t("Rebalancing", "调仓建议")}><Rebalance snapshot={p.rebalance} locale={locale} /></Frame>
        <Frame title={t("Dividends and interest", "分红与利息")}><CashflowList snapshot={p.cashflow} locale={locale} /></Frame>
        <Frame title={t("Yield curve", "收益率曲线")}><YieldCurve snapshot={p.yieldCurve} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Portfolio);
