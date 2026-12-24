//! What 1,000 rows of a component cost to mount and to update, headless:
//! Button, Badge, Item, Tooltip and the native shapes, each row reading one signal the
//! update flips. Run on demand: `cargo test --release --test rows --
//! --ignored --nocapture --test-threads 1`.

use std::time::{Duration, Instant};

use agentui::ui::{self, BadgeVariant, ButtonVariant, ItemVariant};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const N: usize = 1000;

/// The rows, under a button that flips the signal they read.
fn page(row: impl Fn(usize, Signal<bool>) -> AnyElement + 'static) -> impl IntoElement {
    let flip = signal(false);
    view()
        .child(
            nsh_base::button()
                .test_id("flip")
                .on_press(move || flip.update(|f| *f = !*f))
                .child(text(move || if flip.get() { "Flipped" } else { "Flip" })),
        )
        .child((0..N).map(|i| row(i, flip)).collect::<Vec<_>>())
}

/// The floor: nsh-base's button with a text, its fill read from the signal.
#[component]
fn Primitives() -> impl IntoElement {
    page(|i, flip| {
        nsh_base::button()
            .h_8()
            .px_3()
            .rounded(agentui::style::radius_lg())
            .style_with(move |s| {
                if flip.get() {
                    s.bg(agentui::theme::color::secondary())
                } else {
                    s.bg(agentui::theme::color::primary())
                }
            })
            .child(text(format!("Row {i}")))
            .into_element()
    })
}

#[component]
fn Buttons() -> impl IntoElement {
    page(|i, flip| {
        ui::button()
            .variant(move || {
                if flip.get() {
                    ButtonVariant::Outline
                } else {
                    ButtonVariant::Default
                }
            })
            .child(format!("Row {i}"))
            .into_element()
    })
}

#[component]
fn Badges() -> impl IntoElement {
    page(|i, flip| {
        ui::badge()
            .variant(move || {
                if flip.get() {
                    BadgeVariant::Secondary
                } else {
                    BadgeVariant::Default
                }
            })
            .child(format!("Row {i}"))
            .into_element()
    })
}

#[component]
fn Items() -> impl IntoElement {
    page(|i, flip| {
        ui::item()
            .variant(move || {
                if flip.get() {
                    ItemVariant::Outline
                } else {
                    ItemVariant::Default
                }
            })
            .child(ui::item_content().child(ui::item_title().child(format!("Row {i}"))))
            .into_element()
    })
}

/// A button holding its tooltip (the TSX library's shape, api.json).
#[component]
fn Tooltips() -> impl IntoElement {
    page(|i, flip| {
        ui::button()
            .disabled(move || flip.get())
            .tooltip(ui::tooltip().child(format!("Hint {i}")))
            .child(format!("Row {i}"))
            .into_element()
    })
}

/// A button opening a menu of two items (held by its trigger, api.json).
#[component]
fn Menus() -> impl IntoElement {
    page(|i, flip| {
        ui::dropdown_menu()
            .trigger(
                ui::button()
                    .disabled(move || flip.get())
                    .child(format!("Row {i}")),
            )
            .child(ui::dropdown_menu_item().child("Rename"))
            .child(ui::dropdown_menu_item().child("Delete"))
            .into_element()
    })
}

/// A button opening a popover (held by its trigger, api.json).
#[component]
fn Popovers() -> impl IntoElement {
    page(|i, flip| {
        ui::popover()
            .trigger(
                ui::button()
                    .disabled(move || flip.get())
                    .child(format!("Row {i}")),
            )
            .child(format!("Details {i}"))
            .into_element()
    })
}

/// A button opening a dialog (held by its trigger, api.json): closed, its
/// content is not made.
#[component]
fn Dialogs() -> impl IntoElement {
    page(|i, flip| {
        ui::dialog()
            .trigger(
                ui::button()
                    .disabled(move || flip.get())
                    .child(format!("Row {i}")),
            )
            .child(ui::dialog_header().child(ui::dialog_title().text(format!("Details {i}"))))
            .into_element()
    })
}

