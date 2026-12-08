use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use fin_ui::core::stats::{
    Date, ReturnPoint, ReturnSeries, StatsConfig, StatsError, TRADING_DAYS_PER_YEAR,
    annualized_volatility, beta, cagr, calmar_ratio, correlation, correlation_matrix,
    cumulative_return, drawdown_series, histogram, historical_cvar, historical_var, kurtosis,
    max_drawdown, monthly_yearly_returns, ols_factor_exposures, payoff_ratio, portfolio_stats,
    profit_factor, rolling_sharpe, rolling_volatility, sharpe_ratio, skewness, sortino_ratio,
    win_rate,
};

const TOL: f64 = 1e-9;

fn assert_close(actual: f64, expected: f64, label: &str) {
    assert!(
        actual.is_finite(),
        "{label}: actual value is not finite ({actual})"
    );
    let diff = (actual - expected).abs();
    assert!(
        diff <= TOL,
        "{label}: expected {expected:.15}, got {actual:.15} (diff = {diff:.3e} > {TOL:.1e})"
    );
}

// ---------------------------------------------------------------------------
// Minimal zero-dependency JSON parser for reading tests/fixtures/stats.json
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Json {
    Null,
    Number(f64),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    fn as_object(&self) -> &BTreeMap<String, Json> {
        match self {
            Self::Object(map) => map,
            other => panic!("expected JSON object, got {other:?}"),
        }
    }

    fn as_array(&self) -> &[Json] {
        match self {
            Self::Array(arr) => arr,
            other => panic!("expected JSON array, got {other:?}"),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::Str(s) => s,
            other => panic!("expected JSON string, got {other:?}"),
        }
    }

    fn as_f64(&self) -> f64 {
        match self {
            Self::Number(n) => *n,
            other => panic!("expected JSON number, got {other:?}"),
        }
    }

    fn as_usize(&self) -> usize {
        let n = self.as_f64();
        assert!(
            n >= 0.0 && n.fract() == 0.0,
            "expected non-negative int, got {n}"
        );
        n as usize
    }

    fn as_i32(&self) -> i32 {
        let n = self.as_f64();
        assert!(n.fract() == 0.0, "expected integer, got {n}");
        n as i32
    }

    fn as_opt_str(&self) -> Option<&str> {
        match self {
            Self::Null => None,
            Self::Str(s) => Some(s),
            other => panic!("expected JSON string or null, got {other:?}"),
        }
    }

    fn as_opt_f64(&self) -> Option<f64> {
        match self {
            Self::Null => None,
            Self::Number(n) => Some(*n),
            other => panic!("expected JSON number or null, got {other:?}"),
        }
    }

    fn field(&self, key: &str) -> &Json {
        self.as_object()
            .get(key)
            .unwrap_or_else(|| panic!("missing JSON key `{key}`"))
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn parse(input: &'a str) -> Json {
        let mut parser = Self {
            bytes: input.as_bytes(),
            pos: 0,
        };
        let value = parser.parse_value();
        parser.skip_ws();
        assert_eq!(parser.pos, parser.bytes.len(), "trailing bytes in JSON");
        value
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> u8 {
        self.bytes[self.pos]
    }

    fn parse_value(&mut self) -> Json {
        self.skip_ws();
        match self.peek() {
            b'n' => {
                self.expect_bytes(b"null");
                Json::Null
            }
            b'"' => Json::Str(self.parse_string()),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            b'-' | b'0'..=b'9' => Json::Number(self.parse_number()),
            other => panic!("unexpected byte `{}` at pos {}", other as char, self.pos),
        }
    }

    fn expect_bytes(&mut self, expected: &[u8]) {
        assert!(
            self.bytes[self.pos..].starts_with(expected),
            "expected {:?} at pos {}",
            std::str::from_utf8(expected),
            self.pos
        );
        self.pos += expected.len();
    }

    fn parse_string(&mut self) -> String {
        assert_eq!(self.bytes[self.pos], b'"');
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return out,
                b'\\' => {
                    let esc = self.bytes[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .expect("valid utf8 hex escape");
                            self.pos += 4;
                            let code = u32::from_str_radix(hex, 16).expect("valid hex escape");
                            out.push(char::from_u32(code).expect("valid unicode scalar"));
                        }
                        other => panic!("unsupported JSON escape \\{}", other as char),
                    }
                }
                other => out.push(other as char),
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_number(&mut self) -> f64 {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && matches!(
                self.bytes[self.pos],
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
            )
        {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).expect("valid ascii number");
        s.parse::<f64>()
            .unwrap_or_else(|e| panic!("failed to parse JSON number `{s}`: {e}"))
    }

    fn parse_array(&mut self) -> Json {
        assert_eq!(self.bytes[self.pos], b'[');
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == b']' {
            self.pos += 1;
            return Json::Array(items);
        }
        loop {
            items.push(self.parse_value());
            self.skip_ws();
            match self.peek() {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Json::Array(items);
                }
                other => panic!(
                    "expected `,` or `]` at pos {}, got {}",
                    self.pos, other as char
                ),
            }
        }
    }

    fn parse_object(&mut self) -> Json {
        assert_eq!(self.bytes[self.pos], b'{');
        self.pos += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == b'}' {
            self.pos += 1;
            return Json::Object(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_string();
            self.skip_ws();
            assert_eq!(
                self.bytes[self.pos], b':',
                "expected `:` at pos {}",
                self.pos
            );
            self.pos += 1;
            let value = self.parse_value();
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Json::Object(map);
                }
                other => panic!(
                    "expected `,` or `}}` at pos {}, got {}",
                    self.pos, other as char
                ),
            }
        }
    }
}

