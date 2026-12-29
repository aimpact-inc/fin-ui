//! The words of the research cards and charts. Names, sources and headlines come from the tool.

use crate::base::Locale;

/// Localized words and sentences of the research cards and charts.
#[derive(Debug)]
pub struct ResearchLabels {
    pub open: &'static str,
    pub high: &'static str,
    pub low: &'static str,
    pub previous_close: &'static str,
    pub turnover: &'static str,
    pub market_cap: &'static str,
    pub pe: &'static str,
    pub dividend_yield: &'static str,
    pub week52_low: &'static str,
    pub week52_high: &'static str,

    pub target_room: &'static str,
    pub mean: fn(&str) -> String,
    pub now: fn(&str) -> String,
    pub brokers: fn(u32) -> String,
    pub buy: &'static str,
    pub hold: &'static str,
    pub sell: &'static str,
    pub recent: &'static str,
    pub kept: &'static str,

    pub all: &'static str,
    pub positive: &'static str,
    pub neutral: &'static str,
    pub negative: &'static str,

    pub high_importance: &'static str,
    /// Low, medium and high, in words.
    pub importance: [&'static str; 3],
    pub actual: &'static str,
    pub forecast: &'static str,
    pub previous: &'static str,
    pub against_forecast: fn(&str) -> String,
    pub as_forecast: &'static str,
    pub all_day: &'static str,
    pub times_in: fn(&str) -> String,
    pub no_events: &'static str,
    /// Monday first.
    pub weekdays: [&'static str; 7],

    pub company: &'static str,
    pub price: &'static str,
    pub today: &'static str,
    pub growth: &'static str,
    pub trend: fn(u32) -> String,
    pub subject: &'static str,

    pub cheap: &'static str,
    pub fair: &'static str,
    pub rich: &'static str,
    pub cheaper_than: fn(&str, &str) -> String,

    pub today_net: &'static str,
    pub total: fn(usize) -> String,
    pub bars_daily: &'static str,
    pub cumulative: &'static str,

    pub average: &'static str,
    pub previous_close_dashed: &'static str,

    pub per_share: fn(&str) -> String,
    pub yield_now: fn(&str) -> String,
    pub streak: fn(usize) -> String,
}

static EN: ResearchLabels = ResearchLabels {
    open: "Open",
    high: "High",
    low: "Low",
    previous_close: "Prev close",
    turnover: "Turnover",
    market_cap: "Market cap",
    pe: "P/E",
    dividend_yield: "Yield",
    week52_low: "52-week low",
    week52_high: "52-week high",

    target_room: "Room to the mean target",
    mean: |v| format!("Mean {v}"),
    now: |v| format!("Now {v}"),
    brokers: |n| format!("{n} brokers' ratings"),
    buy: "Buy",
    hold: "Hold",
    sell: "Sell",
    recent: "Recent changes",
    kept: "Kept",

    all: "All",
    positive: "Positive",
    neutral: "Neutral",
    negative: "Negative",

    high_importance: "High importance",
    importance: ["Low importance", "Medium importance", "High importance"],
    actual: "Actual",
    forecast: "Forecast",
    previous: "Previous",
    against_forecast: |v| format!("{v} vs forecast"),
    as_forecast: "As forecast",
    all_day: "All day",
    times_in: |z| format!("Times in {z}"),
    no_events: "No events",
    weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],

    company: "Company",
    price: "Price",
    today: "Today",
    growth: "Revenue growth",
    trend: |n| format!("{n}D"),
    subject: "this company",

    cheap: "Cheap",
    fair: "Fair",
    rich: "Rich",
    cheaper_than: |now, share| format!("Now {now}: cheaper than {share} of the time shown."),

    today_net: "Today's net flow",
    total: |n| format!("{n}-day total"),
    bars_daily: "Bars: net flow per day",
    cumulative: "Cumulative",

    average: "Average",
    previous_close_dashed: "Dashed: previous close",

    per_share: |c| format!("Dividend per share ({c})."),
    yield_now: |p| format!(" Yield at the current price {p}."),
    streak: |n| format!(" Paid {n} years in a row."),
};

static ZH_HANS: ResearchLabels = ResearchLabels {
    open: "今开",
    high: "最高",
    low: "最低",
    previous_close: "昨收",
    turnover: "成交额",
    market_cap: "市值",
    pe: "市盈率",
    dividend_yield: "股息率",
    week52_low: "52 周最低",
    week52_high: "52 周最高",

    target_room: "平均目标价相对现价的空间",
    mean: |v| format!("平均 {v}"),
    now: |v| format!("现价 {v}"),
    brokers: |n| format!("{n} 家机构的评级"),
    buy: "买入",
    hold: "持有",
    sell: "卖出",
    recent: "最近调整",
    kept: "维持",

    all: "全部",
    positive: "利好",
    neutral: "中性",
    negative: "利空",

    high_importance: "只看重要",
    importance: ["重要性低", "重要性中", "重要性高"],
    actual: "公布值",
    forecast: "预测值",
    previous: "前值",
    against_forecast: |v| format!("较预测 {v}"),
    as_forecast: "符合预测",
    all_day: "全天",
    times_in: |z| format!("时间为 {z}"),
    no_events: "没有事件",
    weekdays: ["周一", "周二", "周三", "周四", "周五", "周六", "周日"],

    company: "公司",
    price: "现价",
    today: "今日",
    growth: "营收增速",
    trend: |n| format!("近 {n} 日"),
    subject: "本公司",

    cheap: "低估",
    fair: "合理",
    rich: "高估",
    cheaper_than: |now, share| format!("现在 {now}，比这段时间里 {share} 的时间便宜。"),

    today_net: "今日净流入",
    total: |n| format!("近 {n} 日累计"),
    bars_daily: "柱：每天净流入",
    cumulative: "累计",

    average: "均价",
    previous_close_dashed: "虚线为昨收",

    per_share: |c| format!("每股分红（{c}）。"),
    yield_now: |p| format!("按现价算股息率 {p}。"),
    streak: |n| format!("连续 {n} 年分红。"),
};

const ZH_HANT: ResearchLabels = ResearchLabels {
    open: "今開",
    high: "最高",
    low: "最低",
    previous_close: "昨收",
    turnover: "成交額",
    market_cap: "市值",
    pe: "市盈率",
    dividend_yield: "股息率",
    week52_low: "52 週最低",
    week52_high: "52 週最高",

    target_room: "平均目標價相對現價的空間",
    mean: |v| format!("平均 {v}"),
    now: |v| format!("現價 {v}"),
    brokers: |n| format!("{n} 家機構的評級"),
    buy: "買入",
    hold: "持有",
    sell: "賣出",
    recent: "最近調整",
    kept: "維持",

    all: "全部",
    positive: "利好",
    neutral: "中性",
    negative: "利淡",

    high_importance: "只看重要",
    importance: ["重要性低", "重要性中", "重要性高"],
    actual: "公布值",
    forecast: "預測值",
    previous: "前值",
    against_forecast: |v| format!("較預測 {v}"),
    as_forecast: "符合預測",
    all_day: "全天",
    times_in: |z| format!("時間為 {z}"),
    no_events: "沒有事件",
    weekdays: ["週一", "週二", "週三", "週四", "週五", "週六", "週日"],

    company: "公司",
    price: "現價",
    today: "今日",
    growth: "營收增速",
    trend: |n| format!("近 {n} 日"),
    subject: "本公司",

    cheap: "低估",
    fair: "合理",
    rich: "高估",
    cheaper_than: |now, share| format!("現在 {now}，比這段時間裏 {share} 的時間便宜。"),

    today_net: "今日淨流入",
    total: |n| format!("近 {n} 日累計"),
    bars_daily: "柱：每天淨流入",
    cumulative: "累計",

    average: "均價",
    previous_close_dashed: "虛線為昨收",

    per_share: |c| format!("每股派息（{c}）。"),
    yield_now: |p| format!("按現價計股息率 {p}。"),
    streak: |n| format!("連續 {n} 年派息。"),
};

/// Hong Kong market words over the Traditional Chinese ones.
const ZH_HK: ResearchLabels = ResearchLabels {
    open: "開市",
    previous_close: "前收市",
    ..ZH_HANT
};

/// The words of `locale`.
#[must_use]
pub const fn research_labels(locale: Locale) -> &'static ResearchLabels {
    match locale {
        Locale::En => &EN,
        Locale::ZhHans => &ZH_HANS,
        Locale::ZhHant => &ZH_HANT,
        Locale::ZhHk => &ZH_HK,
    }
}