/// The content an opened dialog shows: a header, 50 lines and a footer.
fn dialog_content() -> Vec<AnyElement> {
    let mut lines: Vec<AnyElement> = (0..50)
        .map(|i| text(format!("Line {i}")).into_element())
        .collect();
    lines.insert(
        0,
        ui::dialog_header()
            .child(ui::dialog_title().text("Details"))
            .child(ui::dialog_description().text("What the run did."))
            .into_element(),
    );
    lines.push(
        ui::dialog_footer()
            .child(ui::button().child("Cancel"))
            .child(ui::button().child("Save"))
            .into_element(),
    );
    lines
}

/// One Dialog the update opens.
#[component]
fn DialogOpens() -> impl IntoElement {
    page(|i, flip| {
        if i > 0 {
            return text(format!("Row {i}")).into_element();
        }
        view()
            .child(text("Row 0"))
            .child(
                ui::dialog()
                    .open(move || Some(flip.get()))
                    .child(dialog_content()),
            )
            .into_element()
    })
}

/// The floor: nsh-base's dialog layer the update presents, the same content
/// in a view.
#[component]
fn BaseDialogOpens() -> impl IntoElement {
    page(|i, flip| {
        if i > 0 {
            return text(format!("Row {i}")).into_element();
        }
        view()
            .child(text("Row 0"))
            .child(when(
                move || flip.get(),
                move || nsh_base::dialog().child(view().p_4().gap_4().child(dialog_content())),
            ))
            .into_element()
    })
}

/// A Slider whose disabled state the update flips.
#[component]
fn Sliders() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                ui::slider()
                    .default_value(vec![40.0])
                    .disabled(move || flip.get()),
            )
            .into_element()
    })
}

/// The floor: nsh-base's slider with the same part classes.
#[component]
fn BaseSliders() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::slider()
                    .default_value(40.0)
                    .disabled(move || flip.get())
                    .track_class(Some(SharedString::from("w-full items-center")))
                    .indicator_class(Some(SharedString::from("rounded-full bg-muted h-1 w-full")))
                    .range_class(Some(SharedString::from("bg-primary h-full")))
                    .thumb_class(Some(SharedString::from(
                        "size-3 rounded-full border border-ring bg-white",
                    ))),
            )
            .into_element()
    })
}

/// 1,000 closed Sheets, each held by a Button whose `disabled` the update flips.
#[component]
fn Sheets() -> impl IntoElement {
    page(|i, flip| {
        ui::sheet()
            .trigger(
                ui::button()
                    .disabled(move || flip.get())
                    .child(format!("Row {i}")),
            )
            .child(ui::sheet_header().child(ui::sheet_title().text(format!("Details {i}"))))
            .into_element()
    })
}

/// 1,000 closed Drawers, as the Sheets.
#[component]
fn Drawers() -> impl IntoElement {
    page(|i, flip| {
        ui::drawer()
            .trigger(
                ui::button()
                    .disabled(move || flip.get())
                    .child(format!("Row {i}")),
            )
            .child(ui::drawer_header().child(ui::drawer_title().text(format!("Details {i}"))))
            .into_element()
    })
}

/// An InputOTP whose disabled state the update flips.
#[component]
fn Otps() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(ui::input_otp().groups(2).disabled(move || flip.get()))
            .into_element()
    })
}

/// The floor: nsh-base's OTP input with the same class strings.
#[component]
fn BaseOtps() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::otp_input()
                    .length(6)
                    .groups(2)
                    .disabled(move || flip.get())
                    .cell_class(Some(SharedString::from(
                        "size-8 items-center justify-center border-y border-r border-field first:border-l",
                    )))
                    .group_class(Some(SharedString::from("items-center rounded-lg")))
                    .caret_class(Some(SharedString::from("h-4 w-px bg-foreground"))),
            )
            .into_element()
    })
}

/// An icon and a text (the hand-written foundation).
#[component]
fn Labels() -> impl IntoElement {
    page(|i, flip| {
        view()
            .flex_row()
            .child(ui::icon().name(ui::IconName::Copy01).tone(move || {
                if flip.get() {
                    ui::IconTone::Muted
                } else {
                    ui::IconTone::Default
                }
            }))
            .child(ui::text().child(text(format!("Row {i}"))))
            .into_element()
    })
}

/// A pagination (nsh-base's, generated from agentui's parts), its page flipping.
#[component]
fn Paginations() -> impl IntoElement {
    page(|i, flip| {
        ui::pagination()
            .page(move || if flip.get() { 3_u32 } else { 2 })
            .total_pages(10_u32)
            .child(text(format!("Row {i}")))
            .into_element()
    })
}

