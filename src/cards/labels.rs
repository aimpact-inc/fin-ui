//! Localized finance chrome. Metric and company names come from the tool.

use super::spec::{EventType, PeriodType, ReportKind};
use crate::base::Locale;
use crate::core::format::{self, FormatLabels};

/// Localized component labels.
#[derive(Debug)]
pub struct ComponentLabels {
    pub metric_compare: &'static str,
    pub statement_chart: &'static str,
    pub price_chart: &'static str,
    pub price_trend: &'static str,
    pub relative_trend: &'static str,
    pub financial_trend: &'static str,
    pub shareholding: &'static str,
    pub peer_comparison: &'static str,
    pub metric_table: &'static str,
    pub event_timeline: &'static str,
    pub change_list: &'static str,
    pub kpi_strip: &'static str,
    pub valuation_sensitivity: &'static str,
    pub figure_chip: &'static str,
    pub security_summary: &'static str,
    pub statement_sankey: &'static str,
    pub sector_map: &'static str,
}

/// Localized report labels.
#[derive(Debug)]
pub struct ReportLabels {
    pub income_statement: &'static str,
    pub balance_sheet: &'static str,
    pub cash_flow: &'static str,
    pub ratios: &'static str,
}

/// Localized period labels.
#[derive(Debug)]
pub struct PeriodLabels {
    pub fy: &'static str,
    pub h1: &'static str,
    pub q1: &'static str,
    pub q2: &'static str,
    pub q3: &'static str,
    pub q4: &'static str,
    pub nine_months: &'static str,
    pub ttm: &'static str,
}

/// Localized event labels.
#[derive(Debug)]
pub struct EventLabels {
    pub dividend: &'static str,
    pub buyback: &'static str,
    pub split: &'static str,
    pub consolidation: &'static str,
    pub bonus: &'static str,
    pub rights: &'static str,
    pub placing: &'static str,
    pub earnings: &'static str,
    pub insider: &'static str,
    pub ipo: &'static str,
    pub lockup: &'static str,
    pub announcement: &'static str,
    pub other: &'static str,
}

/// Localized column labels.
#[derive(Debug)]
pub struct ColumnLabels {
    pub date: &'static str,
    pub open: &'static str,
    pub high: &'static str,
    pub low: &'static str,
    pub close: &'static str,
    pub volume: &'static str,
    pub metric: &'static str,
    pub previous: &'static str,
    pub change: &'static str,
    pub period_end: &'static str,
    pub revenue: &'static str,
    pub parent_net_income: &'static str,
    pub holder: &'static str,
    pub held_percent: &'static str,
    pub held_shares: &'static str,
    pub company: &'static str,
    pub r#type: &'static str,
    pub event: &'static str,
    pub terms: &'static str,
    pub code: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub item: &'static str,
    pub value: &'static str,
    pub versus: &'static str,
}

/// Localized indicator labels.
#[derive(Debug)]
pub struct IndicatorLabels {
    pub menu: &'static str,
    pub main: &'static str,
    pub pane: &'static str,
    pub none: &'static str,
    pub ma: &'static str,
    pub ema: &'static str,
    pub boll: &'static str,
    pub macd: &'static str,
    pub rsi: &'static str,
    pub kdj: &'static str,
}

/// The finance chrome for one locale.
#[derive(Debug)]
pub struct FinanceLabels {
    /// Numeric scales and suffixes shared with the core formatter.
    pub format: &'static FormatLabels,
    pub components: ComponentLabels,
    pub reports: ReportLabels,
    pub periods: PeriodLabels,
    pub events: EventLabels,
    pub columns: ColumnLabels,
    pub indicators: IndicatorLabels,
    pub benchmark: &'static str,
    pub subject: &'static str,
    pub total_holders: &'static str,
    pub free_float: &'static str,
    pub issued_shares: &'static str,
    pub other_holders: &'static str,
    pub summary: &'static str,
    pub out_of_range: &'static str,
    pub base_case: &'static str,
    pub qualified: fn(&str, &str) -> String,
    pub labelled: fn(&str, &str) -> String,
    pub compared_with: fn(&str) -> String,
    pub cell_as_of: fn(&str) -> String,
    pub change_since: fn(&str) -> String,
    pub more: fn(&str) -> String,
    pub at: fn(&str, &str) -> String,
    pub against: fn(&str, &str) -> String,
}

impl ReportLabels {
    /// Looks up a label by its schema value.
    #[must_use]
    pub const fn get(&self, kind: ReportKind) -> &'static str {
        match kind {
            ReportKind::IncomeStatement => self.income_statement,
            ReportKind::BalanceSheet => self.balance_sheet,
            ReportKind::CashFlow => self.cash_flow,
            ReportKind::Ratios => self.ratios,
        }
    }
}

impl PeriodLabels {
    /// Looks up a label by its schema value.
    #[must_use]
    pub const fn get(&self, kind: PeriodType) -> &'static str {
        match kind {
            PeriodType::Fy => self.fy,
            PeriodType::H1 => self.h1,
            PeriodType::Q1 => self.q1,
            PeriodType::Q2 => self.q2,
            PeriodType::Q3 => self.q3,
            PeriodType::Q4 => self.q4,
            PeriodType::NineMonths => self.nine_months,
            PeriodType::Ttm => self.ttm,
        }
    }
}

impl EventLabels {
    /// Looks up a label by its schema value.
    #[must_use]
    pub const fn get(&self, kind: EventType) -> &'static str {
        match kind {
            EventType::Dividend => self.dividend,
            EventType::Buyback => self.buyback,
            EventType::Split => self.split,
            EventType::Consolidation => self.consolidation,
            EventType::Bonus => self.bonus,
            EventType::Rights => self.rights,
            EventType::Placing => self.placing,
            EventType::Earnings => self.earnings,
            EventType::Insider => self.insider,
            EventType::Ipo => self.ipo,
            EventType::Lockup => self.lockup,
            EventType::Announcement => self.announcement,
            EventType::Other => self.other,
        }
    }
}

