//! Command, CommandDialog: agentui's `src/components/ui/command.tsx`,
//! written by hand. agentui composes cmdk's
//! parts (CommandInput, CommandList, CommandGroup, CommandItem,
//! CommandShortcut, CommandSeparator, CommandEmpty) as children, which
//! cmdk filters in the DOM; here they are nsh-base's `Command`, which takes
//! its rows as data (`items`: an id, a label, keywords, a group, a
//! shortcut, disabled, checked) and filters them natively in a
//! virtualized list. A CommandItem is an item, its CommandGroup's
//! `heading` its `group`, its CommandShortcut its `shortcut`, its
//! children the row's `render_item`; CommandInput's look is the search
//! bar's, CommandEmpty the `empty_label`, a CommandSeparator the
//! separator nsh-base puts between two groups shown. agentui's mended
//! `value` (the highlighted item, kept while the app's items change and
//! across a remount) is the highlight nsh-base reports, set back through
//! its ref. CommandDialog is agentui's Dialog around it: a third of the
//! way down and as tall as its results ("auto"), or 32rem tall and centred
//! ("fixed"), 42rem wide too ("wide"), its list filling it; Escape closes
//! it at once (base-ui's), whatever the query.
// tsx2rs-override: src/components/ui/command.tsx#Command
// source-sha256: 7c17f10026a327fbbd88e75d386a4af30554d8aaa75f710b774b598b5444aa56
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/command.tsx#CommandDialog
// source-sha256: b33ebfa5f1a56979735ee223a00820425d72c8f298377751e09afb02f5e8950a
// source-rev: 00d0a93

use nsh_base::{CommandApi, CommandEntry, CommandGroup, CommandItem};
use nsh_core::{LineHeight, element::Idiom, keymap::When, prelude::*};

use super::{
    button::{ButtonSize, ButtonVariant, button},
    icon::{IconName, IconTone, glyph_stroked},
    spinner::spinner,
};
use crate::{
    platform::idiom,
    popup::{KeyboardInset, ModalLook, ModalPlace, Naming, Popup, PopupParts},
    style::PartTestId,
    theme::{color, number},
};

/// The search bar (agentui's CommandInput: its wrapper's `p-1 pb-0` as a
/// margin, then its InputGroup: 32 points, an 8-point radius, the page's
/// colour inside a hairline).
const SEARCH_BAR: &str = "m-1 mb-0 h-8 min-w-0 flex-row items-center rounded-(--radius-lg) border border-border bg-background focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50";

/// The search field (agentui's `w-full text-sm`): its text starts where the
/// rows' text does, the addon's gap before it.
const SEARCH: &str = "flex-1 min-w-0 h-full text-(length:--text-sm) leading-(--leading-sm) text-popover-foreground placeholder:text-muted-foreground disabled:opacity-50";

/// The list at rest (agentui's CommandList, `max-h-72`); its `py-1` is the
/// first group's top and the last group's bottom padding.
const LIST: &str = "max-h-72 py-1";

/// The list filling a fixed palette (`max-h-none min-h-0 flex-1`).
const LIST_FILL: &str = "flex-1 min-h-0 py-1";

/// Each row (agentui's CommandItem: 32 points, an 8-point radius, muted
/// while highlighted), inset by its group's `p-1`. A column, so the row's
/// drawing (one view) spans it.
const ITEM: &str = "relative mx-1 min-h-8 flex-col justify-center rounded-(--radius-md) px-2 py-1 text-(length:--text-sm) leading-(--leading-sm) disabled:opacity-50 focus:bg-muted focus:text-foreground group";

/// Each group's heading (agentui's `[cmdk-group-heading]` text), inset by
/// its group's `p-1`; its `px-2 py-1` are the default drawing's, so an
/// app's `render_group` lays its heading out itself.
const GROUP: &str =
    "mx-1 text-(length:--text-xs) leading-(--leading-xs) font-medium text-muted-foreground";