fn load_fixture() -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stats.json");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()));
    JsonParser::parse(&raw)
}

fn parse_dates(json: &Json) -> Vec<Date> {
    json.as_array()
        .iter()
        .map(|d| Date::from_iso(d.as_str()).expect("valid fixture date"))
        .collect()
}

fn parse_f64_vec(json: &Json) -> Vec<f64> {
    json.as_array().iter().map(Json::as_f64).collect()
}

// ---------------------------------------------------------------------------
// Golden oracle tests against tests/fixtures/stats.json (QuantStats + numpy/pandas)
// ---------------------------------------------------------------------------

#[test]
fn golden_series_metrics_match_quantstats_within_1e_9() {
    let fixture = load_fixture();
    let meta = fixture.field("metadata");
    let periods = meta.field("periods_per_year").as_f64();
    let window = meta.field("rolling_window").as_usize();
    let var_conf = meta.field("var_confidence").as_f64();
    let hist_bins = meta.field("histogram_bins").as_usize();

    let dates = parse_dates(fixture.field("dates"));
    let benchmark = ReturnSeries::new(dates.clone(), parse_f64_vec(fixture.field("benchmark")))
        .expect("valid benchmark series");
    let factor_mkt = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(fixture.field("factors").field("factor_mkt")),
    )
    .expect("valid factor_mkt series");
    let factor_val = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(fixture.field("factors").field("factor_val")),
    )
    .expect("valid factor_val series");

    let series_names = ["steady_growth", "drawdown_unrecovered", "mean_reverting"];

    for name in series_names {
        let entry = fixture.field("series").field(name);
        let series = ReturnSeries::new(dates.clone(), parse_f64_vec(entry.field("returns")))
            .expect("valid synthetic series");

        // Core return & dispersion metrics vs QuantStats
        assert_close(
            cumulative_return(&series).unwrap(),
            entry.field("cumulative_return").as_f64(),
            &format!("{name}.cumulative_return"),
        );
        assert_close(
            cagr(&series, periods).unwrap(),
            entry.field("cagr").as_f64(),
            &format!("{name}.cagr"),
        );
        assert_close(
            annualized_volatility(&series, periods).unwrap(),
            entry.field("annualized_volatility").as_f64(),
            &format!("{name}.annualized_volatility"),
        );
        assert_close(
            sharpe_ratio(&series, 0.0, periods).unwrap(),
            entry.field("sharpe_rf0").as_f64(),
            &format!("{name}.sharpe_rf0"),
        );
        assert_close(
            sharpe_ratio(&series, 0.04, periods).unwrap(),
            entry.field("sharpe_rf004").as_f64(),
            &format!("{name}.sharpe_rf004"),
        );
        assert_close(
            sortino_ratio(&series, 0.0, periods).unwrap(),
            entry.field("sortino_rf0").as_f64(),
            &format!("{name}.sortino_rf0"),
        );
        assert_close(
            sortino_ratio(&series, 0.04, periods).unwrap(),
            entry.field("sortino_rf004").as_f64(),
            &format!("{name}.sortino_rf004"),
        );

        // Drawdown series and max drawdown (peak / trough / recovery dates)
        let dd_curve = drawdown_series(&series).unwrap();
        let expected_dd = parse_f64_vec(entry.field("drawdown_series"));
        assert_eq!(dd_curve.len(), expected_dd.len());
        for (i, (pt, &exp)) in dd_curve.iter().zip(expected_dd.iter()).enumerate() {
            assert_eq!(pt.date, dates[i]);
            assert_close(pt.value, exp, &format!("{name}.drawdown_series[{i}]"));
        }

        // Convention note vs QuantStats drawdown_details:
        // QuantStats reports the first and last *underwater* dates (`start` / `end`)
        // and uses the final series date as `end` even when unrecovered. fin-ui
        // reports the high-water-mark `peak_date`, `trough_date`, and
        // `recovery_date: Option<Date>` (`None` when unrecovered). Both magnitude
        // (`value`) and `trough_date` (`valley`) match QuantStats directly.
        let mdd = max_drawdown(&series).unwrap();
        let mdd_json = entry.field("max_drawdown");
        assert_close(
            mdd.value,
            mdd_json.field("value").as_f64(),
            &format!("{name}.max_drawdown.value"),
        );
        let exp_peak = mdd_json
            .field("peak_date")
            .as_opt_str()
            .map(|s| Date::from_iso(s).unwrap());
        let exp_trough = Date::from_iso(mdd_json.field("trough_date").as_str()).unwrap();
        let exp_recovery = mdd_json
            .field("recovery_date")
            .as_opt_str()
            .map(|s| Date::from_iso(s).unwrap());
        let qs_valley = Date::from_iso(
            mdd_json
                .field("quantstats_details_worst")
                .field("valley")
                .as_str(),
        )
        .unwrap();
        assert_eq!(mdd.peak_date, exp_peak, "{name}.max_drawdown.peak_date");
        assert_eq!(
            mdd.trough_date, exp_trough,
            "{name}.max_drawdown.trough_date"
        );
        assert_eq!(mdd.trough_date, qs_valley, "{name}.max_drawdown.qs_valley");
        assert_eq!(
            mdd.recovery_date, exp_recovery,
            "{name}.max_drawdown.recovery_date"
        );

        assert_close(
            calmar_ratio(&series, periods).unwrap(),
            entry.field("calmar").as_f64(),
            &format!("{name}.calmar"),
        );
        assert_close(
            win_rate(&series).unwrap(),
            entry.field("win_rate").as_f64(),
            &format!("{name}.win_rate"),
        );
        assert_close(
            payoff_ratio(&series).unwrap(),
            entry.field("payoff_ratio").as_f64(),
            &format!("{name}.payoff_ratio"),
        );
        assert_close(
            profit_factor(&series).unwrap(),
            entry.field("profit_factor").as_f64(),
            &format!("{name}.profit_factor"),
        );

        // Convention note vs QuantStats `var`:
        // QuantStats `qs.stats.var` implements parametric Gaussian VaR (`mu + z * sigma`),
        // whereas fin-ui `historical_var` implements empirical historical VaR (Hyndman & Fan
        // Type 7 quantile, matching `numpy.quantile(r, 1 - confidence)`). Meanwhile
        // `historical_cvar` matches QuantStats `cvar(confidence=0.95, method="historical")`.
        let var95 = historical_var(&series, var_conf).unwrap();
        assert_close(
            var95,
            entry.field("var_95_historical").as_f64(),
            &format!("{name}.var_95_historical"),
        );
        let qs_param_var = entry.field("var_95_quantstats_parametric").as_f64();
        assert!(
            (var95 - qs_param_var).abs() < 0.01,
            "{name}: historical and parametric 95% VaR should be same order of magnitude"
        );
        assert_close(
            historical_cvar(&series, var_conf).unwrap(),
            entry.field("cvar_95_historical").as_f64(),
            &format!("{name}.cvar_95_historical"),
        );

        assert_close(
            skewness(&series).unwrap(),
            entry.field("skew").as_f64(),
            &format!("{name}.skew"),
        );
        assert_close(
            kurtosis(&series).unwrap(),
            entry.field("kurtosis").as_f64(),
            &format!("{name}.kurtosis"),
        );

        // Monthly and yearly return table vs QuantStats monthly_returns
        let table = monthly_yearly_returns(&series).unwrap();
        let expected_rows = entry.field("monthly_yearly_returns").as_array();
        assert_eq!(table.rows().len(), expected_rows.len());
        for (row, exp_row) in table.rows().iter().zip(expected_rows.iter()) {
            let year = exp_row.field("year").as_i32();
            assert_eq!(row.year, year);
            assert_eq!(table.year_return(year), Some(row.year_return));
            assert_close(
                row.year_return,
                exp_row.field("year_return").as_f64(),
                &format!("{name}.table[{year}].year_return"),
            );
            let exp_months = exp_row.field("months").as_array();
            assert_eq!(exp_months.len(), 12);
            for (m_idx, exp_m) in exp_months.iter().enumerate() {
                assert_eq!(
                    table.month_return(year, (m_idx + 1) as u8),
                    row.months[m_idx]
                );
                match (row.months[m_idx], exp_m.as_opt_f64()) {
                    (Some(actual), Some(expected)) => assert_close(
                        actual,
                        expected,
                        &format!("{name}.table[{year}-{}]", m_idx + 1),
                    ),
                    (None, None) => {}
                    (actual, expected) => panic!(
                        "{name}.table[{year}-{}]: presence mismatch: actual={actual:?}, expected={expected:?}",
                        m_idx + 1
                    ),
                }
            }
        }

        // Rolling volatility & rolling Sharpe (rf=0 and rf=0.04) vs QuantStats
        let rv = rolling_volatility(&series, window, periods).unwrap();
        let exp_rv = entry.field("rolling_volatility").as_array();
        assert_eq!(rv.len(), exp_rv.len());
        for (i, (pt, pair)) in rv.iter().zip(exp_rv.iter()).enumerate() {
            let arr = pair.as_array();
            assert_eq!(pt.date, Date::from_iso(arr[0].as_str()).unwrap());
            assert_close(
                pt.value,
                arr[1].as_f64(),
                &format!("{name}.rolling_vol[{i}]"),
            );
        }

        for (rf, key) in [(0.0, "rolling_sharpe_rf0"), (0.04, "rolling_sharpe_rf004")] {
            let rs = rolling_sharpe(&series, rf, window, periods).unwrap();
            let exp_rs = entry.field(key).as_array();
            assert_eq!(rs.len(), exp_rs.len());
            for (i, (pt, pair)) in rs.iter().zip(exp_rs.iter()).enumerate() {
                let arr = pair.as_array();
                assert_eq!(pt.date, Date::from_iso(arr[0].as_str()).unwrap());
                assert_close(pt.value, arr[1].as_f64(), &format!("{name}.{key}[{i}]"));
            }
        }

        // Benchmark beta & correlation
        assert_close(
            beta(&series, &benchmark).unwrap(),
            entry.field("beta_vs_benchmark").as_f64(),
            &format!("{name}.beta"),
        );
        assert_close(
            correlation(&series, &benchmark).unwrap(),
            entry.field("correlation_vs_benchmark").as_f64(),
            &format!("{name}.correlation"),
        );

        // Histogram bins vs numpy.histogram
        let hist = histogram(&series, hist_bins).unwrap();
        let exp_hist = entry.field("histogram");
        let exp_edges = parse_f64_vec(exp_hist.field("edges"));
        let exp_counts: Vec<usize> = exp_hist
            .field("counts")
            .as_array()
            .iter()
            .map(Json::as_usize)
            .collect();
        assert_eq!(hist.bins().len(), hist_bins);
        assert_eq!(hist.total_count(), series.len());
        let mut count_sum = 0_usize;
        let mut freq_sum = 0.0_f64;
        for (k, bin) in hist.bins().iter().enumerate() {
            assert_close(bin.lower, exp_edges[k], &format!("{name}.hist[{k}].lower"));
            assert_close(
                bin.upper,
                exp_edges[k + 1],
                &format!("{name}.hist[{k}].upper"),
            );
            assert_eq!(bin.count, exp_counts[k], "{name}.hist[{k}].count");
            count_sum += bin.count;
            freq_sum += bin.frequency;
        }
        assert_eq!(count_sum, series.len());
        assert_close(freq_sum, 1.0, &format!("{name}.hist.freq_sum"));

        // OLS factor exposures vs numpy.linalg.lstsq
        let ols = ols_factor_exposures(&series, &[&factor_mkt, &factor_val]).unwrap();
        let exp_ols = entry.field("ols_factors");
        assert_close(
            ols.intercept,
            exp_ols.field("intercept").as_f64(),
            &format!("{name}.ols.intercept"),
        );
        let exp_betas = parse_f64_vec(exp_ols.field("betas"));
        assert_eq!(ols.betas.len(), exp_betas.len());
        for (j, (&actual, &expected)) in ols.betas.iter().zip(exp_betas.iter()).enumerate() {
            assert_close(actual, expected, &format!("{name}.ols.beta[{j}]"));
        }
        assert_close(
            ols.r_squared,
            exp_ols.field("r_squared").as_f64(),
            &format!("{name}.ols.r_squared"),
        );
        assert_close(
            ols.adjusted_r_squared,
            exp_ols.field("adjusted_r_squared").as_f64(),
            &format!("{name}.ols.adjusted_r_squared"),
        );
        assert_close(
            ols.residual_std_error,
            exp_ols.field("residual_std_error").as_f64(),
            &format!("{name}.ols.residual_std_error"),
        );
        assert_close(
            ols.intercept_std_error,
            exp_ols.field("intercept_std_error").as_f64(),
            &format!("{name}.ols.intercept_std_error"),
        );
        let exp_beta_se = parse_f64_vec(exp_ols.field("beta_std_errors"));
        for (j, (&actual, &expected)) in ols
            .beta_std_errors
            .iter()
            .zip(exp_beta_se.iter())
            .enumerate()
        {
            assert_close(actual, expected, &format!("{name}.ols.beta_se[{j}]"));
        }
        assert_eq!(
            ols.degrees_of_freedom,
            exp_ols.field("degrees_of_freedom").as_usize()
        );
        // Normal-equation orthogonality: residuals are orthogonal to intercept and each factor.
        let resid_sum: f64 = ols.residuals.iter().sum();
        assert_close(resid_sum, 0.0, &format!("{name}.ols.resid_sum"));
        let resid_dot_mkt: f64 = ols
            .residuals
            .iter()
            .zip(factor_mkt.returns().iter())
            .map(|(&e, &f)| e * f)
            .sum();
        assert_close(resid_dot_mkt, 0.0, &format!("{name}.ols.resid_dot_mkt"));

        // Aggregate portfolio_stats consistency check (with and without benchmark)
        let cfg = StatsConfig {
            risk_free_rate: 0.04,
            periods_per_year: periods,
            var_confidence: var_conf,
            rolling_window: window,
            histogram_bins: hist_bins,
        };
        let report_with_bench = portfolio_stats(&series, Some(&benchmark), &cfg).unwrap();
        assert_close(
            report_with_bench.sharpe,
            entry.field("sharpe_rf004").as_f64(),
            &format!("{name}.report.sharpe"),
        );
        assert_close(
            report_with_bench.sortino,
            entry.field("sortino_rf004").as_f64(),
            &format!("{name}.report.sortino"),
        );
        let bench_stats = report_with_bench
            .benchmark
            .expect("benchmark stats present");
        assert_close(
            bench_stats.beta,
            entry.field("beta_vs_benchmark").as_f64(),
            &format!("{name}.report.beta"),
        );
        assert_close(
            bench_stats.correlation,
            entry.field("correlation_vs_benchmark").as_f64(),
            &format!("{name}.report.correlation"),
        );

        let report_no_bench = portfolio_stats(&series, None, &cfg).unwrap();
        assert!(report_no_bench.benchmark.is_none());
        assert_eq!(table.month_return(2022, 0), None);
        assert_eq!(table.month_return(2022, 13), None);
        assert_eq!(table.year_return(1999), None);
    }

    // Verify recovery semantics across the 3 scenarios
    let steady = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(
            fixture
                .field("series")
                .field("steady_growth")
                .field("returns"),
        ),
    )
    .unwrap();
    let unrec = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(
            fixture
                .field("series")
                .field("drawdown_unrecovered")
                .field("returns"),
        ),
    )
    .unwrap();
    assert!(max_drawdown(&steady).unwrap().recovery_date.is_some());
    assert!(max_drawdown(&unrec).unwrap().recovery_date.is_none());
}