static EN: FinanceLabels = FinanceLabels {
    format: format::labels(format::Locale::En),
    components: ComponentLabels {
        metric_compare: "Metric comparison",
        statement_chart: "Financial statement",
        price_chart: "Price",
        price_trend: "Price trend",
        relative_trend: "Relative performance",
        financial_trend: "Financial trend",
        shareholding: "Shareholding",
        peer_comparison: "Peer comparison",
        metric_table: "Metric table",
        event_timeline: "Corporate actions",
        change_list: "Watchlist changes",
        kpi_strip: "Key figures",
        valuation_sensitivity: "Valuation sensitivity",
        figure_chip: "Figure",
        security_summary: "Security profile",
        statement_sankey: "Profit structure",
        sector_map: "Sector moves",
    },
    reports: ReportLabels {
        income_statement: "Income statement",
        balance_sheet: "Balance sheet",
        cash_flow: "Cash flow statement",
        ratios: "Financial ratios",
    },
    periods: PeriodLabels {
        fy: "FY",
        h1: "H1",
        q1: "Q1",
        q2: "Q2",
        q3: "Q3",
        q4: "Q4",
        nine_months: "9M",
        ttm: "TTM",
    },
    events: EventLabels {
        dividend: "Dividend",
        buyback: "Buyback",
        split: "Split",
        consolidation: "Consolidation",
        bonus: "Bonus issue",
        rights: "Rights issue",
        placing: "Placing",
        earnings: "Earnings",
        insider: "Disclosure of interests",
        ipo: "IPO",
        lockup: "Lock-up expiry",
        announcement: "Announcement",
        other: "Other",
    },
    columns: ColumnLabels {
        date: "Date",
        open: "Open",
        high: "High",
        low: "Low",
        close: "Close",
        volume: "Volume",
        metric: "Metric",
        previous: "Previous",
        change: "Change",
        period_end: "Period end",
        revenue: "Revenue",
        parent_net_income: "Net income to parent",
        holder: "Holder",
        held_percent: "Held",
        held_shares: "Shares",
        company: "Company",
        r#type: "Type",
        event: "Event",
        terms: "Terms",
        code: "Code",
        name: "Name",
        note: "Note",
        item: "Item",
        value: "Value",
        versus: "Compared with",
    },
    indicators: IndicatorLabels {
        menu: "Indicators",
        main: "Main chart",
        pane: "Lower pane",
        none: "None",
        ma: "MA moving average",
        ema: "EMA exponential average",
        boll: "BOLL Bollinger bands",
        macd: "MACD",
        rsi: "RSI relative strength",
        kdj: "KDJ stochastic",
    },
    benchmark: "Benchmark",
    subject: "Subject",
    total_holders: "Total holders",
    free_float: "Free float",
    issued_shares: "Issued shares",
    other_holders: "Other / Public",
    summary: "Summary",
    out_of_range: "Out of range",
    base_case: "Base case",
    qualified: |label, qualifier| format!("{label} ({qualifier})"),
    labelled: |label, value| {
        format!("{label}: {value}")
            .trim_end_matches(js_whitespace)
            .to_owned()
    },
    compared_with: |value| format!("vs {value}"),
    cell_as_of: |date| format!("as of {date}"),
    change_since: |date| format!("Change since {date}"),
    more: |count| format!("+{count} more"),
    at: |row, column| format!("{row} · {column}"),
    against: |change, reference| format!("{change} vs {reference}"),
};

static ZH_HANS: FinanceLabels = FinanceLabels {
    format: format::labels(format::Locale::ZhHans),
    components: ComponentLabels {
        metric_compare: "指标对比",
        statement_chart: "财务报表",
        price_chart: "股价",
        price_trend: "股价走势",
        relative_trend: "相对表现",
        financial_trend: "财务趋势",
        shareholding: "股东持股",
        peer_comparison: "同业对比",
        metric_table: "指标表",
        event_timeline: "公司行动",
        change_list: "自选股变动",
        kpi_strip: "关键指标",
        valuation_sensitivity: "估值敏感性",
        figure_chip: "数值",
        security_summary: "证券概况",
        statement_sankey: "利润结构",
        sector_map: "板块涨跌",
    },
    reports: ReportLabels {
        income_statement: "利润表",
        balance_sheet: "资产负债表",
        cash_flow: "现金流量表",
        ratios: "财务比率",
    },
    periods: PeriodLabels {
        fy: "财年",
        h1: "上半年",
        q1: "第一季度",
        q2: "第二季度",
        q3: "第三季度",
        q4: "第四季度",
        nine_months: "前三季度",
        ttm: "近十二个月",
    },
    events: EventLabels {
        dividend: "派息",
        buyback: "回购",
        split: "拆股",
        consolidation: "合股",
        bonus: "送股",
        rights: "供股",
        placing: "配售",
        earnings: "业绩",
        insider: "权益披露",
        ipo: "首发上市",
        lockup: "限售解禁",
        announcement: "公告",
        other: "其他",
    },
    columns: ColumnLabels {
        date: "日期",
        open: "开盘",
        high: "最高",
        low: "最低",
        close: "收盘",
        volume: "成交量",
        metric: "指标",
        previous: "上期",
        change: "变动",
        period_end: "期末",
        revenue: "营业收入",
        parent_net_income: "归母净利润",
        holder: "股东",
        held_percent: "持股比例",
        held_shares: "持股数",
        company: "公司",
        r#type: "类型",
        event: "事件",
        terms: "条款",
        code: "代码",
        name: "名称",
        note: "备注",
        item: "项目",
        value: "数值",
        versus: "对比",
    },
    indicators: IndicatorLabels {
        menu: "指标",
        main: "主图",
        pane: "副图",
        none: "无",
        ma: "MA 均线",
        ema: "EMA 指数均线",
        boll: "BOLL 布林带",
        macd: "MACD 指数平滑异同",
        rsi: "RSI 相对强弱",
        kdj: "KDJ 随机指标",
    },
    benchmark: "基准",
    subject: "主体",
    total_holders: "股东总数",
    free_float: "自由流通",
    issued_shares: "已发行股份",
    other_holders: "其他股东 / 公众",
    summary: "摘要",
    out_of_range: "超出范围",
    base_case: "基准情形",
    qualified: |label, qualifier| format!("{label}（{qualifier}）"),
    labelled: |label, value| format!("{label}：{value}"),
    compared_with: |value| format!("较{value}"),
    cell_as_of: |date| format!("截至 {date}"),
    change_since: |date| format!("自 {date} 起变动"),
    more: |count| format!("另有 {count} 条"),
    at: |row, column| format!("{row} · {column}"),
    against: |change, reference| format!("较{reference} {change}"),
};

