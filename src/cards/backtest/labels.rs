//! The words of the backtest report. The words it shares with the derivatives views (sides, maximum drawdown) are
//! [`crate::cards::labels::derivatives`]'s.

use crate::base::Locale;

/// Localized words of the backtest report.
#[derive(Debug)]
pub struct BacktestLabels {
    pub net_profit: &'static str,
    pub sharpe: &'static str,
    pub profit_factor: &'static str,
    pub win_rate: &'static str,
    /// Winning and losing trades: `7 won · 5 lost`.
    pub won_lost: fn(usize, usize) -> String,
    pub trades: &'static str,
    pub average_win: &'static str,
    pub average_loss: &'static str,
    pub no_losses: &'static str,
    pub equity: &'static str,
    pub initial_capital: &'static str,
    pub drawdown: &'static str,
    pub entry: &'static str,
    pub exit: &'static str,
    pub signal: &'static str,
    pub trade_return: &'static str,
    pub pnl: &'static str,
    pub no_trades: &'static str,
    /// The trades on this page of all: `1–10 of 42`.
    pub showing: fn(usize, usize, usize) -> String,
    pub newer: &'static str,
    pub older: &'static str,
}

const EN: BacktestLabels = BacktestLabels {
    net_profit: "Net profit",
    sharpe: "Sharpe ratio",
    profit_factor: "Profit factor",
    win_rate: "Win rate",
    won_lost: |won, lost| format!("{won} won · {lost} lost"),
    trades: "Closed trades",
    average_win: "Average win",
    average_loss: "Average loss",
    no_losses: "No losing trades",
    equity: "Equity",
    initial_capital: "Starting capital",
    drawdown: "Drawdown",
    entry: "Entry",
    exit: "Exit",
    signal: "Signal",
    trade_return: "Return",
    pnl: "P&L",
    no_trades: "No closed trades in this period",
    showing: |from, to, all| format!("{from}–{to} of {all}"),
    newer: "Newer",
    older: "Older",
};

const ZH_HANS: BacktestLabels = BacktestLabels {
    net_profit: "净利润",
    sharpe: "夏普比率",
    profit_factor: "盈利因子",
    win_rate: "胜率",
    won_lost: |won, lost| format!("{won} 胜 · {lost} 负"),
    trades: "平仓交易",
    average_win: "平均盈利",
    average_loss: "平均亏损",
    no_losses: "没有亏损的交易",
    equity: "权益",
    initial_capital: "初始资金",
    drawdown: "回撤",
    entry: "开仓",
    exit: "平仓",
    signal: "信号",
    trade_return: "收益率",
    pnl: "盈亏",
    no_trades: "这段时间没有平仓交易",
    showing: |from, to, all| format!("第 {from}–{to} 笔，共 {all} 笔"),
    newer: "较新",
    older: "较早",
};

const ZH_HANT: BacktestLabels = BacktestLabels {
    net_profit: "淨利",
    sharpe: "夏普比率",
    profit_factor: "獲利因子",
    win_rate: "勝率",
    won_lost: |won, lost| format!("{won} 勝 · {lost} 負"),
    trades: "平倉交易",
    average_win: "平均獲利",
    average_loss: "平均虧損",
    no_losses: "沒有虧損的交易",
    equity: "權益",
    initial_capital: "初始資金",
    drawdown: "回撤",
    entry: "進場",
    exit: "出場",
    signal: "訊號",
    trade_return: "報酬率",
    pnl: "盈虧",
    no_trades: "這段期間沒有平倉交易",
    showing: |from, to, all| format!("第 {from}–{to} 筆，共 {all} 筆"),
    newer: "較新",
    older: "較早",
};

// Hong Kong market terms; everything else is zh-Hant.
const ZH_HK: BacktestLabels = BacktestLabels {
    net_profit: "淨利潤",
    profit_factor: "盈利因子",
    average_win: "平均盈利",
    entry: "開倉",
    exit: "平倉",
    signal: "信號",
    trade_return: "回報率",
    ..ZH_HANT
};

/// Looks up the backtest report's words for a display locale.
#[must_use]
pub const fn backtest_labels(locale: Locale) -> &'static BacktestLabels {
    match locale {
        Locale::En => &EN,
        Locale::ZhHans => &ZH_HANS,
        Locale::ZhHant => &ZH_HANT,
        Locale::ZhHk => &ZH_HK,
    }
}