#[test]
fn golden_correlation_matrix_matches_pandas_within_1e_9() {
    let fixture = load_fixture();
    let dates = parse_dates(fixture.field("dates"));

    let steady = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(
            fixture
                .field("series")
                .field("steady_growth")
                .field("returns"),
        ),
    )
    .unwrap();
    let unrec = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(
            fixture
                .field("series")
                .field("drawdown_unrecovered")
                .field("returns"),
        ),
    )
    .unwrap();
    let mean_rev = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(
            fixture
                .field("series")
                .field("mean_reverting")
                .field("returns"),
        ),
    )
    .unwrap();
    let bench =
        ReturnSeries::new(dates.clone(), parse_f64_vec(fixture.field("benchmark"))).unwrap();
    let fmkt = ReturnSeries::new(
        dates.clone(),
        parse_f64_vec(fixture.field("factors").field("factor_mkt")),
    )
    .unwrap();
    let fval = ReturnSeries::new(
        dates,
        parse_f64_vec(fixture.field("factors").field("factor_val")),
    )
    .unwrap();

    let mat = correlation_matrix(&[&steady, &unrec, &mean_rev, &bench, &fmkt, &fval]).unwrap();
    let exp_rows = fixture
        .field("correlation_matrix")
        .field("values")
        .as_array();
    assert_eq!(mat.len(), 6);
    assert!(!mat.is_empty());

    for (i, exp_row) in exp_rows.iter().enumerate() {
        let vals = parse_f64_vec(exp_row);
        assert_eq!(mat.get(i, i), Some(1.0));
        for (j, &expected) in vals.iter().enumerate() {
            let actual = mat.get(i, j).unwrap();
            assert_close(actual, expected, &format!("corr[{i}][{j}]"));
            assert_eq!(mat.get(i, j), mat.get(j, i));
        }
    }
}