// A const, so that zh-HK can take it as the base of a struct update.
const ZH_HANT: FinanceLabels = FinanceLabels {
    format: format::labels(format::Locale::ZhHant),
    components: ComponentLabels {
        metric_compare: "指標對比",
        statement_chart: "財務報表",
        price_chart: "股價",
        price_trend: "股價走勢",
        relative_trend: "相對表現",
        financial_trend: "財務趨勢",
        shareholding: "股東持股",
        peer_comparison: "同業對比",
        metric_table: "指標表",
        event_timeline: "公司行動",
        change_list: "自選股變動",
        kpi_strip: "關鍵指標",
        valuation_sensitivity: "估值敏感度",
        figure_chip: "數值",
        security_summary: "證券概況",
        statement_sankey: "利潤結構",
        sector_map: "板塊漲跌",
    },
    reports: ReportLabels {
        income_statement: "損益表",
        balance_sheet: "資產負債表",
        cash_flow: "現金流量表",
        ratios: "財務比率",
    },
    periods: PeriodLabels {
        fy: "財年",
        h1: "上半年",
        q1: "第一季",
        q2: "第二季",
        q3: "第三季",
        q4: "第四季",
        nine_months: "首九個月",
        ttm: "過去十二個月",
    },
    events: EventLabels {
        dividend: "派息",
        buyback: "回購",
        split: "拆股",
        consolidation: "合股",
        bonus: "送股",
        rights: "供股",
        placing: "配售",
        earnings: "業績",
        insider: "持股申報",
        ipo: "首次公開發行",
        lockup: "閉鎖期屆滿",
        announcement: "公告",
        other: "其他",
    },
    columns: ColumnLabels {
        date: "日期",
        open: "開盤",
        high: "最高",
        low: "最低",
        close: "收盤",
        volume: "成交量",
        metric: "指標",
        previous: "上期",
        change: "變動",
        period_end: "期末",
        revenue: "營業收入",
        parent_net_income: "歸母淨利潤",
        holder: "股東",
        held_percent: "持股比例",
        held_shares: "持股數",
        company: "公司",
        r#type: "類型",
        event: "事件",
        terms: "條款",
        code: "代碼",
        name: "名稱",
        note: "備註",
        item: "項目",
        value: "數值",
        versus: "對比",
    },
    indicators: IndicatorLabels {
        menu: "指標",
        main: "主圖",
        pane: "副圖",
        none: "無",
        ma: "MA 均線",
        ema: "EMA 指數均線",
        boll: "BOLL 布林通道",
        macd: "MACD 指數平滑異同",
        rsi: "RSI 相對強弱",
        kdj: "KDJ 隨機指標",
    },
    benchmark: "基準",
    subject: "主體",
    total_holders: "股東總數",
    free_float: "自由流通",
    issued_shares: "已發行股數",
    other_holders: "其他股東 / 公眾",
    summary: "摘要",
    out_of_range: "超出範圍",
    base_case: "基準情境",
    qualified: |label, qualifier| format!("{label}（{qualifier}）"),
    labelled: |label, value| format!("{label}：{value}"),
    compared_with: |value| format!("較{value}"),
    cell_as_of: |date| format!("截至 {date}"),
    change_since: |date| format!("自 {date} 起變動"),
    more: |count| format!("另有 {count} 條"),
    at: |row, column| format!("{row} · {column}"),
    against: |change, reference| format!("較{reference} {change}"),
};

// Hong Kong market terms; everything else is zh-Hant.
const ZH_HK: FinanceLabels = FinanceLabels {
    columns: ColumnLabels {
        open: "開市",
        close: "收市",
        revenue: "收益",
        parent_net_income: "股東應佔溢利",
        code: "代號",
        ..ZH_HANT.columns
    },
    events: EventLabels {
        insider: "權益披露",
        ipo: "首次公開招股",
        lockup: "禁售期屆滿",
        ..ZH_HANT.events
    },
    indicators: IndicatorLabels {
        boll: "BOLL 保力加通道",
        ..ZH_HANT.indicators
    },
    issued_shares: "已發行股份",
    base_case: "基準情形",
    ..ZH_HANT
};

// ECMAScript trimEnd also trims the BOM and preserves U+0085 (NEL).
fn js_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\u{0009}'..='\u{000D}' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}'
            | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

/// Looks up the finance labels for a display locale.
#[must_use]
pub const fn labels(locale: Locale) -> &'static FinanceLabels {
    match locale {
        Locale::En => &EN,
        Locale::ZhHans => &ZH_HANS,
        Locale::ZhHant => &ZH_HANT,
        Locale::ZhHk => &ZH_HK,
    }
}

use super::spec::{AdjustmentBasis, MissingReason};

/// Localized disclosure labels: a price series' adjustment basis and why a figure is missing.
#[derive(Debug)]
pub struct DisclosureLabels {
    pub unadjusted: &'static str,
    pub forward: &'static str,
    pub backward: &'static str,
    pub not_disclosed: &'static str,
    pub pending: &'static str,
    pub under_review: &'static str,
}

impl DisclosureLabels {
    /// The label of an adjustment basis.
    #[must_use]
    pub const fn adjustment(&self, basis: AdjustmentBasis) -> &'static str {
        match basis {
            AdjustmentBasis::Unadjusted => self.unadjusted,
            AdjustmentBasis::Forward => self.forward,
            AdjustmentBasis::Backward => self.backward,
        }
    }

    /// The label of a missing figure's reason.
    #[must_use]
    pub const fn missing(&self, reason: MissingReason) -> &'static str {
        match reason {
            MissingReason::NotDisclosed => self.not_disclosed,
            MissingReason::Pending => self.pending,
            MissingReason::UnderReview => self.under_review,
        }
    }
}

static EN_DISCLOSURES: DisclosureLabels = DisclosureLabels {
    unadjusted: "Unadjusted",
    forward: "Forward-adjusted",
    backward: "Backward-adjusted",
    not_disclosed: "Not disclosed",
    pending: "Pending announcement",
    under_review: "Under review",
};

static ZH_HANS_DISCLOSURES: DisclosureLabels = DisclosureLabels {
    unadjusted: "不复权",
    forward: "前复权",
    backward: "后复权",
    not_disclosed: "未披露",
    pending: "待公布",
    under_review: "审核中",
};

static ZH_HANT_DISCLOSURES: DisclosureLabels = DisclosureLabels {
    unadjusted: "未復權",
    forward: "前復權",
    backward: "後復權",
    not_disclosed: "未披露",
    pending: "待公佈",
    under_review: "審核中",
};

