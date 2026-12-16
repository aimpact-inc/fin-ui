use crate::base::Locale;
use crate::cards::labels::securities;
use crate::cards::spec::{SecurityNames, SecuritySummarySnapshot};

/// The security's name in `locale`: zh-HK reads the Traditional Chinese name.
#[must_use]
pub fn security_name(names: &SecurityNames, locale: Locale) -> &str {
    match locale {
        Locale::En => &names.en,
        Locale::ZhHans => &names.zh_hans,
        Locale::ZhHant | Locale::ZhHk => &names.zh_hant,
    }
}

/// A security profile's fields under the name, each with its localized label: its symbol, exchange, market and
/// currency, in that order, on screen, in print and in the Data table alike.
#[must_use]
pub fn security_fields(
    snapshot: &SecuritySummarySnapshot,
    locale: Locale,
) -> [(&'static str, &str); 4] {
    let words = securities(locale);
    [
        (words.symbol, &snapshot.symbol),
        (words.exchange, &snapshot.exchange),
        (words.market, &snapshot.market),
        (words.currency, &snapshot.currency),
    ]
}
