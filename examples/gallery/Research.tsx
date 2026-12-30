import { mount, Scroll, Text, View, type JSX } from "nsh";
import {
  AnalystRange, DeltaBadge, DividendHistory, Intraday, MoneyFlow, NewsFeed, PeBand, PeerTable, QuoteHeader, RangeBar, Scatter,
  SentimentTag, Sparkline, Treemap, Waterfall, WeightBar,
} from "fin-ui";
import { researchFixtures } from "./research-fixtures";
import { lang, locale, t } from "./language";
import "./palette";

/** The research cards and the more charts. */
const r = researchFixtures(lang);

function Frame(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function Research() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Frame title={t("Building blocks", "原子组件")}>
          <View class="flex-row flex-wrap items-center gap-2">
            <DeltaBadge value={2.35} locale={locale} />
            <DeltaBadge value={-1.18} locale={locale} />
            <DeltaBadge value={1.2} unit="points" locale={locale} />
            <Sparkline class="h-6 w-20" values={[1, 1.2, 1.1, 1.4, 1.5, 1.45, 1.7]} locale={locale} />
            <Sparkline class="h-6 w-20" values={[1.7, 1.5, 1.6, 1.3, 1.2]} area locale={locale} />
            <SentimentTag tilt="positive" locale={locale} />
            <SentimentTag tilt="negative" locale={locale} />
            <SentimentTag tilt="neutral" locale={locale} />
          </View>
          <RangeBar low={98.2} high={156.8} value={128.4} locale={locale} />
          <View class="w-48"><WeightBar percent={23.4} /></View>
        </Frame>
        <Frame title={t("Quote header", "行情头")}><QuoteHeader snapshot={r.quote} locale={locale} /></Frame>
        <Frame title={t("Analyst price targets", "分析师目标价")}><AnalystRange snapshot={r.analyst} locale={locale} /></Frame>
        <Frame title={t("News", "新闻")}><NewsFeed snapshot={r.news} locale={locale} /></Frame>
        <Frame title={t("Sector heat map", "板块热力图")}><Treemap snapshot={r.treemap} locale={locale} /></Frame>
        <Frame title={t("Peer comparison", "同行对比")}><PeerTable snapshot={r.peers} locale={locale} /></Frame>
        <Frame title={t("Why net income changed", "净利润为什么变了")}><Waterfall snapshot={r.waterfall} locale={locale} /></Frame>
        <Frame title={t("Is it expensive now?", "现在贵不贵")}><PeBand snapshot={r.peBand} locale={locale} /></Frame>
        <Frame title={t("Which peer is better value?", "同行谁更划算")}><Scatter snapshot={r.scatter} locale={locale} /></Frame>
        <Frame title={t("Is big money buying or selling?", "大资金在买还是在卖")}><MoneyFlow snapshot={r.moneyFlow} locale={locale} /></Frame>
        <Frame title={t("Today's trading", "今天怎么走的")}><Intraday snapshot={r.intraday} locale={locale} /></Frame>
        <Frame title={t("Dividends by year", "每年分多少钱")}><DividendHistory snapshot={r.dividends} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Research);
