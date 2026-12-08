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
}

/// What the reader asks of an event card.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventTimelineEvent {
    /// "+N more" was pressed: show every event.
    Expand,
    /// An event's link was pressed. The app checks the URL against what it allows before it opens it.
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
            let events =
                s.events
                    .iter()
                    .take(PREVIEW_EVENTS)
                    .enumerate()
                    .map(|(i, event)| {
                        let link = event.link.clone().map(|link| {
                            let url = link.url.clone();
                            view()
                                .role(AccessibilityRole::Link)
                                .accessible(true)
                                .label(link.label.clone())
                                .on_press(move |_: &PressEvent| {
                                    cx.emit(EventTimelineEvent::OpenLink(url.clone()))
                                })
                                .child(
                                    text(link.label)
                                        .app_class(cls("text-xs text-primary underline")),
                                )
                        });
                        view()
                            .test_id(&format!("finance-event-{i}"))
                            .app_class(cls("items-start gap-1 border-b border-border pb-2"))
                            .child(
                                view()
                                    .app_class(cls("flex-row items-center gap-2"))
                                    .child(text(event.date.clone()).app_class(cls(
                                        "text-xs tabular-nums text-muted-foreground",
                                    )))
                                    .child(badge(words.events.get(event.r#type), Tone::Neutral)),
                            )
                            .child(
                                text(event.title.clone())
                                    .app_class(cls("text-sm font-medium text-foreground")),
                            )
                            .children(
                                event.terms.clone().map(|t| {
                                    text(t).app_class(cls("text-xs text-muted-foreground"))
                                }),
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