/// Between two groups (agentui's CommandSeparator, `h-px bg-border`, with
/// the groups' `p-1` round it).
const SEPARATOR: &str = "my-1 h-px bg-border";

/// Between two groups while there is a query: agentui's separator hides
/// (as cmdk's), the groups' paddings stay.
const SEPARATOR_SEARCHING: &str = "h-2";

/// The shortcut (agentui's CommandShortcut), the text's colour while its
/// row is highlighted.
const SHORTCUT: &str = "ml-auto text-(length:--text-xs) leading-(--leading-xs) tracking-widest text-muted-foreground group-focus:text-foreground";

/// The props of [`Command`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandProps {
    /// The rows, in order (agentui's CommandItems: an id, the label, more
    /// words the query matches, the group whose heading they show under, a
    /// shortcut, disabled, checked).
    #[prop(default)]
    pub items: Prop<Vec<CommandItem>>,
    /// The query (controlled; CommandInput's `value`): set the one
    /// `QueryChange` reports.
    pub query: Prop<Option<SharedString>>,
    /// The query at first, uncontrolled.
    pub default_query: Prop<Option<SharedString>>,
    /// The highlighted item's id (controlled; cmdk's `value`): set the one
    /// `ValueChange` reports. Kept while the items change and across a
    /// remount, while it is in the list.
    pub value: Prop<Option<SharedString>>,
    /// The highlighted item at first, uncontrolled (cmdk's `defaultValue`).
    pub default_value: Prop<Option<SharedString>>,
    /// The query filters the items (cmdk's `shouldFilter`, default true);
    /// off, the app answers it (`items`, `loading`).
    #[prop(default = true)]
    pub filterable: Prop<bool>,
    /// Up from the first row goes to the last, Down from the last to the
    /// first (cmdk's `loop`, default false: they stop there).
    #[prop(default, rename = "loop")]
    pub looping: Prop<bool>,
    /// A search bar above the rows (agentui's CommandInput, default true).
    #[prop(default = true)]
    pub searchable: Prop<bool>,
    /// A search is under way: no empty state, the list busy, a spinner at
    /// the bar's end (port-only; agentui's app shows its own).
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The search field takes the focus once shown.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// What screen readers call the list (cmdk's `label`, default
    /// "Commands").
    #[prop(default = "Commands".into())]
    pub label: Prop<SharedString>,
    /// What screen readers call the search field (default `label`).
    pub search_accessibility_label: Prop<Option<SharedString>>,
    /// The search field's placeholder (CommandInput's, default "Search
    /// commands…").
    #[prop(default = "Search commands…".into())]
    pub placeholder: Prop<SharedString>,
    /// What shows while no row does (agentui's CommandEmpty, default "No
    /// results found.").
    #[prop(default = "No results found.".into())]
    pub empty_label: Prop<SharedString>,
    /// A row's content drawn by the app (a CommandItem's children: an icon,
    /// the label); the shortcut and the tick follow it. Without it, the
    /// label.
    pub render_item: Prop<Option<Renderer<CommandEntry>>>,
    /// A group's heading drawn by the app (in place of its padded text).
    pub render_group: Prop<Option<Renderer<CommandGroup>>>,
    /// Its test id; the search icon's is `<testID>:search-icon`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`Command`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandEvent {
    /// A row was chosen (Return, a press; a CommandItem's `onSelect`): its id.
    #[args(id)]
    Select(SharedString),
    /// Escape outside a CommandDialog: close what
    /// holds it.
    Cancel,
    /// The highlight moved: the highlighted id, `null` while none is.
    #[args(highlighted)]
    HighlightChange(Option<SharedString>),
    /// The highlighted item changed (cmdk's `onValueChange`): its id.
    #[args(value)]
    ValueChange(SharedString),
    /// The user typed in the search field, or cleared it: the query.
    #[args(query)]
    QueryChange(SharedString),
}

