//! Chart palettes: the data colors fin-ui reads, `chart-1` to `chart-5` for series and `heat-low` / `heat-high` for
//! heatmap fills, in light and dark, for an app to lay over its own theme. Each is a token map in the shape of
//! `nsh.json`'s `cssVars`, so it passes to `setTheme` with the app's other tokens. The app keeps its `primary`,
//! surfaces and price colors.
//!
//! In every palette the five series colors are told apart from each other and reach 4.5:1 on the gallery's `card`
//! (`#ffffff` light, `#222221` dark), so a thin line reads. Heat colors carry no such floor: a cell is filled, and its
//! text picks black or white against the fill.

use nsh_core::prelude::PropEnum;

/// The tokens a palette sets, in order.
pub const CHART_TOKENS: [&str; 7] = [
    "chart-1",
    "chart-2",
    "chart-3",
    "chart-4",
    "chart-5",
    "heat-low",
    "heat-high",
];

/// A built-in chart palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChartPaletteName {
    /// Blue series; heatmaps from blue to starlight yellow.
    #[default]
    Starlight,
    /// Blue series; heatmaps from violet to teal.
    #[prop(rename = "violet_teal")]
    VioletTeal,
    /// Blue series; heatmaps from violet to blue.
    #[prop(rename = "violet_blue")]
    VioletBlue,
    /// Navy series; heatmaps from slate to deep blue.
    Slate,
}

/// One appearance's values of [`CHART_TOKENS`], in the same order.
pub type ChartColors = [&'static str; 7];

/// A palette's light and dark values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteColors {
    pub light: ChartColors,
    pub dark: ChartColors,
}

impl ChartPaletteName {
    /// Every built-in palette, the default first.
    pub const ALL: [Self; 4] = [
        Self::Starlight,
        Self::VioletTeal,
        Self::VioletBlue,
        Self::Slate,
    ];

    /// The palette's colors.
    #[must_use]
    pub const fn colors(self) -> PaletteColors {
        // chart-2 to chart-5 are shared: cyan, violet, amber and magenta, none of them a price color.
        const fn with(
            chart_1: (&'static str, &'static str),
            low: (&'static str, &'static str),
            high: (&'static str, &'static str),
        ) -> PaletteColors {
            PaletteColors {
                light: [
                    chart_1.0, "#0e7490", "#6d4fd1", "#a16207", "#b0417a", low.0, high.0,
                ],
                dark: [
                    chart_1.1, "#38bdd8", "#a48cff", "#f0b90b", "#e879b0", low.1, high.1,
                ],
            }
        }
        const BLUE: (&str, &str) = ("#2257d6", "#6d9eff");
        match self {
            Self::Starlight => with(BLUE, BLUE, ("#f2b705", "#f0b90b")),
            Self::VioletTeal => with(BLUE, ("#6d4fd1", "#a48cff"), ("#0e7490", "#38bdd8")),
            Self::VioletBlue => with(BLUE, ("#8e4ec6", "#b78cf0"), BLUE),
            Self::Slate => with(
                ("#1e3a8a", "#8fb0ff"),
                ("#7b8aa3", "#8b9bb4"),
                ("#1d4ed8", "#6d9eff"),
            ),
        }
    }
}