// ---------------------------------------------------------------------------
// Date validation, series validation, edge cases, and error-contract tests
// ---------------------------------------------------------------------------

fn seq_dates(n: usize) -> Vec<Date> {
    // Generate `n` strictly ascending valid dates starting 2024-01-01.
    let mut out = Vec::with_capacity(n);
    let mut y = 2024_i32;
    let mut m = 1_u8;
    let mut d = 1_u8;
    for _ in 0..n {
        out.push(Date::new(y, m, d).unwrap());
        d += 1;
        if d > Date::days_in_month(y, m) {
            d = 1;
            m += 1;
            if m > 12 {
                m = 1;
                y += 1;
            }
        }
    }
    out
}

#[test]
fn date_validation_and_calendar_arithmetic() {
    assert!(Date::is_leap_year(2000));
    assert!(Date::is_leap_year(2024));
    assert!(!Date::is_leap_year(1900));
    assert!(!Date::is_leap_year(2023));

    assert!(Date::new(2024, 2, 29).is_ok());
    assert!(matches!(
        Date::new(2023, 2, 29),
        Err(StatsError::InvalidDate {
            year: 2023,
            month: 2,
            day: 29
        })
    ));
    assert!(matches!(
        Date::new(2024, 0, 10),
        Err(StatsError::InvalidDate { .. })
    ));
    assert!(matches!(
        Date::new(2024, 4, 31),
        Err(StatsError::InvalidDate { .. })
    ));
    assert!(matches!(
        Date::from_iso("2024/01/01"),
        Err(StatsError::InvalidDateFormat)
    ));

    let d1 = Date::from_iso("2024-02-28").unwrap();
    let d2 = Date::from_iso("2024-03-01").unwrap();
    assert_eq!(d1.days_until(d2), 2);
    assert_eq!(d1.to_string(), "2024-02-28");
    assert_eq!(Date::from_iso("1970-01-01").unwrap().days_since_epoch(), 0);
}