/// nsh-base's pagination alone, its page flipping: the floor for the one above.
#[component]
fn BasePaginations() -> impl IntoElement {
    page(|i, flip| {
        nsh_base::pagination()
            .page(move || if flip.get() { 3_u32 } else { 2 })
            .total_pages(10_u32)
            .child(text(format!("Row {i}")))
            .into_element()
    })
}

/// nsh-base's pagination with an item class as long as agentui's: the floor with a look.
#[component]
fn ClassedBasePaginations() -> impl IntoElement {
    page(|i, flip| {
        nsh_base::pagination()
            .page(move || if flip.get() { 3_u32 } else { 2 })
            .total_pages(10_u32)
            .item_class(Some(SharedString::from(
                "shrink-0 items-center justify-center rounded-lg border border-transparent text-sm font-medium focus-visible:ring-3 disabled:opacity-50 hover:bg-muted selected:border-border selected:bg-background h-8 min-w-8",
            )))
            .child(text(format!("Row {i}")))
            .into_element()
    })
}

/// A select (nsh-base's, generated from agentui's parts), closed, its value flipping.
#[component]
fn Selects() -> impl IntoElement {
    page(|i, flip| {
        let items = vec![
            nsh_base::SelectItem::new("a", format!("Row {i}")),
            nsh_base::SelectItem::new("b", "Other"),
        ];
        ui::select()
            .items(items)
            .value(move || Some(SharedString::from(if flip.get() { "b" } else { "a" })))
            .into_element()
    })
}

/// A Combobox (nsh-base's, generated from agentui's parts), closed, its value flipping.
#[component]
fn Comboboxes() -> impl IntoElement {
    page(|i, flip| {
        let items = vec![
            nsh_base::SelectItem::new("a", format!("Row {i}")),
            nsh_base::SelectItem::new("b", "Other"),
        ];
        view()
            .child(text(format!("Row {i}")))
            .child(
                ui::combobox().items(items).value(move || {
                    Some(vec![SharedString::from(if flip.get() { "b" } else { "a" })])
                }),
            )
            .into_element()
    })
}

/// The floor: nsh-base's combobox with the same class strings and a chevron.
#[component]
fn BaseComboboxes() -> impl IntoElement {
    page(|i, flip| {
        let items = vec![
            nsh_base::SelectItem::new("a", format!("Row {i}")),
            nsh_base::SelectItem::new("b", "Other"),
        ];
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::combobox()
                    .items(items)
                    .value(move || Some(vec![SharedString::from(if flip.get() { "b" } else { "a" })]))
                    .app_class(Some(SharedString::from(
                        "h-8 flex-row items-center rounded-lg border border-field focus-within:border-ring",
                    )))
                    .input_class(Some(SharedString::from(
                        "h-8 flex-1 min-w-0 px-3 text-sm placeholder:text-muted-foreground",
                    )))
                    .popup_class(Some(SharedString::from("rounded-lg bg-popover")))
                    .item_class(Some(SharedString::from("min-h-8 rounded-md px-2 focus:bg-accent")))
                    .trigger_button(
                        view()
                            .app_class(Some(SharedString::from("size-6 items-center justify-center rounded-md hover:bg-muted")))
                            .child(ui::glyph(|| ui::IconName::ArrowDown01, None).size_4()),
                    ),
            )
            .into_element()
    })
}

/// A Calendar (nsh-base's, generated from agentui's day picker), its date flipping.
#[component]
fn Calendars() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(ui::calendar().value(move || {
                nsh_base::CalendarValue::Controlled(nsh_base::Date::Single(chrono_date(
                    if flip.get() { 13 } else { 12 },
                )))
            }))
            .into_element()
    })
}

/// The floor: nsh-base's calendar with class strings for its parts and its own items.
#[component]
fn BaseCalendars() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::calendar()
                    .value(move || {
                        nsh_base::CalendarValue::Controlled(nsh_base::Date::Single(chrono_date(
                            if flip.get() { 13 } else { 12 },
                        )))
                    })
                    .header_class(Some(SharedString::from("flex-row h-7 items-center")))
                    .row_class(Some(SharedString::from("flex-row mt-2")))
                    .item_class(Some(SharedString::from(
                        "group items-center justify-center rounded-md hover:bg-muted selected:bg-primary",
                    ))),
            )
            .into_element()
    })
}