/// Looks up the disclosure labels for a display locale.
#[must_use]
pub const fn disclosures(locale: Locale) -> &'static DisclosureLabels {
    match locale {
        Locale::En => &EN_DISCLOSURES,
        Locale::ZhHans => &ZH_HANS_DISCLOSURES,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT_DISCLOSURES,
    }
}

use super::spec::ContractKind;

/// Localized labels of a crypto quote. The `*_term` definitions are the tooltips of the terms that need one.
#[derive(Debug)]
pub struct QuoteLabels {
    pub spot: &'static str,
    pub perpetual: &'static str,
    pub future: &'static str,
    pub change_24h: &'static str,
    pub high_24h: &'static str,
    pub low_24h: &'static str,
    pub volume_24h: &'static str,
    pub turnover_24h: &'static str,
    pub mark: &'static str,
    pub index: &'static str,
    pub funding: &'static str,
    pub next_funding: &'static str,
    pub countdown: &'static str,
    pub open_interest: &'static str,
    pub mark_term: &'static str,
    pub index_term: &'static str,
    pub funding_term: &'static str,
}

impl QuoteLabels {
    /// The label of a contract kind.
    #[must_use]
    pub const fn contract(&self, kind: ContractKind) -> &'static str {
        match kind {
            ContractKind::Spot => self.spot,
            ContractKind::Perpetual => self.perpetual,
            ContractKind::Future => self.future,
        }
    }
}

static EN_QUOTE: QuoteLabels = QuoteLabels {
    spot: "Spot",
    perpetual: "Perpetual",
    future: "Future",
    change_24h: "24h",
    high_24h: "24h high",
    low_24h: "24h low",
    volume_24h: "24h volume",
    turnover_24h: "24h turnover",
    mark: "Mark",
    index: "Index",
    funding: "Funding",
    next_funding: "Next funding",
    countdown: "Countdown",
    open_interest: "Open interest",
    mark_term: "The price margin and liquidation use",
    index_term: "Average spot price across venues",
    funding_term: "Paid between longs and shorts each interval; positive: longs pay",
};

static ZH_HANS_QUOTE: QuoteLabels = QuoteLabels {
    spot: "现货",
    perpetual: "永续",
    future: "交割",
    change_24h: "24小时",
    high_24h: "24小时最高",
    low_24h: "24小时最低",
    volume_24h: "24小时成交量",
    turnover_24h: "24小时成交额",
    mark: "标记价格",
    index: "指数价格",
    funding: "资金费率",
    next_funding: "下次结算",
    countdown: "倒计时",
    open_interest: "持仓量",
    mark_term: "计算保证金与强平所用的价格",
    index_term: "多家交易所现货价格的均值",
    funding_term: "多空双方每期互付；为正时多头支付空头",
};

// A const, so that zh-HK can take it as the base of a struct update.
const ZH_HANT_QUOTE: QuoteLabels = QuoteLabels {
    spot: "現貨",
    perpetual: "永續",
    future: "交割",
    change_24h: "24小時",
    high_24h: "24小時最高",
    low_24h: "24小時最低",
    volume_24h: "24小時成交量",
    turnover_24h: "24小時成交額",
    mark: "標記價格",
    index: "指數價格",
    funding: "資金費率",
    next_funding: "下次結算",
    countdown: "倒數計時",
    open_interest: "未平倉量",
    mark_term: "計算保證金與強平所用的價格",
    index_term: "多家交易所現貨價格的均值",
    funding_term: "多空雙方每期互付；為正時多頭支付空頭",
};

// Hong Kong market terms; everything else is zh-Hant.
const ZH_HK_QUOTE: QuoteLabels = QuoteLabels {
    future: "期貨",
    open_interest: "未平倉合約",
    mark_term: "計算保證金及強制平倉所用的價格",
    ..ZH_HANT_QUOTE
};

/// Looks up the crypto quote labels for a display locale.
#[must_use]
pub const fn quote_labels(locale: Locale) -> &'static QuoteLabels {
    match locale {
        Locale::En => &EN_QUOTE,
        Locale::ZhHans => &ZH_HANS_QUOTE,
        Locale::ZhHant => &ZH_HANT_QUOTE,
        Locale::ZhHk => &ZH_HK_QUOTE,
    }
}

use super::spec::{SignalCategory, SignalSide};
use crate::core::signals::{Age, Regime};

/// Localized signal labels: sides, categories, regimes and ages. Position terms only: none reads as advice.
#[derive(Debug)]
pub struct SignalLabels {
    pub long: &'static str,
    pub short: &'static str,
    pub funding: &'static str,
    pub open_interest: &'static str,
    pub liquidation: &'static str,
    pub technical: &'static str,
    pub long_build_up: &'static str,
    pub short_covering: &'static str,
    pub short_build_up: &'static str,
    pub long_liquidation: &'static str,
    /// What the gauge is to a screen reader.
    pub bias: &'static str,
    pub just_now: &'static str,
    pub minutes_ago: fn(u32) -> String,
    pub hours_ago: fn(u32) -> String,
    pub days_ago: fn(u32) -> String,
    /// A strength step out of the steps, for screen readers.
    pub strength: fn(u32, u32) -> String,
}

impl SignalLabels {
    /// The label of a side.
    #[must_use]
    pub const fn side(&self, side: SignalSide) -> &'static str {
        match side {
            SignalSide::Long => self.long,
            SignalSide::Short => self.short,
        }
    }

    /// The tag of a category.
    #[must_use]
    pub const fn category(&self, category: SignalCategory) -> &'static str {
        match category {
            SignalCategory::Funding => self.funding,
            SignalCategory::OpenInterest => self.open_interest,
            SignalCategory::Liquidation => self.liquidation,
            SignalCategory::Technical => self.technical,
        }
    }

    /// The label of a regime.
    #[must_use]
    pub const fn regime(&self, regime: Regime) -> &'static str {
        match regime {
            Regime::LongBuildUp => self.long_build_up,
            Regime::ShortCovering => self.short_covering,
            Regime::ShortBuildUp => self.short_build_up,
            Regime::LongLiquidation => self.long_liquidation,
        }
    }

    /// How long ago, in its largest whole unit.
    #[must_use]
    pub fn age(&self, age: Age) -> String {
        match age {
            Age::JustNow => self.just_now.to_owned(),
            Age::Minutes(n) => (self.minutes_ago)(n),
            Age::Hours(n) => (self.hours_ago)(n),
            Age::Days(n) => (self.days_ago)(n),
        }
    }
}