#[test]
fn return_series_rejects_empty_mismatched_unsorted_and_non_finite() {
    assert_eq!(
        ReturnSeries::new(vec![], vec![]),
        Err(StatsError::EmptySeries)
    );
    assert_eq!(
        ReturnSeries::new(seq_dates(2), vec![0.01]),
        Err(StatsError::MismatchedLengths {
            expected: 2,
            actual: 1
        })
    );
    let d0 = Date::new(2024, 1, 2).unwrap();
    let d1 = Date::new(2024, 1, 2).unwrap();
    assert_eq!(
        ReturnSeries::new(vec![d0, d1], vec![0.01, 0.02]),
        Err(StatsError::UnsortedDates {
            index: 1,
            previous: d0,
            current: d1
        })
    );
    assert_eq!(
        ReturnSeries::new(seq_dates(2), vec![0.01, f64::NAN]),
        Err(StatsError::NonFiniteValue { index: 1 })
    );
    assert_eq!(
        ReturnSeries::new(seq_dates(2), vec![f64::INFINITY, 0.02]),
        Err(StatsError::NonFiniteValue { index: 0 })
    );

    let pts = [
        ReturnPoint {
            date: Date::new(2024, 1, 2).unwrap(),
            value: 0.01,
        },
        ReturnPoint {
            date: Date::new(2024, 1, 3).unwrap(),
            value: -0.005,
        },
    ];
    let s = ReturnSeries::from_points(&pts).unwrap();
    assert_eq!(s.len(), 2);
    assert_eq!(s.first_date(), Date::new(2024, 1, 2).unwrap());
    assert_eq!(s.last_date(), Date::new(2024, 1, 3).unwrap());
}