/// The methods of a [`Command`]'s ref.
pub struct CommandMethods {
    api: nsh_core::element::ComponentRef<nsh_base::Command>,
}

#[methods]
impl CommandMethods {
    /// Takes the keyboard focus: the search field, else the list.
    pub fn focus(&self) {
        if let Some(api) = self.api.api::<CommandApi>() {
            api.focus();
        }
    }

    /// Highlights the item of `id`, if it is shown and enabled, and brings
    /// it into view.
    pub fn highlight(&self, id: String) {
        if let Some(api) = self.api.api::<CommandApi>() {
            api.highlight(id);
        }
    }

    /// How many items the query shows.
    pub fn matched_count(&self) -> u32 {
        self.api
            .api::<CommandApi>()
            .map_or(0, |api| api.matched_count())
    }
}

/// What a [`CommandDialog`] tells the Command in it.
#[derive(Clone, Copy)]
struct Palette {
    /// Its size is fixed: the list fills it.
    fills: Memo<bool>,
}

/// agentui's `Command`: a search bar over rows filtered as the user types,
/// grouped under headings, Up and Down moving the highlight, Return or a
/// press choosing.
#[component(methods = CommandMethods)]
pub fn Command(props: CommandProps, cx: Scope<CommandEvent>) -> impl IntoElement {
    let palette = use_context::<Palette>();
    let api = component_ref::<nsh_base::Command>();
    cx.methods(CommandMethods { api });

    // The query, for the separators (cmdk hides them while there is one).
    let own_query = signal(props.default_query.get_untracked().unwrap_or_default());
    let searching = computed(move || {
        props.searchable.get()
            && !props
                .query
                .get()
                .unwrap_or_else(|| own_query.get())
                .is_empty()
    });

    // agentui's value: the app's, else its own from `default_value`. The
    // highlight nsh-base starts with (its first item) is not reported
    // while the value names another item in the list: that one is set
    // back once nsh-base is mounted, as the items change and as the app
    // sets another value. A value the app sets because it was reported
    // (its echo, which comes back from JS a commit or more later) moves
    // nothing: the reader may have moved on since.
    let own_value = signal(props.default_value.get_untracked());
    let value = move || props.value.get().or_else(|| own_value.get());
    let settled = stored(false);
    let echoes = stored(Vec::<SharedString>::new());
    let restore = move || {
        if props.value.get_untracked().is_none() && props.default_value.get_untracked().is_none() {
            settled.replace(true);
            return;
        }
        let id = echoes
            .with(|e| e.last().cloned())
            .or_else(|| untracked(value));
        let listed = id.as_ref().is_some_and(|id| {
            props
                .items
                .with_untracked(|items| items.iter().any(|i| &i.id == id && !i.disabled))
        });
        if let (Some(id), Some(api), true) = (id, api.api::<CommandApi>(), listed) {
            api.highlight(id.to_string());
        }
        // Set back (or not in the list): what moves the highlight now is
        // the reader's.
        settled.replace(true);
    };
    effect(move || {
        props.items.with(|_| ());
        after_answer(restore);
    });
    effect(move || {
        let given = props.value.get();
        untracked(|| {
            let echo = given
                .as_ref()
                .and_then(|v| echoes.with(|e| e.iter().position(|x| x == v)));
            match echo {
                Some(at) => echoes.with(|e| {
                    e.drain(..=at);
                }),
                None => {
                    echoes.with(Vec::clear);
                    after_answer(restore);
                }
            }
        });
    });
    let current = stored(None::<SharedString>);
    let highlighted = move |next: &Option<SharedString>| {
        current.replace(next.clone());
        let now = untracked(value);
        if !settled.get() && now.is_some() && *next != now {
            return;
        }
        settled.replace(true);
        match (props.value.get_untracked(), next) {
            (None, _) => own_value.set(next.clone()),
            (Some(given), Some(id)) if given != *id => echoes.with(|e| {
                // An app that never follows does not grow it for ever.
                if e.len() == 32 {
                    e.remove(0);
                }
                e.push(id.clone());
            }),
            _ => {}
        }
        if let Some(id) = next {
            cx.emit(CommandEvent::ValueChange(id.clone()));
        }
        cx.emit(CommandEvent::HighlightChange(next.clone()));
    };

    // A row: the app's content (or the label), then the shortcut, else the
    // tick (agentui's `ml-auto`, shown while checked).
    // cmdk's keys in the search field: Home and End go to the first and
    // last row (the field's caret does not move), and without `loop` Up
    // and Down stop at the ends (nsh-base's go round). Bound over the
    // field while the command has the focus.
    let focused = signal(false);
    let go = move |to: Go| {
        let query = untracked(|| {
            if props.searchable.get() && props.filterable.get() {
                props
                    .query
                    .get()
                    .unwrap_or_else(|| own_query.get())
                    .trim()
                    .to_lowercase()
            } else {
                String::new()
            }
        });
        let next = props.items.with_untracked(|items| {
            let shown = items.iter().filter(|i| !i.disabled && matches(i, &query));
            let at = current.with(|c| c.clone());
            match to {
                Go::First => shown.map(|i| i.id.clone()).next(),
                Go::Last => shown.map(|i| i.id.clone()).next_back(),
                Go::Next | Go::Previous => {
                    let ids = shown.map(|i| i.id.clone()).collect::<Vec<_>>();
                    let here = at.and_then(|at| ids.iter().position(|id| *id == at));
                    let n = ids.len();
                    let to = match (to, here) {
                        (_, None) if n > 0 => Some(0),
                        (Go::Next, Some(h)) if h + 1 < n => Some(h + 1),
                        (Go::Previous, Some(h)) if h > 0 => Some(h - 1),
                        _ => None,
                    };
                    to.map(|t| ids[t].clone())
                }
            }
        });
        if let (Some(id), Some(api)) = (next, api.api::<CommandApi>()) {
            api.highlight(id.to_string());
        }
    };
    effect(move || {
        if !focused.get() {
            return;
        }
        let bind = move |keys: &str, repeat: bool, to: Go| {
            on_key_with(
                keys,
                KeyOptions {
                    when: When::Always,
                    repeat,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| go(to),
            );
        };
        bind("home", false, Go::First);
        bind("end", false, Go::Last);
        if palette.is_none() {
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| cx.emit(CommandEvent::Cancel),
            );
        }
        if !props.looping.get() {
            bind("up", true, Go::Previous);
            bind("down", true, Go::Next);
        }
    });

    let row = move |entry: &CommandEntry| {
        let content = match props.render_item.get() {
            Some(r) => r
                .render(format!("item:{}", entry.id), entry.clone())
                .flex_shrink(1.0)
                .min_w_0()
                .into_element(),
            None => text(entry.label.clone())
                .flex_shrink(1.0)
                .min_w_0()
                .into_element(),
        };
        let end = match entry.shortcut_label.clone() {
            Some(keys) => text(keys)
                .app_class(Some(SharedString::from(SHORTCUT)))
                .into_element(),
            None => glyph_stroked(|| IconName::Tick02, None, "2")
                .size_4()
                .ml(Length::Auto)
                .opacity(if entry.checked { 1.0 } else { 0.0 })
                .into_element(),
        };
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .child(content)
            .child(end)
    };
    // A heading: the app's drawing, else its text in agentui's padding.
    let heading = move |group: &CommandGroup| match props.render_group.get() {
        Some(r) => r
            .render(format!("group:{}", group.heading), group.clone())
            .into_element(),
        None => view()
            .px_2()
            .py_1()
            .child(text(group.heading.clone()))
            .into_element(),
    };

    let search_icon = glyph_stroked(|| IconName::Search01, Some(IconTone::Muted), "2")
        .size_4()
        .opacity(0.5);
    let search_icon = match untracked(|| props.test_id.get()) {
        Some(id) => search_icon.test_id(&format!("{id}:search-icon")),
        None => search_icon,
    };
    let fills = move || palette.is_some_and(|p| p.fills.get());

    let command = nsh_base::command()
        .component_ref(&api)
        .flex_1()
        .min_h_0()
        .items(props.items)
        .query(props.query)
        .default_query(props.default_query)
        .filterable(props.filterable)
        .searchable(props.searchable)
        .loading(props.loading)
        .auto_focus(props.auto_focus)
        .placeholder(move || Some(props.placeholder.get()))
        .accessibility_label(move || Some(props.label.get()))
        .search_accessibility_label(move || {
            props
                .search_accessibility_label
                .get()
                .or_else(|| Some(props.label.get()))
        })
        .search_bar_class(Some(SharedString::from(SEARCH_BAR)))
        .search_class(Some(SharedString::from(SEARCH)))
        .list_class(move || Some(SharedString::from(if fills() { LIST_FILL } else { LIST })))
        .item_class(Some(SharedString::from(ITEM)))
        .group_class(Some(SharedString::from(GROUP)))
        .separator_class(move || {
            Some(SharedString::from(if searching.get() {
                SEPARATOR_SEARCHING
            } else {
                SEPARATOR
            }))
        })
        .render_item(row)
        .render_group(heading)
        .search_prefix(
            // agentui's InputGroupAddon: its icon on the rows' icons, the
            // addon's padding less the field's hairline; its gap before the
            // text.
            view()
                .flex_row()
                .items_center()
                .pl(px(7.0))
                .pr_2()
                .py_1()
                .child(search_icon),
        )
        .search_suffix(
            view()
                .flex_row()
                .items_center()
                .pr_2()
                .child(when(move || props.loading.get(), spinner)),
        )
        .empty(
            text(move || props.empty_label.get())
                .py_6()
                .text_center()
                .style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                }),
        )
        .on_select(move |id: &SharedString| cx.emit(CommandEvent::Select(id.clone())))
        .on_highlight_change(move |next: &Option<SharedString>| highlighted(next))
        .on_query_change(move |query: &SharedString| {
            if props.query.get_untracked().is_none() {
                own_query.set(query.clone());
            }
            cx.emit(CommandEvent::QueryChange(query.clone()));
        })
        .on_cancel(move || cx.emit(CommandEvent::Cancel));
    view()
        .part_test_id(props.test_id)
        .flex_col()
        .w_full()
        .h_full()
        .overflow_hidden()
        .p_1()
        .style_with(|s| {
            s.rounded(px(number::radius_xl()))
                .bg(color::popover())
                .text_color(color::popover_foreground())
        })
        .on(EventKind::FocusIn, move |_: &EventPayload| {
            focused.set(true)
        })
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            focused.set(false)
        })
        .child(command)
}

