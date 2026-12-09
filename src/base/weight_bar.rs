//! A thin horizontal bar filled to a percentage of its track: a holding's share of the whole, beside its figure.

use nsh_core::prelude::*;

/// The share of the track `percent` fills, in 0–1. A value the bar cannot draw (NaN, ±∞) fills nothing, and one
/// outside 0–100 is clamped to the track's ends.
fn fill(percent: f64) -> f32 {
    if percent.is_finite() {
        (percent.clamp(0.0, 100.0) / 100.0) as f32
    } else {
        0.0
    }
}

/// A bar `percent` of 100 full, its fill in `fill_class` (a data color such as `bg-chart-3`) over a muted track,
/// with `class` for its width. The figure beside it carries the value, so the bar itself is not announced.
pub fn weight_bar(percent: f64, fill_class: &'static str, class: &'static str) -> View {
    let filled = fill(percent);
    view()
        .app_class(Some(SharedString::from(format!(
            "h-1.5 flex-row overflow-hidden rounded-full bg-muted {class}"
        ))))
        .child(
            view()
                .flex_grow(filled)
                .app_class(Some(SharedString::from(format!(
                    "rounded-full {fill_class}"
                )))),
        )
        .child(view().flex_grow(1.0 - filled))
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn fill_is_a_clamped_share_of_100() {
        assert_eq!(fill(32.5), 0.325);
        assert_eq!(fill(-4.0), 0.0);
        assert_eq!(fill(130.0), 1.0);
        assert_eq!(fill(f64::NAN), 0.0);
        assert_eq!(fill(f64::INFINITY), 0.0);
    }
}