static EN_SIGNALS: SignalLabels = SignalLabels {
    long: "Long",
    short: "Short",
    funding: "Funding",
    open_interest: "Open interest",
    liquidation: "Liquidation",
    technical: "Technical",
    long_build_up: "Long build-up",
    short_covering: "Short covering",
    short_build_up: "Short build-up",
    long_liquidation: "Long liquidation",
    bias: "Bias",
    just_now: "Just now",
    minutes_ago: |n| format!("{n}m ago"),
    hours_ago: |n| format!("{n}h ago"),
    days_ago: |n| format!("{n}d ago"),
    strength: |step, steps| format!("Strength {step} of {steps}"),
};

static ZH_HANS_SIGNALS: SignalLabels = SignalLabels {
    long: "多头",
    short: "空头",
    funding: "资金费率",
    open_interest: "持仓量",
    liquidation: "强平",
    technical: "技术指标",
    long_build_up: "多头增仓",
    short_covering: "空头回补",
    short_build_up: "空头增仓",
    long_liquidation: "多头平仓",
    bias: "多空倾向",
    just_now: "刚刚",
    minutes_ago: |n| format!("{n} 分钟前"),
    hours_ago: |n| format!("{n} 小时前"),
    days_ago: |n| format!("{n} 天前"),
    strength: |step, steps| format!("强度 {step}/{steps}"),
};

// A const, so that zh-HK can take it as the base of a struct update.
const ZH_HANT_SIGNALS: SignalLabels = SignalLabels {
    long: "多頭",
    short: "空頭",
    funding: "資金費率",
    open_interest: "持倉量",
    liquidation: "強平",
    technical: "技術指標",
    long_build_up: "多頭增倉",
    short_covering: "空頭回補",
    short_build_up: "空頭增倉",
    long_liquidation: "多頭平倉",
    bias: "多空傾向",
    just_now: "剛剛",
    minutes_ago: |n| format!("{n} 分鐘前"),
    hours_ago: |n| format!("{n} 小時前"),
    days_ago: |n| format!("{n} 天前"),
    strength: |step, steps| format!("強度 {step}/{steps}"),
};

// Hong Kong market terms (好倉 / 淡倉, 未平倉合約); everything else is zh-Hant.
const ZH_HK_SIGNALS: SignalLabels = SignalLabels {
    long: "好倉",
    short: "淡倉",
    open_interest: "未平倉合約",
    liquidation: "強制平倉",
    long_build_up: "好倉增加",
    short_covering: "淡倉回補",
    short_build_up: "淡倉增加",
    long_liquidation: "好倉平倉",
    bias: "好淡傾向",
    ..ZH_HANT_SIGNALS
};

/// Looks up the signal labels for a display locale.
#[must_use]
pub const fn signals(locale: Locale) -> &'static SignalLabels {
    match locale {
        Locale::En => &EN_SIGNALS,
        Locale::ZhHans => &ZH_HANS_SIGNALS,
        Locale::ZhHant => &ZH_HANT_SIGNALS,
        Locale::ZhHk => &ZH_HK_SIGNALS,
    }
}

use super::spec::{PerformancePeriod, PositionSide};

/// Localized derivatives labels: position columns and sides, margin figures and the performance curve.
#[derive(Debug)]
pub struct DerivativesLabels {
    pub market: &'static str,
    pub side: &'static str,
    pub size: &'static str,
    pub position_value: &'static str,
    pub entry_price: &'static str,
    pub mark_price: &'static str,
    pub pnl_roe: &'static str,
    pub liquidation_price: &'static str,
    pub margin: &'static str,
    pub funding: &'static str,
    pub long: &'static str,
    pub short: &'static str,
    pub equity: &'static str,
    pub unrealized_pnl: &'static str,
    pub maintenance_margin: &'static str,
    pub available_balance: &'static str,
    pub margin_usage: &'static str,
    pub account_value: &'static str,
    pub pnl: &'static str,
    pub week: &'static str,
    pub month: &'static str,
    pub quarter: &'static str,
    pub all: &'static str,
    pub max_drawdown: &'static str,
}

impl DerivativesLabels {
    /// The label of a position side.
    #[must_use]
    pub const fn side(&self, side: PositionSide) -> &'static str {
        match side {
            PositionSide::Long => self.long,
            PositionSide::Short => self.short,
        }
    }

    /// The label of a performance period.
    #[must_use]
    pub const fn period(&self, period: PerformancePeriod) -> &'static str {
        match period {
            PerformancePeriod::Week => self.week,
            PerformancePeriod::Month => self.month,
            PerformancePeriod::Quarter => self.quarter,
            PerformancePeriod::All => self.all,
        }
    }
}

static EN_DERIVATIVES: DerivativesLabels = DerivativesLabels {
    market: "Market",
    side: "Side",
    size: "Size",
    position_value: "Value",
    entry_price: "Entry",
    mark_price: "Mark",
    pnl_roe: "PNL (ROE)",
    liquidation_price: "Liq. price",
    margin: "Margin",
    funding: "Funding",
    long: "Long",
    short: "Short",
    equity: "Equity",
    unrealized_pnl: "Unrealized PNL",
    maintenance_margin: "Maintenance margin",
    available_balance: "Available",
    margin_usage: "Margin usage",
    account_value: "Account value",
    pnl: "PNL",
    week: "7D",
    month: "30D",
    quarter: "90D",
    all: "All",
    max_drawdown: "Max drawdown",
};

static ZH_HANS_DERIVATIVES: DerivativesLabels = DerivativesLabels {
    market: "市场",
    side: "方向",
    size: "数量",
    position_value: "仓位价值",
    entry_price: "开仓价",
    mark_price: "标记价",
    pnl_roe: "未实现盈亏（回报率）",
    liquidation_price: "强平价",
    margin: "保证金",
    funding: "资金费",
    long: "多头",
    short: "空头",
    equity: "账户权益",
    unrealized_pnl: "未实现盈亏",
    maintenance_margin: "维持保证金",
    available_balance: "可用余额",
    margin_usage: "保证金使用率",
    account_value: "账户价值",
    pnl: "盈亏",
    week: "7天",
    month: "30天",
    quarter: "90天",
    all: "全部",
    max_drawdown: "最大回撤",
};