/// A CommandDialog's `size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CommandDialogSize {
    /// As tall as its results, a third of the way down.
    #[default]
    Auto,
    /// 32rem tall and centred whatever its results, its list filling it.
    Fixed,
    /// As `Fixed`, 42rem wide.
    Wide,
}

/// The props of [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandDialogProps {
    /// Open (controlled; `default_open` without it).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its size (default `"auto"`).
    #[prop(default)]
    pub size: Prop<CommandDialogSize>,
    /// What screen readers call it (default "Command Palette").
    #[prop(default = "Command Palette".into())]
    pub title: Prop<SharedString>,
    /// What screen readers read after its name (default "Search for a
    /// command to run...").
    #[prop(default = "Search for a command to run...".into())]
    pub description: Prop<SharedString>,
    /// A close button at its top end (default false).
    #[prop(default)]
    pub show_close_button: Prop<bool>,
    /// The close button's name (default "Close").
    #[prop(default = "Close".into())]
    pub close_label: Prop<SharedString>,
    /// How tall the on-screen keyboard is, in points, where the app knows
    /// it better than nsh (port-only: a test's stand-in reaches JS alone).
    #[prop(default)]
    pub keyboard: Prop<f64>,
    /// Its test id, on its popup; the backdrop's is `<testID>:backdrop`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Its content (a Command), made each time it opens.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandDialogEvent {
    /// It opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `CommandDialog`: a Command in a dialog, where it is on a phone