/// nsh-base's calendar drawing its items as the generated one does: a view with a
/// class string around each item's number.
#[component]
fn DrawnBaseCalendars() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::calendar()
                    .value(move || {
                        nsh_base::CalendarValue::Controlled(nsh_base::Date::Single(chrono_date(
                            if flip.get() { 13 } else { 12 },
                        )))
                    })
                    .header_class(Some(SharedString::from("flex-row h-7 items-center")))
                    .row_class(Some(SharedString::from("flex-row mt-2")))
                    .item_class(Some(SharedString::from("group rounded-md")))
                    .render_item(|e: &nsh_base::CalendarEntry| {
                        view()
                            .app_class(Some(SharedString::from(
                                "items-center justify-center rounded-md aspect-square w-full group-hover:bg-muted group-selected:bg-primary group-selected:text-primary-foreground",
                            )))
                            .child(text(e.value.to_string()))
                            .into_element()
                    }),
            )
            .into_element()
    })
}

/// A Carousel of three slides with Previous and Next (nsh-base's parts, generated from
/// agentui's), its slide flipping.
#[component]
fn Carousels() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                ui::carousel()
                    .index(move || Some(u32::from(flip.get())))
                    .child(
                        ui::carousel_content().child(
                            (0..3)
                                .map(|n| ui::carousel_item().child(text(format!("Slide {n}"))))
                                .collect::<Vec<_>>(),
                        ),
                    )
                    .child(ui::carousel_previous())
                    .child(ui::carousel_next()),
            )
            .into_element()
    })
}

/// The floor: nsh-base's carousel parts with the same slides, controls and class strings.
#[component]
fn BaseCarousels() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::carousel()
                    .index(move || Some(u32::from(flip.get())))
                    .relative()
                    .child(
                        nsh_base::carousel_content()
                            .ml(px(-16.0))
                            .child(
                                (0..3)
                                    .map(|n| {
                                        nsh_base::carousel_item()
                                            .w_full()
                                            .pl_4()
                                            .child(text(format!("Slide {n}")))
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(
                        nsh_base::carousel_previous()
                            .app_class(Some(SharedString::from(
                                "size-7 absolute rounded-full border border-border -left-12 top-0 bottom-0 my-auto hover:bg-muted",
                            )))
                            .child(ui::glyph(|| ui::IconName::ArrowLeft01, None).size_4()),
                    )
                    .child(
                        nsh_base::carousel_next()
                            .app_class(Some(SharedString::from(
                                "size-7 absolute rounded-full border border-border -right-12 top-0 bottom-0 my-auto hover:bg-muted",
                            )))
                            .child(ui::glyph(|| ui::IconName::ArrowRight01, None).size_4()),
                    ),
            )
            .into_element()
    })
}

/// Three rows of two series for a chart.
fn chart_rows() -> nsh_core::element::Rows {
    nsh_core::element::Rows::from_columns(
        3,
        [
            (SharedString::from("desktop"), vec![186.0, 305.0, 237.0]),
            (SharedString::from("mobile"), vec![80.0, 200.0, 120.0]),
        ],
    )
}

/// The floor: nsh-base's plot with a grid and two lines, laid out as agentui's container lays
/// out its chart (a 16:9 row).
#[component]
fn BasePlots() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                view()
                    .flex_row()
                    .aspect_ratio(16.0 / 9.0)
                    .justify_center()
                    .child(
                        nsh_base::plot::plot()
                            .data(chart_rows())
                            .h_32()
                            .opacity(move || if flip.get() { 0.9_f32 } else { 1.0 })
                            .child(nsh_base::plot::grid())
                            .child(
                                nsh_base::plot::line()
                                    .y(Some(nsh_core::element::RowAccessor::from("desktop"))),
                            )
                            .child(
                                nsh_base::plot::line()
                                    .y(Some(nsh_core::element::RowAccessor::from("mobile"))),
                            ),
                    ),
            )
            .into_element()
    })
}

