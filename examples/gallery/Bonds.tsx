import { mount, Scroll, Text, View, type JSX } from "nsh";
import type { Locale } from "fin-ui";
import {
  BondCalculator,
  BondCurveCompare,
  BondOfferCard,
  BondPriceYieldChart,
  BondQuoteBook,
  BondQuoteHeader,
  BondRiskPanel,
  BondTermsCard,
  CreditHeatmap,
  DealerQuoteCard,
  DefaultBondCard,
  FrozenQuoteTable,
  LeagueTable,
  MarketTickerStrip,
  MaturityWall,
  NewIssueCard,
  NewIssuePricingMatrix,
  NewsflashTimeline,
  PeerRankBars,
  RatingChangesTable,
  RatingDistributionBar,
  StackedBarLineChart,
  UnusualMoveFeed,
  YieldTenorScatter,
} from "fin-ui";
import { bondFixtures } from "./bonds-fixtures";

/** The fixed-income and bond cards, matrices, and charts. Change `locale` to see the others. */
const locale = "zh-Hans" as Locale;
const lang = locale === "en" ? "en" : "zh";
const b = bondFixtures(lang);
const t = (en: string, zh: string) => (lang === "en" ? en : zh);

function Frame(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="gap-3 rounded-xl border border-border bg-card p-4">
      <Text class="text-sm font-semibold text-card-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function Bonds() {
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-6">
        <Frame title={t("Market Benchmarks & Live Alerts", "利率基准与盘中异动")}>
          <MarketTickerStrip snapshot={b.marketTicker} locale={locale} />
        </Frame>

        {/* Phase 1: Core bond quote, dealer levels, risk analytics, terms, OTC quote book, calculator */}
        <Frame title={b.quote.name}>
          <BondQuoteHeader snapshot={b.quote} locale={locale} />
        </Frame>
        <Frame title={t("Multi-Source Dealer Quotes", "多源做市商与估值报价")}>
          <DealerQuoteCard snapshot={b.dealerQuotes} locale={locale} />
        </Frame>
        <Frame title={t("Risk Sensitivities & Spreads", "久期、凸性与利差分析")}>
          <BondRiskPanel snapshot={b.riskPanel} locale={locale} />
        </Frame>
        <Frame title={t("Bond Terms & Covenants", "基本条款与契约摘要")}>
          <BondTermsCard snapshot={b.terms} locale={locale} />
        </Frame>
        <Frame title={t("OTC Dealer Quote Book", "OTC 做市商双边报价簿")}>
          <BondQuoteBook snapshot={b.quoteBook} locale={locale} />
        </Frame>
        <Frame title={t("Price ↔ YTM Bond Calculator", "债券净价 / 收益率计算器")}>
          <BondCalculator snapshot={b.calculator} locale={locale} />
        </Frame>

        {/* Phase 2: Matrices and fixed-income charts */}
        <Frame title={t("Intraday Price / Yield Trend", "分时净价与收益率走势")}>
          <BondPriceYieldChart snapshot={b.priceYieldIntraday} locale={locale} />
        </Frame>
        <Frame title={t("Historical Dual-Axis Price & Yield", "历史净价与收益率双轴走势")}>
          <BondPriceYieldChart snapshot={b.priceYieldHistory} locale={locale} />
        </Frame>
        <Frame title={t("Credit Spread Change Heatmap", "信用利差变动热力图")}>
          <CreditHeatmap snapshot={b.creditHeatmap} locale={locale} />
        </Frame>
        <Frame title={t("New-Issue Pricing Matrix", "一二级新债定价矩阵")}>
          <NewIssuePricingMatrix snapshot={b.pricingMatrix} locale={locale} />
        </Frame>
        <Frame title={t("Debt Maturity Wall", "未来到期墙分布")}>
          <MaturityWall snapshot={b.maturityWall} locale={locale} />
        </Frame>
        <Frame title={t("Quarterly Issuance & Avg. Yield", "分板块发行规模与平均收益率")}>
          <StackedBarLineChart snapshot={b.stackedBarLine} locale={locale} />
        </Frame>
        <Frame title={t("Multi-Curve Yield Comparison", "多曲线收益率对比")}>
          <BondCurveCompare snapshot={b.curveCompare} locale={locale} />
        </Frame>
        <Frame title={t("Yield vs. Remaining Tenor Scatter", "剩余期限与收益率散点分布")}>
          <YieldTenorScatter snapshot={b.yieldTenorScatter} locale={locale} />
        </Frame>

        {/* Phase 3: Frozen quote table, credit events, primary market, rankings, newsflash & feeds */}
        <Frame title={t("Sortable Bond Quote Board", "固收行情宽表（冻结首列）")}>
          <FrozenQuoteTable snapshot={b.frozenTable} locale={locale} />
        </Frame>
        <Frame title={t("Credit Rating Changes", "主体信用评级变动")}>
          <RatingChangesTable snapshot={b.ratingChanges} locale={locale} />
        </Frame>
        <Frame title={t("Credit Default Tracker", "违约债券追踪")}>
          <DefaultBondCard snapshot={b.defaultBonds} locale={locale} />
        </Frame>
        <Frame title={t("Primary New-Issue Pipeline", "一级新发债券管线")}>
          <NewIssueCard snapshot={b.newIssues} locale={locale} />
        </Frame>
        <Frame title={t("Tender & Exchange Offers", "要约回购与交换要约")}>
          <BondOfferCard snapshot={b.bondOffers} locale={locale} />
        </Frame>
        <Frame title={t("Underwriter League Table", "承销商排行榜")}>
          <LeagueTable snapshot={b.leagueTable} locale={locale} />
        </Frame>
        <Frame title={t("Peer Bond Rankings", "同业可比债排名")}>
          <PeerRankBars snapshot={b.peerRank} locale={locale} />
        </Frame>
        <Frame title={t("Credit Rating Distribution", "信用评级分布")}>
          <RatingDistributionBar snapshot={b.ratingDistribution} locale={locale} />
        </Frame>
        <Frame title={t("7×24 Fixed-Income Newsflash", "7×24 固收快讯")}>
          <NewsflashTimeline snapshot={b.newsflash} locale={locale} />
        </Frame>
        <Frame title={t("Intraday Unusual Bond Moves", "盘中债券价格异动监控")}>
          <UnusualMoveFeed snapshot={b.unusualMoves} locale={locale} />
        </Frame>
      </View>
    </Scroll>
  );
}

mount(Bonds);
