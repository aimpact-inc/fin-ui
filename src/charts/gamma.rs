//! `<GammaExposure snapshot={…} multiplier={…} />`: an option chain's gamma exposure by strike and expiry, read by
//! color, under the levels traders read off it. The math is [`crate::core::options`]; the grid is the heatmap's.

use nsh_core::prelude::*;

use super::finance::cls;
use super::heatmap::{HeatLook, HeatScaleKind, heat_view};
use crate::base::Locale;
use crate::cards::common::{caption, tile, value_text};
use crate::cards::data::price_text;
use crate::cards::options::expiry_label;
use crate::cards::options::gamma::{GammaTerms, gamma_board, near_strikes};
use crate::cards::options::labels::option_labels;
use crate::cards::options::spec::OptionChainSnapshot;
use crate::core::format::{
    AmountUnit, Figure, Measure, NO_VALUE, format_figure, format_signed_figure,
};
use crate::core::layout::heatmap::HeatGrid;

/// The strikes the grid shows, nearest the spot; the figures count every strike.
const STRIKES: usize = 15;

/// The props of [`GammaExposure`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GammaExposureProps {
    /// The chain, as `OptionChain` takes it: its open interest and implied volatilities.
    pub snapshot: Prop<OptionChainSnapshot>,
    /// Units of the underlying in one contract, such as 100.
    pub multiplier: Prop<f64>,
    /// Risk-free rate in percent (0 by default).
    #[prop(default)]
    pub rate_percent: Prop<f64>,
    /// Dividend yield in percent (0 by default).
    #[prop(default)]
    pub dividend_yield_percent: Prop<f64>,
    /// The language the figures are written in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// What screen readers say of the grid as one element; without it, each cell is read on its own.
    pub accessibility_label: Prop<Option<SharedString>>,
}

const FIGURE: &str = "text-base font-semibold text-foreground tabular-nums";

/// The gamma exposure of a chain: the net, the strikes with the most call and put exposure, the price it changes sign
/// at, and the exposure at each strike near the spot by expiry.
///
/// Calls count as positive and puts as negative, the usual assumption that dealers hold the calls and are short the
/// puts. Its colors are the heatmap's (`heat-low`, `heat-high`), not a rise's and a fall's.
#[component]
pub fn GammaExposure(props: GammaExposureProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let board = computed(move || {
        let terms = GammaTerms {
            multiplier: props.multiplier.get(),
            rate_percent: props.rate_percent.get(),
            dividend_yield_percent: props.dividend_yield_percent.get(),
        };
        props.snapshot.with(|s| gamma_board(s, terms))
    });
    dynamic(move || {
        let locale = props.locale.get();
        let w = option_labels(locale);
        let amount = Measure::Amount(AmountUnit::One);
        let price = |v: Option<f64>| {
            tile_value(
                v.map_or_else(|| NO_VALUE.to_owned(), |v| price_text(Some(v), locale)),
                locale,
            )
        };
        props.snapshot.with(|s| {
            board.with(|b| {
                let shown = near_strikes(&b.strikes, s.spot, STRIKES);
                let grid = HeatGrid::new(
                    b.strikes[shown.clone()]
                        .iter()
                        .map(|k| price_text(Some(*k), locale))
                        .collect(),
                    s.expiries
                        .iter()
                        .map(|e| expiry_label(&e.date, e.days, locale).to_string())
                        .collect(),
                    b.cells[shown].to_vec(),
                );
                view()
                    .app_class(cls("gap-3"))
                    .child(
                        view()
                            .app_class(cls("flex-row flex-wrap gap-x-4 gap-y-3"))
                            .child(tile(
                                w.net_gamma,
                                tile_value(
                                    format_signed_figure(
                                        Figure::new(amount, b.net),
                                        locale.format(),
                                    ),
                                    locale,
                                ),
                            ))
                            .child(tile(w.call_wall, price(b.call_wall)))
                            .child(tile(w.put_wall, price(b.put_wall)))
                            .child(tile(
                                w.gamma_flip,
                                // Worked out, not quoted, so it is rounded.
                                tile_value(
                                    format_figure(
                                        Figure::new(Measure::Price { sig_digits: 5 }, b.flip),
                                        locale.format(),
                                    ),
                                    locale,
                                ),
                            )),
                    )
                    .child(caption(format!(
                        "{} · {}",
                        (w.spot)(&price_text(Some(s.spot), locale)),
                        (w.gamma_unit)(&s.currency)
                    )))
                    .children(grid.ok().map(|grid| {
                        heat_view(
                            &grid,
                            HeatLook {
                                measure: amount,
                                scale: HeatScaleKind::Diverging,
                                center: 0.0,
                                extent: None,
                                extremes: false,
                                spread_label: None,
                                locale,
                                summary: props.accessibility_label.get(),
                            },
                        )
                    }))
                    .children((b.left_out > 0).then(|| caption((w.gamma_left_out)(b.left_out))))
            })
        })
    })
}

fn tile_value(content: String, locale: Locale) -> Text {
    value_text(content, FIGURE, locale)
}
