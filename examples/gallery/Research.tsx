import { mount, Scroll, Text, View, type JSX } from "nsh";
import type { Locale } from "fin-ui";
import {
  AnalystRange, DeltaBadge, DividendHistory, Intraday, MoneyFlow, NewsFeed, PeBand, PeerTable, QuoteHeader, RangeBar, Scatter,
  SentimentTag, Sparkline, Treemap, Waterfall, WeightBar,
} from "fin-ui";
import { researchFixtures } from "./research-fixtures";
import "./palette";

/** The research cards and the more charts. Change `locale` to see the others. */
const locale = "zh-Hans" as Locale;
const r = researchFixtures(locale === "en" ? "en" : "zh");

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
        <Frame title="原子组件">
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
        <Frame title="行情头"><QuoteHeader snapshot={r.quote} locale={locale} /></Frame>
        <Frame title="分析师目标价"><AnalystRange snapshot={r.analyst} locale={locale} /></Frame>
        <Frame title="新闻"><NewsFeed snapshot={r.news} locale={locale} /></Frame>
        <Frame title="板块热力图"><Treemap snapshot={r.treemap} locale={locale} /></Frame>
        <Frame title="同行对比"><PeerTable snapshot={r.peers} locale={locale} /></Frame>
        <Frame title="净利润为什么变了"><Waterfall snapshot={r.waterfall} locale={locale} /></Frame>
        <Frame title="现在贵不贵"><PeBand snapshot={r.peBand} locale={locale} /></Frame>
        <Frame title="同行谁更划算"><Scatter snapshot={r.scatter} locale={locale} /></Frame>
        <Frame title="大资金在买还是在卖"><MoneyFlow snapshot={r.moneyFlow} locale={locale} /></Frame>
        <Frame title="今天怎么走的"><Intraday snapshot={r.intraday} locale={locale} /></Frame>
        <Frame title="每年分多少钱"><DividendHistory snapshot={r.dividends} locale={locale} /></Frame>
      </View>
    </Scroll>
  );
}

mount(Research);
