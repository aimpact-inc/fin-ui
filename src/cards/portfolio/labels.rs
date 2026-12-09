//! The words of the asset-management cards. Names of holdings, groupings and periods come from the tool.

use crate::base::Locale;

/// Localized words and sentences of the asset-management cards.
#[derive(Debug)]
pub struct PortfolioLabels {
    pub total_assets: fn(&str) -> String,
    pub cash: fn(&str) -> String,
    pub accounts: fn(u32) -> String,
    pub today: &'static str,
    pub total_return: &'static str,
    pub since: fn(&str) -> String,
    pub annualized: &'static str,
    pub benchmark_same: fn(&str) -> String,

    pub ranges: [&'static str; 6],
    pub benchmark: fn(&str) -> String,
    pub ahead: fn(&str) -> String,
    pub behind: fn(&str) -> String,

    pub current: &'static str,
    pub target: &'static str,
    pub off_target: &'static str,
    pub over: fn(&str) -> String,
    pub under: fn(&str) -> String,
    pub on_target: &'static str,
    pub share_of: fn(&str) -> String,

    pub holding: &'static str,
    pub weight: &'static str,
    pub market_value: fn(&str) -> String,
    pub day: &'static str,
    pub gain: fn(&str) -> String,
    pub gain_percent: &'static str,
    pub trend: fn(u32) -> String,
    pub showing: fn(usize, u32) -> String,

    /// The words before and after a period's total return ("This month: portfolio", ", by contributor").
    pub contribution_intro: fn(&str) -> [String; 2],
    pub top: fn(&str) -> String,
    pub drag: fn(&str) -> String,
    pub rest: fn(usize, &str) -> String,

    pub volatility: &'static str,
    pub max_drawdown: &'static str,
    pub sharpe: &'static str,
    pub beta: &'static str,
    pub concentration: &'static str,
    pub watch: &'static str,
    pub volatility_says: fn(&str) -> String,
    pub drawdown_says: fn(&str) -> String,
    pub drawdown_dates: fn(&str, &str) -> String,
    pub sharpe_says: fn(&str) -> String,
    pub beta_says: fn(&str) -> String,
    pub concentration_says: fn(&str, bool) -> String,

    pub part: &'static str,
    pub trade: fn(&str) -> String,
    pub sell: &'static str,
    pub buy: &'static str,
    pub hold: &'static str,
    pub over_target: fn(&str, &str) -> String,
    pub under_target: fn(&str, &str) -> String,
    pub all_on_target: fn(&str) -> String,
    pub estimate: fn(&str) -> String,

    pub dividend: &'static str,
    pub distribution: &'static str,
    pub interest: &'static str,
    pub expected: &'static str,
    pub announced: &'static str,
    pub received: &'static str,
    pub upcoming: fn(u32) -> String,

    pub curve_now: fn(&str, &str) -> String,
    pub curve_versus: fn(&str, &str, &str, &str, Option<bool>) -> String,
}

static EN: PortfolioLabels = PortfolioLabels {
    total_assets: |c| format!("Total assets ({c})"),
    cash: |v| format!("Cash {v} available"),
    accounts: |n| format!("{n} accounts combined"),
    today: "Today",
    total_return: "Return to date",
    since: |d| format!("since {d}"),
    annualized: "Annualized",
    benchmark_same: |p| format!("Benchmark {p}"),

    ranges: ["1M", "3M", "6M", "YTD", "1Y", "All"],
    benchmark: |n| format!("Benchmark {n}"),
    ahead: |p| format!("Ahead by {p}"),
    behind: |p| format!("Behind by {p}"),

    current: "Now",
    target: "Target",
    off_target: "Off target",
    over: |p| format!("Over {p}"),
    under: |p| format!("Under {p}"),
    on_target: "On target",
    share_of: |l| format!("{l} share"),

    holding: "Holding",
    weight: "Weight",
    market_value: |c| format!("Value ({c})"),
    day: "Today",
    gain: |c| format!("Gain ({c})"),
    gain_percent: "Return",
    trend: |n| format!("{n}D"),
    showing: |shown, total| format!("{total} positions, top {shown} shown"),

    contribution_intro: |period| {
        [
            format!("{period}: portfolio "),
            ", by contributor".to_owned(),
        ]
    },
    top: |l| format!("Top: {l}"),
    drag: |l| format!("Biggest drag: {l}"),
    rest: |n, p| format!("Other {n}: {p}"),

    volatility: "Volatility",
    max_drawdown: "Max drawdown",
    sharpe: "Sharpe ratio",
    beta: "Market link",
    concentration: "Concentration",
    watch: "Watch",
    volatility_says: |p| format!("In a typical year it swings about {p} up or down"),
    drawdown_says: |p| format!("At worst it fell {p} from a high"),
    drawdown_dates: |peak, trough| format!(" ({peak} to {trough})"),
    sharpe_says: |x| format!("Each unit of risk earned {x} of extra return"),
    beta_says: |p| format!("When the market moves 1%, it moves about {p}"),
    concentration_says: |p, high| {
        if high {
            format!("The top 3 positions are {p}: concentrated")
        } else {
            format!("The top 3 positions are {p}: spread out")
        }
    },

    part: "Asset",
    trade: |c| format!("Trade ({c})"),
    sell: "Sell",
    buy: "Buy",
    hold: "Hold",
    over_target: |l, p| format!("{l} is {p} over target. To get back, trade about:"),
    under_target: |l, p| format!("{l} is {p} under target. To get back, trade about:"),
    all_on_target: |p| format!("Every part is within {p} of its target: nothing to trade."),
    estimate: |d| format!("Estimated at the {d} close, before fees"),

    dividend: "Dividend",
    distribution: "Distribution",
    interest: "Interest",
    expected: "Expected",
    announced: "Announced",
    received: "Received",
    upcoming: |n| format!("expected in the next {n} days"),

    curve_now: |tenor, y| format!("{tenor} at {y}."),
    curve_versus: |tenor, y, points, other, higher| match higher {
        Some(true) => format!("{tenor} at {y}, {points} higher than {other}."),
        Some(false) => format!("{tenor} at {y}, {points} lower than {other}."),
        None => format!("{tenor} at {y}, the same as {other}."),
    },
};

static ZH_HANS: PortfolioLabels = PortfolioLabels {
    total_assets: |c| format!("总资产（{c}）"),
    cash: |v| format!("现金 {v} 可用"),
    accounts: |n| format!("{n} 个账户合并"),
    today: "今日盈亏",
    total_return: "累计收益",
    since: |d| format!("自 {d}"),
    annualized: "年化收益",
    benchmark_same: |p| format!("基准同期 {p}"),

    ranges: ["1月", "3月", "6月", "今年", "1年", "全部"],
    benchmark: |n| format!("基准 {n}"),
    ahead: |p| format!("跑赢 {p}"),
    behind: |p| format!("跑输 {p}"),

    current: "当前",
    target: "目标",
    off_target: "偏离",
    over: |p| format!("超配 {p}"),
    under: |p| format!("低配 {p}"),
    on_target: "在目标内",
    share_of: |l| format!("{l}占比"),

    holding: "持仓",
    weight: "占组合",
    market_value: |c| format!("市值（{c}）"),
    day: "今日",
    gain: |c| format!("持仓盈亏（{c}）"),
    gain_percent: "盈亏率",
    trend: |n| format!("近 {n} 日"),
    showing: |shown, total| format!("共 {total} 项，显示前 {shown} 项"),

    contribution_intro: |period| [format!("{period}组合 "), "，每项对它贡献了多少".to_owned()],
    top: |l| format!("赚得最多：{l}"),
    drag: |l| format!("拖后腿：{l}"),
    rest: |n, p| format!("其余 {n} 项合计 {p}"),

    volatility: "波动",
    max_drawdown: "最大回撤",
    sharpe: "夏普比率",
    beta: "跟大盘的联动",
    concentration: "集中度",
    watch: "留意",
    volatility_says: |p| format!("一年里通常会上下浮动 {p} 左右"),
    drawdown_says: |p| format!("最多时从高点跌了 {p}"),
    drawdown_dates: |peak, trough| format!("（{peak} 至 {trough}）"),
    sharpe_says: |x| format!("每承担一份波动，换来 {x} 份超额收益"),
    beta_says: |p| format!("大盘涨 1%，组合大约涨 {p}"),
    concentration_says: |p, high| {
        if high {
            format!("前 3 大持仓占 {p}，偏集中")
        } else {
            format!("前 3 大持仓占 {p}，比较分散")
        }
    },

    part: "类别",
    trade: |c| format!("建议（{c}）"),
    sell: "卖出",
    buy: "买入",
    hold: "不动",
    over_target: |l, p| format!("{l}超出目标 {p}。按目标调回，大约要这样换："),
    under_target: |l, p| format!("{l}低于目标 {p}。按目标调回，大约要这样换："),
    all_on_target: |p| format!("各部分离目标都在 {p} 以内，不用调。"),
    estimate: |d| format!("按 {d} 收盘价估算，不含手续费"),

    dividend: "派息",
    distribution: "分红",
    interest: "利息",
    expected: "预计",
    announced: "待到账",
    received: "已到账",
    upcoming: |n| format!("未来 {n} 天预计到账"),

    curve_now: |tenor, y| format!("{tenor} {y}。"),
    curve_versus: |tenor, y, points, other, higher| match higher {
        Some(true) => format!("{tenor} {y}，比{other}高 {points}。"),
        Some(false) => format!("{tenor} {y}，比{other}低 {points}。"),
        None => format!("{tenor} {y}，与{other}持平。"),
    },
};

const ZH_HANT: PortfolioLabels = PortfolioLabels {
    total_assets: |c| format!("總資產（{c}）"),
    cash: |v| format!("現金 {v} 可用"),
    accounts: |n| format!("{n} 個賬戶合併"),
    today: "今日盈虧",
    total_return: "累計回報",
    since: |d| format!("自 {d}"),
    annualized: "年化回報",
    benchmark_same: |p| format!("基準同期 {p}"),

    ranges: ["1月", "3月", "6月", "今年", "1年", "全部"],
    benchmark: |n| format!("基準 {n}"),
    ahead: |p| format!("跑贏 {p}"),
    behind: |p| format!("跑輸 {p}"),

    current: "當前",
    target: "目標",
    off_target: "偏離",
    over: |p| format!("超配 {p}"),
    under: |p| format!("低配 {p}"),
    on_target: "在目標內",
    share_of: |l| format!("{l}佔比"),

    holding: "持倉",
    weight: "佔組合",
    market_value: |c| format!("市值（{c}）"),
    day: "今日",
    gain: |c| format!("持倉盈虧（{c}）"),
    gain_percent: "盈虧率",
    trend: |n| format!("近 {n} 日"),
    showing: |shown, total| format!("共 {total} 項，顯示前 {shown} 項"),

    contribution_intro: |period| [format!("{period}組合 "), "，每項對它貢獻了多少".to_owned()],
    top: |l| format!("賺得最多：{l}"),
    drag: |l| format!("拖後腿：{l}"),
    rest: |n, p| format!("其餘 {n} 項合計 {p}"),

    volatility: "波幅",
    max_drawdown: "最大回撤",
    sharpe: "夏普比率",
    beta: "跟大市的聯動",
    concentration: "集中度",
    watch: "留意",
    volatility_says: |p| format!("一年裏通常會上下浮動 {p} 左右"),
    drawdown_says: |p| format!("最多時從高點跌了 {p}"),
    drawdown_dates: |peak, trough| format!("（{peak} 至 {trough}）"),
    sharpe_says: |x| format!("每承擔一份波動，換來 {x} 份超額回報"),
    beta_says: |p| format!("大市升 1%，組合大約升 {p}"),
    concentration_says: |p, high| {
        if high {
            format!("前 3 大持倉佔 {p}，偏集中")
        } else {
            format!("前 3 大持倉佔 {p}，比較分散")
        }
    },

    part: "類別",
    trade: |c| format!("建議（{c}）"),
    sell: "賣出",
    buy: "買入",
    hold: "不動",
    over_target: |l, p| format!("{l}超出目標 {p}。按目標調回，大約要這樣換："),
    under_target: |l, p| format!("{l}低於目標 {p}。按目標調回，大約要這樣換："),
    all_on_target: |p| format!("各部分離目標都在 {p} 以內，不用調。"),
    estimate: |d| format!("按 {d} 收市價估算，不含手續費"),

    dividend: "派息",
    distribution: "分派",
    interest: "利息",
    expected: "預計",
    announced: "待到賬",
    received: "已到賬",
    upcoming: |n| format!("未來 {n} 天預計到賬"),

    curve_now: |tenor, y| format!("{tenor} {y}。"),
    curve_versus: |tenor, y, points, other, higher| match higher {
        Some(true) => format!("{tenor} {y}，比{other}高 {points}。"),
        Some(false) => format!("{tenor} {y}，比{other}低 {points}。"),
        None => format!("{tenor} {y}，與{other}持平。"),
    },
};

/// The words of `locale`: Hong Kong takes the Traditional Chinese ones.
#[must_use]
pub const fn portfolio_labels(locale: Locale) -> &'static PortfolioLabels {
    match locale {
        Locale::En => &EN,
        Locale::ZhHans => &ZH_HANS,
        Locale::ZhHant | Locale::ZhHk => &ZH_HANT,
    }
}