#[test]
fn zero_variance_and_zero_denominator_return_errors_never_nan() {
    let dates = seq_dates(5);
    let constant = ReturnSeries::new(dates.clone(), vec![0.01; 5]).unwrap();
    let all_zero = ReturnSeries::new(dates.clone(), vec![0.0; 5]).unwrap();
    let varied = ReturnSeries::new(dates.clone(), vec![0.01, -0.02, 0.03, -0.01, 0.02]).unwrap();
    let all_losses = ReturnSeries::new(dates, vec![-0.01, -0.02, -0.015, -0.005, -0.03]).unwrap();

    assert!(matches!(
        sharpe_ratio(&constant, 0.0, TRADING_DAYS_PER_YEAR),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        sortino_ratio(&constant, 0.0, TRADING_DAYS_PER_YEAR),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        skewness(&constant),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        kurtosis(&constant),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        histogram(&constant, 5),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        rolling_sharpe(&constant, 0.0, 3, TRADING_DAYS_PER_YEAR),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        beta(&varied, &constant),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        correlation(&varied, &constant),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        correlation_matrix(&[&varied, &constant]),
        Err(StatsError::ZeroVariance { .. })
    ));
    assert!(matches!(
        ols_factor_exposures(&constant, &[&varied]),
        Err(StatsError::ZeroVariance { .. })
    ));

    // Zero denominators
    assert!(matches!(
        calmar_ratio(&constant, TRADING_DAYS_PER_YEAR),
        Err(StatsError::ZeroDenominator { .. })
    ));
    assert!(matches!(
        win_rate(&all_zero),
        Err(StatsError::ZeroDenominator { .. })
    ));
    assert!(matches!(
        payoff_ratio(&constant),
        Err(StatsError::ZeroDenominator { .. })
    ));
    assert!(matches!(
        profit_factor(&constant),
        Err(StatsError::ZeroDenominator { .. })
    ));
    assert!(matches!(
        payoff_ratio(&all_losses),
        Err(StatsError::ZeroDenominator { .. })
    ));
    // All losses with no wins yields 0.0 profit factor (gross_wins == 0, gross_losses < 0).
    assert_eq!(profit_factor(&all_losses).unwrap(), 0.0);
}