/// agentui's ChartContainer (its config for the series) around the same plot, and its legend.
#[component]
fn Charts() -> impl IntoElement {
    page(|i, flip| {
        let config = vec![
            agentui::chart::ChartSeries::new("desktop", "Desktop", "chart-1"),
            agentui::chart::ChartSeries::new("mobile", "Mobile", "chart-2"),
        ];
        view()
            .child(text(format!("Row {i}")))
            .child(
                ui::chart_container()
                    .config(config)
                    .child(
                        nsh_base::plot::plot()
                            .data(chart_rows())
                            .h_32()
                            .opacity(move || if flip.get() { 0.9_f32 } else { 1.0 })
                            .child(nsh_base::plot::grid())
                            .child(
                                nsh_base::plot::line()
                                    .y(Some(nsh_core::element::RowAccessor::from("desktop"))),
                            )
                            .child(
                                nsh_base::plot::line()
                                    .y(Some(nsh_core::element::RowAccessor::from("mobile"))),
                            ),
                    )
                    .child(ui::chart_legend_content()),
            )
            .into_element()
    })
}

/// A day of June 2026.
fn chrono_date(day: u32) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::from_ymd_opt(2026, 6, day)
}

/// A NativeSelect whose chosen item the update flips.
#[component]
fn NativeSelects() -> impl IntoElement {
    page(|i, flip| {
        let items = vec![
            nsh_base::SelectItem::new("a", format!("Row {i}")),
            nsh_base::SelectItem::new("b", "Other"),
        ];
        ui::native_select()
            .items(items)
            .value(move || Some(SharedString::from(if flip.get() { "b" } else { "a" })))
            .into_element()
    })
}

/// A progress bar with its label and value, the value flipping.
#[component]
fn Progresses() -> impl IntoElement {
    page(|i, flip| {
        ui::progress()
            .value(move || Some(if flip.get() { 75.0 } else { 25.0 }))
            .child(ui::progress_label().text(format!("Row {i}")))
            .child(ui::progress_value())
            .into_element()
    })
}

/// Tabs of two tabs and their panels, the value flipping.
#[component]
fn TabRows() -> impl IntoElement {
    page(|i, flip| {
        ui::tabs()
            .value(move || Some(SharedString::from(if flip.get() { "b" } else { "a" })))
            .child(
                ui::tabs_list()
                    .child(ui::tabs_trigger().value("a").child(format!("Row {i}")))
                    .child(ui::tabs_trigger().value("b").child("Other")),
            )
            .child(ui::tabs_content().value("a").child(text("First")))
            .child(ui::tabs_content().value("b").child(text("Second")))
            .into_element()
    })
}

/// nsh-base's tabs alone (two tabs, two panels hidden by the value): the floor for the one above.
#[component]
fn BaseTabRows() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(
                nsh_base::tabs()
                    .child(
                        nsh_base::tab()
                            .selected(move || !flip.get())
                            .child(text(format!("Row {i}"))),
                    )
                    .child(
                        nsh_base::tab()
                            .selected(move || flip.get())
                            .child(text("Other")),
                    ),
            )
            .child(
                view()
                    .style_when(move || flip.get(), |s| s.hidden())
                    .child(text("First")),
            )
            .child(
                view()
                    .style_when(move || !flip.get(), |s| s.hidden())
                    .child(text("Second")),
            )
            .into_element()
    })
}

/// An accordion of two items, the first opened by the flip.
#[component]
fn Accordions() -> impl IntoElement {
    page(|i, flip| {
        let item = |v: &'static str, title: String| {
            ui::accordion_item()
                .value(v)
                .child(ui::accordion_trigger().child(title))
                .child(ui::accordion_content().child(text("Details")))
        };
        ui::accordion()
            .value(move || {
                Some(if flip.get() {
                    vec![SharedString::from("a")]
                } else {
                    vec![]
                })
            })
            .child(item("a", format!("Row {i}")))
            .child(item("b", "Other".into()))
            .into_element()
    })
}

/// nsh-base's accordion alone, the same items: the floor for the one above.
#[component]
fn BaseAccordions() -> impl IntoElement {
    page(|i, flip| {
        let item = |v: &'static str, title: String| {
            nsh_base::accordion_item()
                .value(v)
                .child(
                    nsh_base::accordion_header()
                        .child(nsh_base::accordion_trigger().child(text(title))),
                )
                .child(
                    nsh_base::accordion_panel()
                        .reveal(true)
                        .child(text("Details")),
                )
        };
        nsh_base::accordion()
            .value(move || {
                if flip.get() {
                    vec![SharedString::from("a")]
                } else {
                    vec![]
                }
            })
            .child(item("a", format!("Row {i}")))
            .child(item("b", "Other".into()))
            .into_element()
    })
}

