#!/usr/bin/env python3
"""Generate golden test fixtures for fin-ui::core::stats using QuantStats, pandas, and numpy.

QuantStats is invoked strictly as a black-box test oracle on deterministic
synthetic daily return series. Run from the repository root with:

    tools/goldens/.venv/bin/python tools/goldens/stats.py
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import pandas as pd
import quantstats as qs

SEED = 20260401
PERIODS_PER_YEAR = 252
ROLLING_WINDOW = 63
VAR_CONFIDENCE = 0.95
HISTOGRAM_BINS = 12


def build_synthetic_data() -> tuple[pd.DatetimeIndex, pd.Series, dict[str, pd.Series], dict[str, pd.Series]]:
    """Create 3 seeded synthetic daily return series, a benchmark, and 2 factors."""
    rng = np.random.default_rng(SEED)
    dates = pd.bdate_range("2022-01-03", "2024-06-28")
    n = len(dates)

    # Two weakly correlated factor series.
    factor_mkt_arr = rng.normal(0.00035, 0.0105, n)
    factor_val_arr = 0.15 * factor_mkt_arr + rng.normal(0.00010, 0.0065, n)

    # Broad market benchmark correlated with market factor.
    benchmark_arr = 0.95 * factor_mkt_arr + rng.normal(0.00005, 0.0025, n)

    # Series 1: steady positive drift, full drawdown recoveries, includes exact 0.0 flat days.
    steady_arr = (
        0.00028
        + 0.85 * factor_mkt_arr
        + 0.30 * factor_val_arr
        + rng.normal(0.0, 0.0045, n)
    )
    steady_arr[[15, 120, 310, 505]] = 0.0

    # Series 2: starts with a negative return on day 0, experiences an unrecovered drawdown at the end.
    unrec_arr = (
        0.00045
        + 1.10 * factor_mkt_arr
        - 0.20 * factor_val_arr
        + rng.normal(0.0, 0.0080, n)
    )
    unrec_arr[0] = -0.015
    # Inject a pronounced drawdown regime in the last 90 business days that does not recover.
    unrec_arr[-90:-20] -= 0.0055
    unrec_arr[-20:] += 0.0010

    # Series 3: negative-drift strategy with negative value loading, exercising
    # negative cumulative return, CAGR, Sharpe, Sortino, and Calmar.
    mean_rev_arr = (
        -0.00065
        + 0.40 * factor_mkt_arr
        - 0.55 * factor_val_arr
        + rng.normal(0.0, 0.0060, n)
    )

    benchmark = pd.Series(benchmark_arr, index=dates, name="benchmark")
    factors = {
        "factor_mkt": pd.Series(factor_mkt_arr, index=dates, name="factor_mkt"),
        "factor_val": pd.Series(factor_val_arr, index=dates, name="factor_val"),
    }
    series = {
        "steady_growth": pd.Series(steady_arr, index=dates, name="steady_growth"),
        "drawdown_unrecovered": pd.Series(unrec_arr, index=dates, name="drawdown_unrecovered"),
        "mean_reverting": pd.Series(mean_rev_arr, index=dates, name="mean_reverting"),
    }
    return dates, benchmark, factors, series


def compute_drawdown_oracle(r: pd.Series, dd: pd.Series) -> dict:
    """Compute exact peak, trough, and recovery dates from the wealth curve plus QuantStats details."""
    wealth = (1.0 + r).cumprod()
    running_peak = 1.0
    peak_idx: int | None = None
    worst_dd = 0.0
    worst_peak_idx: int | None = None
    worst_peak_wealth = 1.0
    worst_trough_idx = 0

    for i, w in enumerate(wealth.to_numpy()):
        if w >= running_peak:
            running_peak = float(w)
            peak_idx = i
        cur_dd = float(w) / running_peak - 1.0
        if cur_dd < worst_dd:
            worst_dd = cur_dd
            worst_peak_idx = peak_idx
            worst_peak_wealth = running_peak
            worst_trough_idx = i

    recovery_idx: int | None = None
    for i in range(worst_trough_idx + 1, len(wealth)):
        if float(wealth.iloc[i]) >= worst_peak_wealth:
            recovery_idx = i
            break

    details = qs.stats.drawdown_details(dd)
    worst_row_idx = details["max drawdown"].idxmin()
    qs_worst = details.loc[worst_row_idx]

    return {
        "value": float(qs.stats.max_drawdown(r)),
        "peak_date": r.index[worst_peak_idx].strftime("%Y-%m-%d") if worst_peak_idx is not None else None,
        "trough_date": r.index[worst_trough_idx].strftime("%Y-%m-%d"),
        "recovery_date": r.index[recovery_idx].strftime("%Y-%m-%d") if recovery_idx is not None else None,
        "quantstats_details_worst": {
            "start": str(qs_worst["start"]),
            "valley": str(qs_worst["valley"]),
            "end": str(qs_worst["end"]),
            "max_drawdown_pct": float(qs_worst["max drawdown"]),
        },
    }


def compute_monthly_table(r: pd.Series) -> list[dict]:
    """Extract QuantStats monthly/EOY compounded return table, keeping missing months as null."""
    qs_table = qs.stats.monthly_returns(r, eoy=True, compounded=True)
    month_cols = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"]
    present_ym = set(zip(r.index.year.tolist(), r.index.month.tolist()))

    rows = []
    for year in qs_table.index.tolist():
        year_int = int(year)
        months: list[float | None] = []
        for m_idx, col in enumerate(month_cols, start=1):
            if (year_int, m_idx) in present_ym:
                months.append(float(qs_table.loc[year, col]))
            else:
                months.append(None)
        rows.append(
            {
                "year": year_int,
                "months": months,
                "year_return": float(qs_table.loc[year, "EOY"]),
            }
        )
    return rows


def compute_ols_oracle(y: pd.Series, factors: list[pd.Series]) -> dict:
    """Compute OLS regression with intercept via numpy.linalg.lstsq."""
    y_arr = y.to_numpy(dtype=np.float64)
    n = len(y_arr)
    x_cols = [np.ones(n, dtype=np.float64)] + [f.to_numpy(dtype=np.float64) for f in factors]
    x_mat = np.column_stack(x_cols)
    p = x_mat.shape[1]
    dof = n - p

    theta, _, _, _ = np.linalg.lstsq(x_mat, y_arr, rcond=None)
    residuals = y_arr - x_mat @ theta
    ssr = float(np.sum(residuals**2))
    sst = float(np.sum((y_arr - np.mean(y_arr)) ** 2))
    r_squared = 1.0 - ssr / sst
    adj_r_squared = 1.0 - (1.0 - r_squared) * (n - 1) / dof
    resid_se = float(np.sqrt(ssr / dof))
    cov_theta = (ssr / dof) * np.linalg.inv(x_mat.T @ x_mat)
    se = np.sqrt(np.diag(cov_theta))

    return {
        "intercept": float(theta[0]),
        "betas": [float(b) for b in theta[1:]],
        "r_squared": float(r_squared),
        "adjusted_r_squared": float(adj_r_squared),
        "residual_std_error": resid_se,
        "intercept_std_error": float(se[0]),
        "beta_std_errors": [float(s) for s in se[1:]],
        "degrees_of_freedom": int(dof),
    }


def rolling_to_pairs(s: pd.Series) -> list[list]:
    valid = s.dropna()
    return [[idx.strftime("%Y-%m-%d"), float(val)] for idx, val in valid.items()]


def main() -> None:
    dates, benchmark, factors, series_map = build_synthetic_data()
    factor_list = [factors["factor_mkt"], factors["factor_val"]]

    series_payload = {}
    for name, r in series_map.items():
        dd = qs.stats.to_drawdown_series(r)
        greeks = qs.stats.greeks(r, benchmark, periods=float(PERIODS_PER_YEAR))
        hist_counts, hist_edges = np.histogram(r.to_numpy(), bins=HISTOGRAM_BINS)

        rv = qs.stats.rolling_volatility(
            r, rolling_period=ROLLING_WINDOW, periods_per_year=PERIODS_PER_YEAR
        )
        rs0 = qs.stats.rolling_sharpe(
            r, rf=0.0, rolling_period=ROLLING_WINDOW, periods_per_year=PERIODS_PER_YEAR
        )
        rs004 = qs.stats.rolling_sharpe(
            r, rf=0.04, rolling_period=ROLLING_WINDOW, periods_per_year=PERIODS_PER_YEAR
        )

        series_payload[name] = {
            "returns": [float(x) for x in r.to_numpy()],
            "cumulative_return": float(qs.stats.comp(r)),
            "cagr": float(qs.stats.cagr(r, rf=0.0, periods=PERIODS_PER_YEAR)),
            "annualized_volatility": float(qs.stats.volatility(r, periods=PERIODS_PER_YEAR)),
            "sharpe_rf0": float(qs.stats.sharpe(r, rf=0.0, periods=PERIODS_PER_YEAR)),
            "sharpe_rf004": float(qs.stats.sharpe(r, rf=0.04, periods=PERIODS_PER_YEAR)),
            "sortino_rf0": float(qs.stats.sortino(r, rf=0.0, periods=PERIODS_PER_YEAR)),
            "sortino_rf004": float(qs.stats.sortino(r, rf=0.04, periods=PERIODS_PER_YEAR)),
            "max_drawdown": compute_drawdown_oracle(r, dd),
            "drawdown_series": [float(x) for x in dd.to_numpy()],
            "calmar": float(qs.stats.calmar(r, periods=PERIODS_PER_YEAR)),
            "win_rate": float(qs.stats.win_rate(r)),
            "payoff_ratio": float(qs.stats.payoff_ratio(r)),
            "profit_factor": float(qs.stats.profit_factor(r)),
            "var_95_historical": float(np.quantile(r.to_numpy(), 1.0 - VAR_CONFIDENCE)),
            "var_95_quantstats_parametric": float(qs.stats.var(r, confidence=VAR_CONFIDENCE)),
            "cvar_95_historical": float(
                qs.stats.cvar(r, confidence=VAR_CONFIDENCE, method="historical")
            ),
            "skew": float(qs.stats.skew(r)),
            "kurtosis": float(qs.stats.kurtosis(r)),
            "monthly_yearly_returns": compute_monthly_table(r),
            "rolling_volatility": rolling_to_pairs(rv),
            "rolling_sharpe_rf0": rolling_to_pairs(rs0),
            "rolling_sharpe_rf004": rolling_to_pairs(rs004),
            "beta_vs_benchmark": float(greeks["beta"]),
            "correlation_vs_benchmark": float(r.corr(benchmark)),
            "histogram": {
                "edges": [float(e) for e in hist_edges],
                "counts": [int(c) for c in hist_counts],
            },
            "ols_factors": compute_ols_oracle(r, factor_list),
        }

    corr_order = [
        "steady_growth",
        "drawdown_unrecovered",
        "mean_reverting",
        "benchmark",
        "factor_mkt",
        "factor_val",
    ]
    corr_df = pd.DataFrame(
        {
            "steady_growth": series_map["steady_growth"],
            "drawdown_unrecovered": series_map["drawdown_unrecovered"],
            "mean_reverting": series_map["mean_reverting"],
            "benchmark": benchmark,
            "factor_mkt": factors["factor_mkt"],
            "factor_val": factors["factor_val"],
        }
    )[corr_order].corr()

    fixture = {
        "metadata": {
            "seed": SEED,
            "quantstats_version": qs.__version__,
            "pandas_version": pd.__version__,
            "numpy_version": np.__version__,
            "periods_per_year": PERIODS_PER_YEAR,
            "rolling_window": ROLLING_WINDOW,
            "var_confidence": VAR_CONFIDENCE,
            "histogram_bins": HISTOGRAM_BINS,
        },
        "dates": [d.strftime("%Y-%m-%d") for d in dates],
        "benchmark": [float(x) for x in benchmark.to_numpy()],
        "factors": {
            "factor_mkt": [float(x) for x in factors["factor_mkt"].to_numpy()],
            "factor_val": [float(x) for x in factors["factor_val"].to_numpy()],
        },
        "series": series_payload,
        "correlation_matrix": {
            "names": corr_order,
            "values": [[float(v) for v in row] for row in corr_df.to_numpy()],
        },
    }

    out_path = Path("tests/fixtures/stats.json")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(fixture, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {out_path} ({out_path.stat().st_size} bytes)")
    for name, payload in series_payload.items():
        mdd = payload["max_drawdown"]
        print(
            f"  {name}: cum={payload['cumulative_return']:.4f}, cagr={payload['cagr']:.4f}, "
            f"vol={payload['annualized_volatility']:.4f}, sharpe0={payload['sharpe_rf0']:.4f}, "
            f"mdd={mdd['value']:.4f} (peak={mdd['peak_date']}, trough={mdd['trough_date']}, rec={mdd['recovery_date']})"
        )


if __name__ == "__main__":
    main()
