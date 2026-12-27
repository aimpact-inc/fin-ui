//! `<EventTimelineCard>`: the first corporate events; "+N more" asks the app to show the rest (its Data tab).

use nsh_core::prelude::*;

use super::common::cls;
use super::labels::labels;
use super::spec::EventTimelineSnapshot;
use crate::base::{Locale, Tone, badge};
use crate::core::format::format_number;

/// The events the card shows; the rest are behind "+N more".
pub const PREVIEW_EVENTS: usize = 3;

/// The props of [`EventTimelineCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EventTimelineCardProps {
    /// The events, as the data tool returned them.
    pub snapshot: Prop<EventTimelineSnapshot>,
    /// The language the dates and words are in (English by default).
    #[prop(default)]
    pub locale: Prop<Locale>,
    /// The `https` origins the app opens (`https://example.com`). A link to any other origin reads as plain text
    /// with its address under it; the app still checks every URL it is asked to open.
    #[prop(default)]
    pub allowed_origins: Prop<Vec<SharedString>>,
}

/// `url`'s origin (`https://host[:port]`, host lowercased, port 443 dropped) when it is an `https` URL.
pub(crate) fn https_origin(url: &str) -> Option<String> {
    let rest = url
        .get(..8)
        .filter(|s| s.eq_ignore_ascii_case("https://"))
        .map(|_| &url[8..])?;
    let authority = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    let host = authority.strip_suffix(":443").unwrap_or(&authority);
    (!host.is_empty() && !host.contains('@')).then(|| format!("https://{host}"))
}

/// What the reader asks of an event card.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventTimelineEvent {
    /// "+N more" was pressed: show every event.
    Expand,
    /// An event's link to an allowed origin was pressed. The app checks the URL again before it opens it.
    #[args(url)]
    OpenLink(SharedString),
}

/// The first events, newest as the tool ordered them.
#[component]
pub fn EventTimelineCard(
    props: EventTimelineCardProps,
    cx: Scope<EventTimelineEvent>,
) -> impl IntoElement {
    dynamic(move || {
        let locale = props.locale.get();
        let words = labels(locale);
        props.snapshot.with(|s| {
            let hidden = s.events.len().saturating_sub(PREVIEW_EVENTS);
            let more = (hidden > 0).then(|| {
                view().app_class(cls("items-end")).child(
                    view()
                        .role(AccessibilityRole::Button)
                        .accessible(true)
                        .test_id("finance-more")
                        .on_press(move |_: &PressEvent| cx.emit(EventTimelineEvent::Expand))
                        .app_class(cls("rounded-md px-2 py-1 hover:bg-accent"))
                        .child(
                            text((words.more)(&format_number(hidden as f64, locale.format())))
                                .app_class(cls("text-xs font-medium text-foreground")),
                        ),
                )
            });
            let events = s
                .events
                .iter()
                .take(PREVIEW_EVENTS)
                .enumerate()
                .map(|(i, event)| {
                    let link = event.link.clone().map(|link| {
                        let url = link.url.clone();
                        let allowed = https_origin(&url).is_some_and(|o| {
                            props
                                .allowed_origins
                                .with(|a| a.iter().any(|x| x.as_str() == o))
                        });
                        if !allowed {
                            return view()
                                .child(text(link.label).app_class(cls("text-xs text-foreground")))
                                .child(
                                    text(url)
                                        .number_of_lines(1)
                                        .app_class(cls("text-xs text-muted-foreground")),
                                );
                        }
                        view()
                            .role(AccessibilityRole::Link)
                            .accessible(true)
                            .label(link.label.clone())
                            .on_press(move |_: &PressEvent| {
                                cx.emit(EventTimelineEvent::OpenLink(url.clone()))
                            })
                            .child(
                                text(link.label).app_class(cls("text-xs text-primary underline")),
                            )
                    });
                    view()
                        .test_id(&format!("finance-event-{i}"))
                        .app_class(cls("items-start gap-1 border-b border-border pb-2"))
                        .child(
                            view()
                                .app_class(cls("flex-row items-center gap-2"))
                                .child(
                                    text(event.date.clone()).app_class(cls(
                                        "text-xs tabular-nums text-muted-foreground",
                                    )),
                                )
                                .child(badge(words.events.get(event.r#type), Tone::Neutral)),
                        )
                        .child(
                            text(event.title.clone())
                                .app_class(cls("text-sm font-medium text-foreground")),
                        )
                        .children(
                            event
                                .terms
                                .clone()
                                .map(|t| text(t).app_class(cls("text-xs text-muted-foreground"))),
                        )
                        .children(link)
                })
                .collect::<Vec<_>>();
            view()
                .app_class(cls("gap-2"))
                .children(more)
                .child(view().app_class(cls("gap-2")).children(events))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::https_origin;

    #[test]
    fn origins_follow_the_url_standard() {
        assert_eq!(
            https_origin("https://WWW.HKEX.com:443/a?b").as_deref(),
            Some("https://www.hkex.com")
        );
        assert_eq!(
            https_origin("https://example.com:8443").as_deref(),
            Some("https://example.com:8443")
        );
        assert_eq!(https_origin("http://example.com/"), None);
        assert_eq!(https_origin("https://user@example.com/"), None);
    }
}