/// An avatar showing initials, its size flipping.
#[component]
fn Avatars() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(ui::avatar().name(format!("Sam {i}")).size(move || {
                if flip.get() {
                    ui::AvatarSize::Lg
                } else {
                    ui::AvatarSize::Default
                }
            }))
            .into_element()
    })
}

/// nsh-base's avatar alone, its size flipping: the floor for the one above.
#[component]
fn BaseAvatars() -> impl IntoElement {
    page(|i, flip| {
        view()
            .child(text(format!("Row {i}")))
            .child(
                nsh_base::avatar()
                    .name(format!("Sam {i}"))
                    .rounded_full()
                    .style_with(move |s| if flip.get() { s.size_10() } else { s.size_8() }),
            )
            .into_element()
    })
}

/// A toggle group of two items, its value flipping.
#[component]
fn ToggleGroups() -> impl IntoElement {
    page(|i, flip| {
        ui::toggle_group()
            .value(move || Some(vec![SharedString::from(if flip.get() { "b" } else { "a" })]))
            .child(ui::toggle_group_item().value("a").child(format!("Row {i}")))
            .child(ui::toggle_group_item().value("b").child("Other"))
            .into_element()
    })
}

/// agentui's Toggle twice in nsh-base's toggle group: the floor for the one above.
#[component]
fn ToggleRows() -> impl IntoElement {
    page(|i, flip| {
        nsh_base::toggle_group()
            .child(
                ui::toggle()
                    .pressed(move || Some(!flip.get()))
                    .child(format!("Row {i}")),
            )
            .child(
                ui::toggle()
                    .pressed(move || Some(flip.get()))
                    .child("Other"),
            )
            .into_element()
    })
}

/// Two Buttons joined in a ButtonGroup, the first's variant flipping.
#[component]
fn ButtonGroups() -> impl IntoElement {
    page(|i, flip| {
        ui::button_group()
            .child(
                ui::button()
                    .variant(move || {
                        if flip.get() {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Outline
                        }
                    })
                    .child(format!("Row {i}")),
            )
            .child(ui::button().variant(ButtonVariant::Outline).child("Other"))
            .into_element()
    })
}

/// The same two Buttons in a row: the floor for the one above.
#[component]
fn ButtonPairs() -> impl IntoElement {
    page(|i, flip| {
        view()
            .flex_row()
            .child(
                ui::button()
                    .variant(move || {
                        if flip.get() {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Outline
                        }
                    })
                    .child(format!("Row {i}")),
            )
            .child(ui::button().variant(ButtonVariant::Outline).child("Other"))
            .into_element()
    })
}

/// A Label naming an Input by `htmlFor` and `id` (crate::label's registry), the input disabled by the flip.
#[component]
fn LabelledById() -> impl IntoElement {
    page(|i, flip| {
        let id = format!("field-{i}");
        view()
            .child(ui::label().html_for(id.clone()).text(format!("Row {i}")))
            .child(ui::input().id(id).disabled(move || flip.get()))
            .into_element()
    })
}

/// The same in a field that names its control directly (no id, no registry).
#[component]
fn DirectField(props: DirectFieldProps) -> impl IntoElement {
    agentui::label::direct();
    view().child(props.children)
}

/// The props of [`DirectField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DirectFieldProps {
    /// Its label and control.
    pub children: Prop<Children>,
}

/// A Label and an Input in a field that names it directly, the input disabled by the flip.
#[component]
fn LabelledDirectly() -> impl IntoElement {
    page(|i, flip| {
        direct_field()
            .child(ui::label().text(format!("Row {i}")))
            .child(ui::input().disabled(move || flip.get()))
            .into_element()
    })
}

/// A collapsible with its trigger and panel, opened by the flip.
#[component]
fn Collapsibles() -> impl IntoElement {
    page(|i, flip| {
        ui::collapsible()
            .open(move || Some(flip.get()))
            .child(ui::collapsible_trigger().child(format!("Row {i}")))
            .child(ui::collapsible_content().child(text("Details")))
            .into_element()
    })
}

