use crate::base::Locale;
use crate::cards::labels::{disclosures, labels};
use crate::cards::spec::{MissingReason, Sector, SectorMapSnapshot, Unit, missing_reason};
use crate::core::format::{Figure, Measure, format_signed_figure};

/// A sector's row label: its name, then its net inflow with its sign (`Banks · +12.3亿`), or the name alone when the
/// tool has no inflow.
#[must_use]
pub fn sector_label(sector: &Sector, unit: Unit, locale: Locale) -> String {
    match sector.net_inflow {
        Some(_) => {
            let inflow = Figure::new(Measure::Amount(unit.into()), sector.net_inflow);
            format!(
                "{} · {}",
                &*sector.name,
                format_signed_figure(inflow, locale.format())
            )
        }
        None => sector.name.to_string(),
    }
}

/// One line per distinct reason the tool gave for a blank figure (`No value: Pending`), in the order the blanks come:
/// a heatmap cell has no room for a cue, so the reasons follow the map on screen and on paper.
#[must_use]
pub fn sector_reasons(snapshot: &SectorMapSnapshot, locale: Locale) -> Vec<String> {
    let mut reasons: Vec<MissingReason> = Vec::new();
    for (index, sector) in snapshot.sectors.iter().enumerate() {
        let at = index.to_string();
        let blanks = [
            ("changePercent", sector.change_percent),
            ("netInflow", sector.net_inflow),
        ];
        for (member, value) in blanks {
            if value.is_some() {
                continue;
            }
            let path = ["sectors", at.as_str(), member];
            if let Some(reason) = missing_reason(snapshot.missing_reasons.as_ref(), &path)
                && !reasons.contains(&reason)
            {
                reasons.push(reason);
            }
        }
    }
    reasons
        .into_iter()
        .map(|reason| {
            (labels(locale).labelled)(locale.no_value(), disclosures(locale).missing(reason))
        })
        .collect()
}