const ZH_HANT_DERIVATIVES: DerivativesLabels = DerivativesLabels {
    market: "市場",
    side: "方向",
    size: "數量",
    position_value: "倉位價值",
    entry_price: "開倉價",
    mark_price: "標記價",
    pnl_roe: "未實現盈虧（報酬率）",
    liquidation_price: "強平價",
    margin: "保證金",
    funding: "資金費",
    long: "多頭",
    short: "空頭",
    equity: "帳戶權益",
    unrealized_pnl: "未實現盈虧",
    maintenance_margin: "維持保證金",
    available_balance: "可用餘額",
    margin_usage: "保證金使用率",
    account_value: "帳戶價值",
    pnl: "盈虧",
    week: "7天",
    month: "30天",
    quarter: "90天",
    all: "全部",
    max_drawdown: "最大回撤",
};

// Hong Kong market terms; everything else is zh-Hant.
const ZH_HK_DERIVATIVES: DerivativesLabels = DerivativesLabels {
    pnl_roe: "未實現盈虧（回報率）",
    long: "好倉",
    short: "淡倉",
    liquidation_price: "強制平倉價",
    equity: "賬戶權益",
    account_value: "賬戶價值",
    ..ZH_HANT_DERIVATIVES
};

/// Looks up the derivatives labels for a display locale.
#[must_use]
pub const fn derivatives(locale: Locale) -> &'static DerivativesLabels {
    match locale {
        Locale::En => &EN_DERIVATIVES,
        Locale::ZhHans => &ZH_HANS_DERIVATIVES,
        Locale::ZhHant => &ZH_HANT_DERIVATIVES,
        Locale::ZhHk => &ZH_HK_DERIVATIVES,
    }
}

use crate::core::book::Side as BookSide;

/// Localized depth chart labels: the book's sides, its mid and spread, a level's fill summary and the liquidation
/// band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthLabels {
    pub bid: &'static str,
    pub ask: &'static str,
    pub mid: &'static str,
    pub spread: &'static str,
    pub from_mid: &'static str,
    pub average_price: &'static str,
    pub total: &'static str,
    pub liquidation: &'static str,
}

impl DepthLabels {
    /// The label of a book side.
    #[must_use]
    pub const fn side(&self, side: BookSide) -> &'static str {
        match side {
            BookSide::Bid => self.bid,
            BookSide::Ask => self.ask,
        }
    }
}

static EN_DEPTH: DepthLabels = DepthLabels {
    bid: "Bid",
    ask: "Ask",
    mid: "Mid",
    spread: "Spread",
    from_mid: "From mid",
    average_price: "Avg. price",
    total: "Total",
    liquidation: "Est. liquidations",
};

static ZH_HANS_DEPTH: DepthLabels = DepthLabels {
    bid: "买盘",
    ask: "卖盘",
    mid: "中间价",
    spread: "价差",
    from_mid: "距中间价",
    average_price: "成交均价",
    total: "累计",
    liquidation: "预估强平",
};

const ZH_HANT_DEPTH: DepthLabels = DepthLabels {
    bid: "買盤",
    ask: "賣盤",
    mid: "中間價",
    spread: "價差",
    from_mid: "距中間價",
    average_price: "成交均價",
    total: "累計",
    liquidation: "預估強平",
};

// Hong Kong market terms; everything else is zh-Hant.
const ZH_HK_DEPTH: DepthLabels = DepthLabels {
    liquidation: "預估強制平倉",
    ..ZH_HANT_DEPTH
};

/// Looks up the depth chart labels for a display locale.
#[must_use]
pub const fn depth(locale: Locale) -> &'static DepthLabels {
    match locale {
        Locale::En => &EN_DEPTH,
        Locale::ZhHans => &ZH_HANS_DEPTH,
        Locale::ZhHant => &ZH_HANT_DEPTH,
        Locale::ZhHk => &ZH_HK_DEPTH,
    }
}

/// Localized token supply labels: the supply tiers, the token's values and the unlock schedule's columns. The
/// schedule's date column reuses the lock-up expiry event label.
#[derive(Debug)]
pub struct SupplyLabels {
    pub circulating: &'static str,
    /// The tier unlocking within the window, given its length in days.
    pub unlocking: fn(&str) -> String,
    pub locked: &'static str,
    pub market_cap: &'static str,
    pub fully_diluted_value: &'static str,
    pub total_supply: &'static str,
    pub max_supply: &'static str,
    pub recipient: &'static str,
    pub amount: &'static str,
    pub share_of_circulating: &'static str,
    /// A token unlock, before its amount on a K-line marker.
    pub unlock: &'static str,
}

static EN_SUPPLY: SupplyLabels = SupplyLabels {
    circulating: "Circulating",
    unlocking: |days| format!("Unlocks in {days}d"),
    locked: "Locked",
    market_cap: "Market cap",
    fully_diluted_value: "FDV",
    total_supply: "Total supply",
    max_supply: "Max supply",
    recipient: "Recipient",
    amount: "Amount",
    share_of_circulating: "% of circulating",
    unlock: "Unlock",
};

static ZH_HANS_SUPPLY: SupplyLabels = SupplyLabels {
    circulating: "流通",
    unlocking: |days| format!("{days}天内解锁"),
    locked: "锁定",
    market_cap: "流通市值",
    fully_diluted_value: "完全稀释估值",
    total_supply: "总供应量",
    max_supply: "最大供应量",
    recipient: "接收方",
    amount: "数量",
    share_of_circulating: "占流通量",
    unlock: "解锁",
};

const ZH_HANT_SUPPLY: SupplyLabels = SupplyLabels {
    circulating: "流通",
    unlocking: |days| format!("{days}天內解鎖"),
    locked: "鎖定",
    market_cap: "流通市值",
    fully_diluted_value: "完全稀釋估值",
    total_supply: "總供應量",
    max_supply: "最大供應量",
    recipient: "接收方",
    amount: "數量",
    share_of_circulating: "佔流通量",
    unlock: "解鎖",
};

// Hong Kong market terms; everything else is zh-Hant.
const ZH_HK_SUPPLY: SupplyLabels = SupplyLabels {
    fully_diluted_value: "全面攤薄估值",
    ..ZH_HANT_SUPPLY
};

/// Looks up the token supply labels for a display locale.
#[must_use]
pub const fn supply(locale: Locale) -> &'static SupplyLabels {
    match locale {
        Locale::En => &EN_SUPPLY,
        Locale::ZhHans => &ZH_HANS_SUPPLY,
        Locale::ZhHant => &ZH_HANT_SUPPLY,
        Locale::ZhHk => &ZH_HK_SUPPLY,
    }
}