#[test]
fn alignment_insufficient_data_and_invalid_parameters_error() {
    let s1 = ReturnSeries::new(seq_dates(1), vec![0.01]).unwrap();
    let s2 = ReturnSeries::new(seq_dates(2), vec![0.01, -0.02]).unwrap();
    let s3 = ReturnSeries::new(seq_dates(3), vec![0.01, -0.02, 0.03]).unwrap();
    let shifted = ReturnSeries::new(
        vec![
            Date::new(2024, 1, 2).unwrap(),
            Date::new(2024, 1, 4).unwrap(),
        ],
        vec![0.01, -0.02],
    )
    .unwrap();

    // Insufficient data
    assert!(matches!(
        annualized_volatility(&s1, TRADING_DAYS_PER_YEAR),
        Err(StatsError::InsufficientData {
            required: 2,
            actual: 1
        })
    ));
    assert!(matches!(
        skewness(&s2),
        Err(StatsError::InsufficientData {
            required: 3,
            actual: 2
        })
    ));
    assert!(matches!(
        kurtosis(&s3),
        Err(StatsError::InsufficientData {
            required: 4,
            actual: 3
        })
    ));
    assert!(matches!(
        rolling_volatility(&s3, 4, TRADING_DAYS_PER_YEAR),
        Err(StatsError::InsufficientData {
            required: 4,
            actual: 3
        })
    ));
    assert!(matches!(
        ols_factor_exposures(&s2, &[&s2]),
        Err(StatsError::InsufficientData {
            required: 3,
            actual: 2
        })
    ));

    // Alignment mismatches
    assert!(matches!(
        beta(&s2, &s3),
        Err(StatsError::MismatchedLengths {
            expected: 2,
            actual: 3
        })
    ));
    assert!(matches!(
        correlation(&s2, &shifted),
        Err(StatsError::MismatchedDates { index: 0, .. })
    ));
    assert_eq!(correlation_matrix(&[]), Err(StatsError::EmptySeries));
    assert_eq!(ols_factor_exposures(&s3, &[]), Err(StatsError::EmptySeries));

    // Parameter bounds
    assert!(matches!(
        cagr(&s3, 0.0),
        Err(StatsError::InvalidParameter { .. })
    ));
    assert!(matches!(
        sharpe_ratio(&s3, -1.0, TRADING_DAYS_PER_YEAR),
        Err(StatsError::InvalidParameter { .. })
    ));
    assert!(matches!(
        historical_var(&s3, 1.0),
        Err(StatsError::InvalidParameter { .. })
    ));
    assert!(matches!(
        historical_var(&s3, 0.0),
        Err(StatsError::InvalidParameter { .. })
    ));
    assert!(matches!(
        rolling_volatility(&s3, 1, TRADING_DAYS_PER_YEAR),
        Err(StatsError::InvalidParameter { .. })
    ));
    assert!(matches!(
        histogram(&s3, 0),
        Err(StatsError::InvalidParameter { .. })
    ));

    // Non-positive wealth (return <= -1.0)
    let bust = ReturnSeries::new(seq_dates(2), vec![0.05, -1.0]).unwrap();
    assert_eq!(
        cagr(&bust, TRADING_DAYS_PER_YEAR),
        Err(StatsError::NonPositiveWealth { index: 1 })
    );
    assert_eq!(
        drawdown_series(&bust),
        Err(StatsError::NonPositiveWealth { index: 1 })
    );
}

