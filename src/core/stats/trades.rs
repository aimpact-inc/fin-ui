use super::StatsError;

/// Statistics over closed trades' profits, each net of its costs and in one currency.
///
/// These count trades. [`win_rate`](super::win_rate) and [`profit_factor`](super::profit_factor) count the periods of a
/// return series instead, so for one strategy the two differ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TradeStats {
    /// Closed trades, break-even ones included.
    pub trades: usize,
    /// Trades with a profit above zero.
    pub wins: usize,
    /// Trades with a profit below zero.
    pub losses: usize,
    /// `wins / trades`, so a break-even trade lowers it; `None` without trades.
    pub win_rate: Option<f64>,
    /// Gross profit over gross loss; `None` when no trade lost.
    pub profit_factor: Option<f64>,
    /// Mean profit of the winning trades; `None` without one.
    pub average_win: Option<f64>,
    /// Mean profit of the losing trades, negative; `None` without one.
    pub average_loss: Option<f64>,
}

/// Computes [`TradeStats`] over the trades' `profits`; no trades is a valid result with every figure `None`.
///
/// # Errors
/// [`StatsError::NonFiniteValue`] if a profit, or their sum, is not finite.
pub fn trade_stats(profits: &[f64]) -> Result<TradeStats, StatsError> {
    let (mut wins, mut losses) = (0_usize, 0_usize);
    let (mut gained, mut lost) = (0.0_f64, 0.0_f64);
    for (index, &profit) in profits.iter().enumerate() {
        if profit > 0.0 {
            wins += 1;
            gained += profit;
        } else if profit < 0.0 {
            losses += 1;
            lost += profit;
        }
        if !(profit.is_finite() && gained.is_finite() && lost.is_finite()) {
            return Err(StatsError::NonFiniteValue { index });
        }
    }
    let over = |sum: f64, count: usize| (count > 0).then(|| sum / count as f64);
    Ok(TradeStats {
        trades: profits.len(),
        wins,
        losses,
        win_rate: over(wins as f64, profits.len()),
        profit_factor: (losses > 0).then(|| gained / -lost),
        average_win: over(gained, wins),
        average_loss: over(lost, losses),
    })
}