/// A scroll area holding a text, its ink flipping.
#[component]
fn ScrollAreas() -> impl IntoElement {
    page(|i, flip| {
        ui::scroll_area()
            .h_8()
            .child(text(format!("Row {i}")).style_with(move |s| {
                if flip.get() {
                    s.text_color(agentui::theme::color::muted_foreground())
                } else {
                    s
                }
            }))
            .into_element()
    })
}

/// Mount (to the first row on screen: one commit makes them all) and one
/// update (a press to its commit).
fn time<C: Component<Props = ()>>() -> (Duration, Duration) {
    let started = Instant::now();
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut app = Headless::start(EngineConfig::new(root)).expect("the engine starts");
    app.wait_for("Row 0").expect("mounted");
    let mount = started.elapsed();
    let started = Instant::now();
    app.press("id:flip").expect("pressed");
    app.wait_for("Flipped").expect("updated");
    (mount, started.elapsed())
}

fn report_of<C: Component<Props = ()>>(name: &str) {
    let _ = time::<C>();
    let runs: Vec<_> = (0..15).map(|_| time::<C>()).collect();
    let mount = runs.iter().map(|r| r.0).min().unwrap();
    let update = runs.iter().map(|r| r.1).min().unwrap();
    println!("{N} {name}: mount {mount:?}, update {update:?}");
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_components() {
    let only = std::env::var("ROWS").ok();
    let report = |name: &str, f: fn(&str)| {
        if only.as_deref().is_none_or(|o| name.contains(o)) {
            f(name)
        }
    };
    report("nsh-base button", report_of::<Primitives>);
    report("Icon and Text", report_of::<Labels>);
    report("Button", report_of::<Buttons>);
    report("Badge", report_of::<Badges>);
    report("Item", report_of::<Items>);
    report("Tooltip", report_of::<Tooltips>);
    report("DropdownMenu", report_of::<Menus>);
    report("Popover", report_of::<Popovers>);
    report("Dialog (closed)", report_of::<Dialogs>);
    report("nsh-base dialog (opened)", report_of::<BaseDialogOpens>);
    report("Dialog (opened)", report_of::<DialogOpens>);
    report("nsh-base pagination", report_of::<BasePaginations>);
    report(
        "nsh-base pagination, classed",
        report_of::<ClassedBasePaginations>,
    );
    report("Pagination", report_of::<Paginations>);
    report("Select", report_of::<Selects>);
    report("NativeSelect", report_of::<NativeSelects>);
    report("nsh-base combobox", report_of::<BaseComboboxes>);
    report("Combobox", report_of::<Comboboxes>);
    report("nsh-base calendar", report_of::<BaseCalendars>);
    report("nsh-base calendar, drawn", report_of::<DrawnBaseCalendars>);
    report("Calendar", report_of::<Calendars>);
    report("nsh-base carousel", report_of::<BaseCarousels>);
    report("Carousel", report_of::<Carousels>);
    report("nsh-base plot", report_of::<BasePlots>);
    report("ChartContainer and legend", report_of::<Charts>);
    report("Progress", report_of::<Progresses>);
    report("nsh-base tabs", report_of::<BaseTabRows>);
    report("Tabs", report_of::<TabRows>);
    report("Collapsible", report_of::<Collapsibles>);
    report("Label and Input by id", report_of::<LabelledById>);
    report(
        "Label and Input in a direct field",
        report_of::<LabelledDirectly>,
    );
    report("Button pair", report_of::<ButtonPairs>);
    report("ButtonGroup", report_of::<ButtonGroups>);
    report("Toggle pair", report_of::<ToggleRows>);
    report("ToggleGroup", report_of::<ToggleGroups>);
    report("nsh-base avatar", report_of::<BaseAvatars>);
    report("Avatar", report_of::<Avatars>);
    report("nsh-base accordion", report_of::<BaseAccordions>);
    report("Accordion", report_of::<Accordions>);
    report("ScrollArea", report_of::<ScrollAreas>);
    report("nsh-base slider", report_of::<BaseSliders>);
    report("Slider", report_of::<Sliders>);
    report("Sheet (closed)", report_of::<Sheets>);
    report("Drawer (closed)", report_of::<Drawers>);
    report("nsh-base OTP input", report_of::<BaseOtps>);
    report("InputOTP", report_of::<Otps>);
}