/// Localized funding labels: the current and predicted rates, the interval / annualized switch, a rate's percentile
/// in its history, and what screen readers say of the two charts.
#[derive(Debug)]
pub struct FundingLabels {
    pub current: &'static str,
    pub predicted: &'static str,
    pub annualized: &'static str,
    pub history: &'static str,
    pub distribution: &'static str,
    /// The interval switch's label: `8h`.
    pub interval: fn(u16) -> String,
    /// A percentile rank `0..=100`: `92nd percentile`.
    pub percentile: fn(u8) -> String,
    /// The heading of a funding matrix's column of each asset's gap between its highest and lowest venue rate.
    pub spread: &'static str,
}

fn en_interval(hours: u16) -> String {
    format!("{hours}h")
}

fn en_percentile(rank: u8) -> String {
    let suffix = match (rank % 10, rank % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{rank}{suffix} percentile")
}

fn zh_hans_interval(hours: u16) -> String {
    format!("{hours}小时")
}

fn zh_hant_interval(hours: u16) -> String {
    format!("{hours}小時")
}

fn zh_percentile(rank: u8) -> String {
    format!("第 {rank} 百分位")
}

static EN_FUNDING: FundingLabels = FundingLabels {
    current: "Current",
    predicted: "Predicted",
    annualized: "Annualized",
    history: "Funding rate history",
    distribution: "Funding rate distribution",
    interval: en_interval,
    percentile: en_percentile,
    spread: "Spread",
};

static ZH_HANS_FUNDING: FundingLabels = FundingLabels {
    current: "当期",
    predicted: "预测",
    annualized: "年化",
    history: "资金费率历史",
    distribution: "资金费率分布",
    interval: zh_hans_interval,
    percentile: zh_percentile,
    spread: "费率差",
};

// zh-HK uses the same funding terms.
static ZH_HANT_FUNDING: FundingLabels = FundingLabels {
    current: "當期",
    predicted: "預測",
    annualized: "年化",
    history: "資金費率歷史",
    distribution: "資金費率分佈",
    interval: zh_hant_interval,
    percentile: zh_percentile,
    spread: "費率差",
};

/// Looks up the funding labels for a display locale.
#[must_use]
pub const fn funding(locale: Locale) -> &'static FundingLabels {
    match locale {
        Locale::En => &EN_FUNDING,
        Locale::ZhHans => &ZH_HANS_FUNDING,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT_FUNDING,
    }
}

/// Localized order book ladder labels: its column headers. The sides, mid, spread and fill summary reuse
/// [`DepthLabels`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LadderLabels {
    pub price: &'static str,
    pub size: &'static str,
}

static EN_LADDER: LadderLabels = LadderLabels {
    price: "Price",
    size: "Size",
};

static ZH_HANS_LADDER: LadderLabels = LadderLabels {
    price: "价格",
    size: "数量",
};

const ZH_HANT_LADDER: LadderLabels = LadderLabels {
    price: "價格",
    size: "數量",
};

/// Looks up the order book ladder labels for a display locale.
#[must_use]
pub const fn ladder(locale: Locale) -> &'static LadderLabels {
    match locale {
        Locale::En => &EN_LADDER,
        Locale::ZhHans => &ZH_HANS_LADDER,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT_LADDER,
    }
}

/// Localized chip distribution labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChipLabels {
    /// The share of holdings bought below the current price.
    pub profitable: &'static str,
    pub average_cost: &'static str,
    pub price: &'static str,
}

static EN_CHIPS: ChipLabels = ChipLabels {
    profitable: "In profit",
    average_cost: "Avg. cost",
    price: "Price",
};

static ZH_HANS_CHIPS: ChipLabels = ChipLabels {
    profitable: "获利比例",
    average_cost: "平均成本",
    price: "现价",
};

const ZH_HANT_CHIPS: ChipLabels = ChipLabels {
    profitable: "獲利比例",
    average_cost: "平均成本",
    price: "現價",
};

/// Looks up the chip distribution labels for a display locale.
#[must_use]
pub const fn chips(locale: Locale) -> &'static ChipLabels {
    match locale {
        Locale::En => &EN_CHIPS,
        Locale::ZhHans => &ZH_HANS_CHIPS,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT_CHIPS,
    }
}

/// Localized words of a figure chip's spoken sentence (`figure.*` in byok-sdk).
#[derive(Debug)]
pub struct FigureLabels {
    /// A rise, by its size without mark or sign: "up 2.35%".
    pub up: fn(&str) -> String,
    /// A fall, by its size without mark or sign: "down 0.42".
    pub down: fn(&str) -> String,
    /// No move.
    pub flat: &'static str,
    /// The figure's value followed by its move: "41.85 HKD, up 1.23%".
    pub moved: fn(&str, &str) -> String,
    /// What the figure is of, its value (with its move) and its time: "Last close 41.85 HKD, as of 2026-11-27".
    pub sentence: fn(&str, &str, &str) -> String,
    /// The sentence of a chip that opens its source when pressed.
    pub opens: fn(&str) -> String,
}

static EN_FIGURE: FigureLabels = FigureLabels {
    up: |change| format!("up {change}"),
    down: |change| format!("down {change}"),
    flat: "unchanged",
    moved: |value, change| format!("{value}, {change}"),
    sentence: |label, value, as_of| format!("{label} {value}, as of {as_of}"),
    opens: |sentence| format!("{sentence}. Open its source"),
};

static ZH_HANS_FIGURE: FigureLabels = FigureLabels {
    up: |change| format!("上涨 {change}"),
    down: |change| format!("下跌 {change}"),
    flat: "持平",
    moved: |value, change| format!("{value}，{change}"),
    sentence: |label, value, as_of| format!("{label} {value}，截至 {as_of}"),
    opens: |sentence| format!("{sentence}。打开来源"),
};

static ZH_HANT_FIGURE: FigureLabels = FigureLabels {
    up: |change| format!("上升 {change}"),
    down: |change| format!("下跌 {change}"),
    flat: "持平",
    moved: |value, change| format!("{value}，{change}"),
    sentence: |label, value, as_of| format!("{label} {value}，截至 {as_of}"),
    opens: |sentence| format!("{sentence}。打開來源"),
};