#[test]
fn drawdown_handles_initial_loss_from_pre_series_capital_and_monotone_gain() {
    let dates = seq_dates(3);
    // Worst drawdown starts from pre-series wealth 1.0 before wealth ever exceeds 1.0.
    let early_drop = ReturnSeries::new(dates.clone(), vec![-0.10, -0.10, 0.30]).unwrap();
    let mdd = max_drawdown(&early_drop).unwrap();
    assert_eq!(mdd.peak_date, None);
    assert_eq!(mdd.trough_date, dates[1]);
    assert_eq!(mdd.recovery_date, Some(dates[2]));
    assert_close(mdd.value, 0.9 * 0.9 - 1.0, "early_drop.mdd");

    // Monotonically non-decreasing series has 0 drawdown.
    let monotone = ReturnSeries::new(dates.clone(), vec![0.02, 0.0, 0.03]).unwrap();
    let mdd_zero = max_drawdown(&monotone).unwrap();
    assert_eq!(mdd_zero.value, 0.0);
    assert_eq!(mdd_zero.peak_date, Some(dates[0]));
    assert_eq!(mdd_zero.trough_date, dates[0]);
    assert_eq!(mdd_zero.recovery_date, Some(dates[0]));
}

#[test]
fn ols_recovers_exact_coefficients_matches_single_factor_beta_and_rejects_collinearity() {
    let dates = seq_dates(10);
    let f1_vals = [
        0.01, -0.02, 0.015, 0.005, -0.01, 0.02, -0.005, 0.012, -0.018, 0.008,
    ];
    let f2_vals = [
        -0.004, 0.011, 0.002, -0.009, 0.014, -0.003, 0.007, -0.012, 0.005, 0.001,
    ];
    let true_alpha = 0.0015;
    let true_b1 = 1.25;
    let true_b2 = -0.60;
    let y_vals: Vec<f64> = f1_vals
        .iter()
        .zip(f2_vals.iter())
        .map(|(&a, &b)| true_alpha + true_b1 * a + true_b2 * b)
        .collect();

    let f1 = ReturnSeries::new(dates.clone(), f1_vals.to_vec()).unwrap();
    let f2 = ReturnSeries::new(dates.clone(), f2_vals.to_vec()).unwrap();
    let y = ReturnSeries::new(dates.clone(), y_vals).unwrap();

    let exact = ols_factor_exposures(&y, &[&f1, &f2]).unwrap();
    assert_close(exact.intercept, true_alpha, "exact.intercept");
    assert_close(exact.betas[0], true_b1, "exact.beta1");
    assert_close(exact.betas[1], true_b2, "exact.beta2");
    assert_close(exact.r_squared, 1.0, "exact.r_squared");
    assert_close(exact.adjusted_r_squared, 1.0, "exact.adj_r_squared");
    assert!(exact.residual_std_error < 1e-15);

    // Single-factor OLS slope equals CAPM beta.
    let single = ols_factor_exposures(&y, &[&f1]).unwrap();
    assert_close(
        single.betas[0],
        beta(&y, &f1).unwrap(),
        "single_ols_vs_beta",
    );
    assert!(single.intercept_t_stat().is_some());
    assert_eq!(single.beta_t_stats().len(), 1);

    // Collinear factor (f_col = 2 * f1 + 0.001) must fail with SingularMatrix.
    let f_col_vals: Vec<f64> = f1_vals.iter().map(|&x| 2.0 * x + 0.001).collect();
    let f_col = ReturnSeries::new(dates.clone(), f_col_vals).unwrap();
    assert_eq!(
        ols_factor_exposures(&y, &[&f1, &f_col]),
        Err(StatsError::SingularMatrix)
    );

    // Constant factor is collinear with the intercept column.
    let f_const = ReturnSeries::new(dates, vec![0.005; 10]).unwrap();
    assert_eq!(
        ols_factor_exposures(&y, &[&f1, &f_const]),
        Err(StatsError::SingularMatrix)
    );
}