/// too (no sheet).
#[component]
pub fn CommandDialog(props: CommandDialogProps, cx: Scope<CommandDialogEvent>) -> impl IntoElement {
    let popup = Popup::held(
        move || props.open.get(),
        untracked(|| props.default_open.get()),
        move |open| cx.emit(CommandDialogEvent::OpenChange(open)),
        false,
    );
    KeyboardInset::provide(move || (props.keyboard.get() as f32).max(keyboard_height().0));
    provide_context(Palette {
        fills: computed(move || props.size.get() != CommandDialogSize::Auto),
    });
    crate::popup::modal(
        Some(popup),
        ModalLook {
            alert: false,
            backdrop: "bg-overlay",
            backdrop_id: props.test_id,
        },
        || ModalPlace::CENTER,
        || {},
        move |place| {
            crate::popup::naming(Naming::Title, move || Some(props.title.get()));
            crate::popup::naming(Naming::Description, move || Some(props.description.get()));
            let popup = Popup::current();
            let close = move || {
                if let Some(p) = popup {
                    p.set_open(false);
                }
            };
            // base-ui's Escape closes it whatever the query (the search
            // field would keep it, nsh-base's Command would clear it first).
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| close(),
            );
            view()
                .popup_modal()
                .part_test_id(props.test_id)
                .relative()
                .flex_col()
                .overflow_hidden()
                .ring(px(1.0))
                .style_with(move |s| {
                    let s = s
                        .shadow(crate::theme::shadow::DIALOG.layers())
                        .rounded(px(number::radius_xl()))
                        .bg(color::popover())
                        .text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                        .text_color(color::popover_foreground())
                        .ring_color(color::foreground().opacity(0.1));
                    let s = crate::popup::place_popup(s, place.get());
                    // sm:max-w-sm, sm:max-w-2xl when wide.
                    let s = match (matches!(idiom(), Idiom::Phone), props.size.get()) {
                        (true, _) => s,
                        (false, CommandDialogSize::Wide) => s.max_w(px(672.0)),
                        (false, _) => s.max_w(px(384.0)),
                    };
                    match props.size.get() {
                        // top-1/3: the layer's top padding taken off.
                        CommandDialogSize::Auto => s
                            .mt(px((window().height.0 / 3.0 - 16.0).max(0.0)))
                            .mb(Length::Auto),
                        _ => s.h(px(512.0)),
                    }
                })
                .child(props.children)
                .child(when(
                    move || props.show_close_button.get(),
                    move || {
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .accessibility_label(move || Some(props.close_label.get()))
                            .absolute()
                            .top_2()
                            .right_2()
                            .z_index(1)
                            .child(glyph_stroked(|| IconName::Cancel01, None, "2").size_4())
                            .on_press(close)
                    },
                ))
                .into_element()
        },
    )
}

/// Where cmdk's keys move the highlight.
#[derive(Clone, Copy)]
enum Go {
    First,
    Last,
    Next,
    Previous,
}

/// Whether `item` shows for `query` (folded): nsh-base's match, its label
/// or a keyword holding the query, ignoring case.
fn matches(item: &CommandItem, query: &str) -> bool {
    query.is_empty()
        || item.label.to_lowercase().contains(query)
        || item
            .keywords
            .iter()
            .any(|k| k.to_lowercase().contains(query))
}