/// Looks up the figure chip's spoken words for a display locale.
#[must_use]
pub const fn figures(locale: Locale) -> &'static FigureLabels {
    match locale {
        Locale::En => &EN_FIGURE,
        Locale::ZhHans => &ZH_HANS_FIGURE,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT_FIGURE,
    }
}

/// Localized names of a security profile's fields.
#[derive(Debug)]
pub struct SecurityLabels {
    pub name: &'static str,
    pub symbol: &'static str,
    pub exchange: &'static str,
    pub market: &'static str,
    pub currency: &'static str,
}

static EN_SECURITY: SecurityLabels = SecurityLabels {
    name: "Name",
    symbol: "Symbol",
    exchange: "Exchange",
    market: "Market",
    currency: "Currency",
};

static ZH_HANS_SECURITY: SecurityLabels = SecurityLabels {
    name: "名称",
    symbol: "代码",
    exchange: "交易所",
    market: "市场",
    currency: "货币",
};

const ZH_HANT_SECURITY: SecurityLabels = SecurityLabels {
    name: "名稱",
    symbol: "代碼",
    exchange: "交易所",
    market: "市場",
    currency: "貨幣",
};

static ZH_HK_SECURITY: SecurityLabels = SecurityLabels {
    symbol: "代號",
    ..ZH_HANT_SECURITY
};

/// Looks up a security profile's field names for a display locale.
#[must_use]
pub const fn securities(locale: Locale) -> &'static SecurityLabels {
    match locale {
        Locale::En => &EN_SECURITY,
        Locale::ZhHans => &ZH_HANS_SECURITY,
        Locale::ZhHant => &ZH_HANT_SECURITY,
        Locale::ZhHk => &ZH_HK_SECURITY,
    }
}

/// Localized names of a sector map's columns.
#[derive(Debug)]
pub struct SectorLabels {
    pub sector: &'static str,
    pub net_inflow: &'static str,
}

static EN_SECTOR: SectorLabels = SectorLabels {
    sector: "Sector",
    net_inflow: "Net inflow",
};

static ZH_HANS_SECTOR: SectorLabels = SectorLabels {
    sector: "板块",
    net_inflow: "净流入",
};

static ZH_HANT_SECTOR: SectorLabels = SectorLabels {
    sector: "板塊",
    net_inflow: "淨流入",
};

/// Looks up a sector map's column names for a display locale.
#[must_use]
pub const fn sectors(locale: Locale) -> &'static SectorLabels {
    match locale {
        Locale::En => &EN_SECTOR,
        Locale::ZhHans => &ZH_HANS_SECTOR,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT_SECTOR,
    }
}

use super::spec::WebScale;

/// Localized words of a web-sourced view: the mark, its dates and what the page prints.
#[derive(Debug)]
pub struct WebLabels {
    /// Says that a figure is from the web and that nobody verified it.
    pub mark: &'static str,
    pub separator: &'static str,
    pub captured_on: fn(&str) -> String,
    pub published_on: fn(&str) -> String,
    pub quotes: &'static str,
    pub sources: &'static str,
    pub printed: &'static str,
    pub row: &'static str,
    pub status: &'static str,
    pub data_date: &'static str,
    pub published: &'static str,
    pub captured: &'static str,
    pub quote: &'static str,
    pub site: &'static str,
    pub page: &'static str,
    pub address: &'static str,
    /// The scales, `hundredth` first, each as it follows the digits.
    pub scales: [&'static str; 8],
}

impl WebLabels {
    /// What follows a page's digits in `scale`.
    #[must_use]
    pub const fn scale(&self, scale: WebScale) -> &'static str {
        self.scales[match scale {
            WebScale::Hundredth => 0,
            WebScale::One => 1,
            WebScale::Thousand => 2,
            WebScale::TenThousand => 3,
            WebScale::Million => 4,
            WebScale::HundredMillion => 5,
            WebScale::Billion => 6,
            WebScale::Trillion => 7,
        }]
    }
}

static EN_WEB: WebLabels = WebLabels {
    mark: "From the web · not verified",
    separator: ", ",
    captured_on: |date| format!("Captured {date}"),
    published_on: |date| format!("Published {date}"),
    quotes: "Page wording",
    sources: "Sources",
    printed: "As printed",
    row: "Row on page",
    status: "Status",
    data_date: "Data date",
    published: "Published",
    captured: "Captured",
    quote: "Quote",
    site: "Site",
    page: "Page",
    address: "Address",
    scales: [
        " cents",
        "",
        " thousand",
        " ten thousand",
        " million",
        " hundred million",
        " billion",
        " trillion",
    ],
};

static ZH_HANS_WEB: WebLabels = WebLabels {
    mark: "网页来源 · 未核实",
    separator: "、",
    captured_on: |date| format!("读取于 {date}"),
    published_on: |date| format!("发布于 {date}"),
    quotes: "网页原文",
    sources: "来源",
    printed: "网页写法",
    row: "网页项目",
    status: "状态",
    data_date: "数据日期",
    published: "发布日期",
    captured: "读取时间",
    quote: "原文",
    site: "网站",
    page: "页面",
    address: "网址",
    scales: ["分", "", "千", "万", "百万", "亿", "十亿", "万亿"],
};

// A const, so that zh-HK can take it as the base of a struct update.
const ZH_HANT_WEB: WebLabels = WebLabels {
    mark: "網頁來源 · 未核實",
    separator: "、",
    captured_on: |date| format!("讀取於 {date}"),
    published_on: |date| format!("發佈於 {date}"),
    quotes: "網頁原文",
    sources: "來源",
    printed: "網頁寫法",
    row: "網頁項目",
    status: "狀態",
    data_date: "資料日期",
    published: "發佈日期",
    captured: "讀取時間",
    quote: "原文",
    site: "網站",
    page: "頁面",
    address: "網址",
    scales: ["分", "", "千", "萬", "百萬", "億", "十億", "萬億"],
};

static ZH_HK_WEB: WebLabels = WebLabels {
    data_date: "數據日期",
    ..ZH_HANT_WEB
};

/// Looks up the web-sourced labels for a display locale.
#[must_use]
pub const fn web(locale: Locale) -> &'static WebLabels {
    match locale {
        Locale::En => &EN_WEB,
        Locale::ZhHans => &ZH_HANS_WEB,
        Locale::ZhHant => &ZH_HANT_WEB,
        Locale::ZhHk => &ZH_HK_WEB,
    }
}
