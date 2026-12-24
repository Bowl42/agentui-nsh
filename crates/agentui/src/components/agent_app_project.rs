//! A project's page and its parts: agentui's `src/components/agent-app/agent-app-project.tsx`,
//! written by hand. The
//! conversations are crate::ui::item's rows in a keyed list (`each` by id):
//! a row reads its conversation's fields with `item.with(..)`, so a changed
//! conversation rebinds its row alone and an equal one is not rebound.
//! agentui's `React.Children` count (the app's sections under the list) is
//! whether the `children` slot holds any.
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#AgentAppProjectSection
// source-sha256: 44627a2b4c386b6ae3456caa83da6d4718ed91c845ac5ae038cadf0d170aef60
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#AgentAppPage
// source-sha256: 07d2c7e90d6f98ada8dbb3585f2776c68dd46f584935d013962837f7c04b34b8
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#AgentAppConversationList
// source-sha256: baa0ed8956dd15ab49c07a3f74c813a7975ddf2e4b4660446f1e88cf637ca745
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#AgentAppProject
// source-sha256: ce0d332e061ceb67115e337aa296b6b56c98e7bc5d7a936fac502cc4009388ec
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#AgentAppConversations
// source-sha256: 31a3e4f4cb5db3c2e7396d88cc1e63e26a485834f9bd1ad570ffe280f1d156f7
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#ConversationItem
// source-sha256: 62725bfc1a8a2b75dfcb8d5ba4fb72ca62426a3259c4f47856f153b640c5934c
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-project.tsx#defaultLabels
// source-sha256: 46d041df8c84854c89acb1af21fc06e9b2f4eb26f436d82e9aadef08cad2992c
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{element::Idiom, prelude::*};
// The idiom JS sees: over the prelude's.
use crate::platform::idiom;
use crate::scroll::scroll;

use super::agent_app_sidebar::{AppConversation, AppTarget, Href, StatusLabels};
use super::conversation_status::conversation_status_mark;
use super::project_picker::{AppProject, own_name};
use crate::func::Func;
use crate::ui::{
    alert::AlertVariant,
    button::{ButtonSize, ButtonVariant},
    icon::{IconName, IconTone, glyph_stroked},
    item::{ItemMetaAlign, ItemMetaHideBelow, ItemSize, ItemVariant},
};

type Says = Func<dyn Fn(SharedString) -> SharedString>;

/// agentui's `AgentAppProjectLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppProjectLabels {
    /// `"New conversation"`.
    #[prop(default = AgentAppProjectLabels::default().new_conversation)]
    pub new_conversation: SharedString,
    /// `"Conversations"`.
    #[prop(default = AgentAppProjectLabels::default().conversations)]
    pub conversations: SharedString,
    /// `"No conversations yet"`.
    #[prop(default = AgentAppProjectLabels::default().no_conversations)]
    pub no_conversations: SharedString,
    /// Under it.
    #[prop(default = AgentAppProjectLabels::default().no_conversations_hint)]
    pub no_conversations_hint: SharedString,
    /// `"Load more"`.
    #[prop(default = AgentAppProjectLabels::default().load_more)]
    pub load_more: SharedString,
    /// The title over why a project cannot be used.
    #[prop(default = AgentAppProjectLabels::default().unavailable)]
    pub unavailable: SharedString,
    /// The statuses' words.
    #[prop(default)]
    pub status: StatusLabels,
    /// A row's menu button.
    #[prop(default = AgentAppProjectLabels::default().conversation_menu)]
    pub conversation_menu: Says,
}

impl Default for AgentAppProjectLabels {
    fn default() -> Self {
        Self {
            new_conversation: "New conversation".into(),
            conversations: "Conversations".into(),
            no_conversations: "No conversations yet".into(),
            no_conversations_hint: "Conversations started in this project show here.".into(),
            load_more: "Load more".into(),
            unavailable: "This project cannot be used".into(),
            status: StatusLabels::default(),
            conversation_menu: Func(Rc::new(|c: SharedString| {
                SharedString::from(format!("More for {c}"))
            }) as Rc<dyn Fn(SharedString) -> SharedString>),
        }
    }
}

/// The props of [`AgentAppProjectSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppProjectSectionProps {
    /// Its heading.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Under the heading: what it is, or holds.
    pub description: Prop<Option<SharedString>>,
    /// Beside the heading: e.g. a link to see all.
    pub action: Prop<Option<Slot>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppProjectSection`: a part of a project's page under its
/// heading, the heading's action, a line saying what it is, its content.
#[component]
pub fn AgentAppProjectSection(props: AgentAppProjectSectionProps) -> impl IntoElement {
    view()
        .test_id("agent-app-project-section")
        .role(AccessibilityRole::Group)
        .label(move || props.title.get())
        .gap_3()
        .child(
            view()
                .gap(px(2.0))
                .child(
                    view()
                        .flex_row()
                        .min_h_8()
                        .items_center()
                        .gap_2()
                        .child(
                            text(move || props.title.get())
                                .role(AccessibilityRole::Header)
                                .app_class(Some(SharedString::from("text-sm font-medium"))),
                        )
                        .child(when(
                            move || props.action.with(Option::is_some),
                            move || {
                                view()
                                    .ms(Length::Auto)
                                    .flex_row()
                                    .items_center()
                                    .child(props.action.place(|a| a))
                            },
                        )),
                )
                .child(when(
                    move || props.description.with(Option::is_some),
                    move || {
                        text(move || props.description.get().unwrap_or_default())
                            .app_class(Some(SharedString::from("text-sm text-muted-foreground")))
                    },
                )),
        )
        .child(props.children)
}

/// agentui's `AgentAppPageBack`: the way back to the page it is under.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AgentAppPageBack {
    /// The parent page's name: e.g. "Settings".
    pub label: SharedString,
    /// Its address (absent for callback-only back buttons).
    #[prop(default)]
    pub href: Option<SharedString>,
}

/// Props of [`PageTabsSlot`]: wraps a page's `tabs` slot inside a component
/// host so `crate::slot::provide("agent-app-page-tabs")` is visible to both
/// Rust and JS children (`owner_above` walks to the nearest component host).
#[derive(Debug, Clone, PartialEq, Props)]
struct PageTabsSlotProps {
    head: Prop<bool>,
    tabs: Prop<Option<Slot>>,
}

#[component]
fn PageTabsSlot(props: PageTabsSlotProps) -> impl IntoElement {
    crate::slot::provide("agent-app-page-tabs");
    view()
        .test_id("agent-app-page-tabs")
        .min_w_0()
        .app_class(move || {
            Some(SharedString::from(if props.head.get() {
                "mb-3"
            } else {
                ""
            }))
        })
        .child(props.tabs.place(|t| t))
}

/// The props of [`AgentAppPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppPageProps {
    /// Above the title: a link to the parent page.
    pub back: Prop<Option<AgentAppPageBack>>,
    /// Above the title, under the way back: e.g. line tabs, drawn inside
    /// `agent-app-page-tabs` so `TabsList` and its first `TabsTrigger` align
    /// with the page's start edge.
    pub tabs: Prop<Option<Slot>>,
    /// The page's heading; none where its content has its own.
    pub title: Prop<Option<SharedString>>,
    /// Under the title, wrapping.
    pub description: Prop<Option<SharedString>>,
    /// Beside the title.
    pub actions: Prop<Option<Slot>>,
    /// Kept at the page's foot as it scrolls.
    pub footer: Prop<Option<Slot>>,
    /// As tall as the main area, not scrolling: its content scrolls itself.
    #[prop(default)]
    pub fill: Prop<bool>,
    /// Its sections.
    pub children: Prop<Children>,
}

/// The events of an [`AgentAppPage`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppPageEvent {
    /// The way back was taken (`back.onClick`).
    Back,
}

/// agentui's `AgentAppPage`: a page in the main area, in a conversation's
/// column (`max-w-column`, 16pt in): the way back, its tabs, its title and
/// what it is, its buttons; then its sections, and a footer kept at its foot.
#[component]
pub fn AgentAppPage(props: AgentAppPageProps, cx: Scope<AgentAppPageEvent>) -> impl IntoElement {
    let head = move || {
        props.title.with(Option::is_some)
            || props.description.with(Option::is_some)
            || props.actions.with(Option::is_some)
    };
    let column = move || {
        view()
            .w_full()
            // agentui's `max-w-column` (`--container-column`, 49rem), which
            // nsh's classes do not know, as AgentApp's column.
            .max_w(px(784.0))
            .mx(Length::Auto)
            .gap_8()
            .p_4()
            .app_class(move || {
                Some(SharedString::from(if props.fill.get() {
                    "h-full"
                } else {
                    "min-h-full"
                }))
            })
            .child(when(
                move || props.back.with(Option::is_some) || props.tabs.with(Option::is_some) || head(),
                move || {
                    view()
                        .gap_1()
                        .app_class(move || {
                            Some(SharedString::from(
                                if !head() && props.tabs.with(Option::is_none) { "-mb-7" } else { "" },
                            ))
                        })
                        .child(when(
                            move || props.back.with(Option::is_some),
                            move || {
                                let has_href = move || {
                                    props
                                        .back
                                        .with(|b| b.as_ref().and_then(|b| b.href.as_ref()).is_some_and(|h| !h.is_empty()))
                                };
                                const BACK_CLS: &str = "relative -ms-1 flex-row self-start max-w-full items-center gap-1 rounded-sm px-1 text-xs text-muted-foreground outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50";
                                when(has_href, move || {
                                    nsh_base::link()
                                        .test_id("agent-app-page-back")
                                        .href(move || props.back.get().and_then(|b| b.href))
                                        .open_with(nsh_base::LinkOpenWith::App)
                                        .on_open(move |_: &SharedString| cx.emit(AgentAppPageEvent::Back))
                                        .app_class(Some(SharedString::from(BACK_CLS)))
                                        .child(glyph_stroked(|| IconName::ArrowLeft01, None, "2").size_4())
                                        .child(
                                            text(move || props.back.get().map(|b| b.label).unwrap_or_default())
                                                .app_class(Some(SharedString::from("truncate"))),
                                        )
                                })
                                .otherwise(move || {
                                    nsh_base::button()
                                        .test_id("agent-app-page-back")
                                        .accessibility_label(move || props.back.get().map(|b| b.label).unwrap_or_default())
                                        .on_press(move || cx.emit(AgentAppPageEvent::Back))
                                        .app_class(Some(SharedString::from(BACK_CLS)))
                                        .child(glyph_stroked(|| IconName::ArrowLeft01, None, "2").size_4())
                                        .child(
                                            text(move || props.back.get().map(|b| b.label).unwrap_or_default())
                                                .app_class(Some(SharedString::from("truncate"))),
                                        )
                                })
                            },
                        ))
                        .child(when(
                            move || props.tabs.with(Option::is_some),
                            move || {
                                page_tabs_slot()
                                    .head(head)
                                    .tabs(props.tabs.place(|t| t))
                            },
                        ))
                        .child(when(head, move || {
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_start()
                                .gap_4()
                                .child(
                                    view()
                                        .min_w_0()
                                        .flex_1()
                                        .child(when(
                                            move || props.title.with(Option::is_some),
                                            move || {
                                                text(move || props.title.get().unwrap_or_default())
                                                    .role(AccessibilityRole::Header)
                                                    .app_class(Some(SharedString::from(
                                                        "truncate text-lg font-medium",
                                                    )))
                                            },
                                        ))
                                        .child(when(
                                            move || props.description.with(Option::is_some),
                                            move || {
                                                text(move || props.description.get().unwrap_or_default())
                                                    .app_class(Some(SharedString::from(
                                                        "text-sm text-muted-foreground",
                                                    )))
                                            },
                                        )),
                                )
                                .child(when(
                                    move || props.actions.with(Option::is_some),
                                    move || {
                                        view()
                                            .flex_row()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_2()
                                            .child(props.actions.place(|a| a))
                                    },
                                ))
                        }))
                },
            ))
            .child(
                when(props.fill, move || {
                    view()
                        .test_id("agent-app-page-content")
                        .flex_1()
                        .min_h_0()
                        .child(props.children)
                })
                .otherwise(move || view().gap_8().child(props.children)),
            )
            .child(when(
                move || props.footer.with(Option::is_some),
                move || {
                    // agentui's `sticky bottom-0 z-10`: held at the scroll's foot.
                    view()
                        .test_id("agent-app-page-footer")
                        .sticky()
                        .bottom_0()
                        .z_index(10)
                        .mt(Length::Auto)
                        .app_class(Some(SharedString::from("-mx-4 -mb-4 bg-background px-4 pt-2")))
                        .pb(crate::style::pb_safe_or(16.0))
                        .child(props.footer.place(|f| f))
                },
            ))
    };
    view().test_id("agent-app-page").flex_1().min_h_0().child(
        when(props.fill, move || {
            view().flex_1().min_h_0().overflow_hidden().child(column())
        })
        .otherwise(move || scroll().flex_1().min_h_0().child(column())),
    )
}

/// An AgentAppConversationList's `density`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppConversationListDensity {
    /// Outlined cards apart.
    #[default]
    Default,
    /// Rows 32pt, as the sidebar's, hovered.
    Compact,
}

/// What a list of conversations needs, the same for each page.
#[derive(Clone, Copy)]
struct ListData {
    conversations: Prop<Vec<AppConversation>>,
    href: Prop<Option<Href>>,
    selectable: Prop<bool>,
    loading_more: Prop<bool>,
    /// There are more to load (the app's `onLoadMore` given): as it changes.
    more: Prop<bool>,
    density: Prop<AgentAppConversationListDensity>,
    meta_align: Prop<Vec<ItemMetaAlign>>,
    meta_hide_below: Prop<Vec<Option<ItemMetaHideBelow>>>,
    conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    conversation_actions: Prop<Option<Renderer<AppConversation>>>,
    render_icon: Prop<Option<Renderer<AppConversation>>>,
    labels: Memo<AgentAppProjectLabels>,
}

/// The list's handlers: a row's target, a new one, the next ones.
#[derive(Clone)]
struct ListEvents {
    select: Rc<dyn Fn(AppTarget)>,
    new: Option<Rc<dyn Fn()>>,
    more: Option<Rc<dyn Fn()>>,
}

/// agentui's `AgentAppConversationList`: newest first, "Load more" while
/// there are more; with none, an empty state offering to start one, or,
/// `quiet`, a line. A row is an Item: its title a link over the row where
/// it has an address or `select`, at its end its status, the app's buttons
/// and its menu.
fn conversation_list(
    d: ListData,
    events: ListEvents,
    quiet: impl Fn() -> bool + Copy + 'static,
) -> AnyElement {
    let count = move || d.conversations.with(Vec::len);
    // The rows' facts in columns, as many as the most a row has.
    let facts = computed(move || {
        d.conversations
            .with(|c| c.iter().map(|c| c.meta.len()).max().unwrap_or(0))
    });
    let ends = computed(move || {
        d.conversation_menu.with(Option::is_some)
            || d.conversation_actions.with(Option::is_some)
            || d.conversations
                .with(|c| c.iter().any(|c| c.status.is_some()))
    });
    let new = events.new.clone();
    let more = events.more.clone();
    let select = events.select.clone();
    let empty = move || {
        let new = new.clone();
        when(quiet, move || {
            text(move || d.labels.with(|l| l.no_conversations.clone()))
                .test_id("agent-app-conversation-list-empty")
                .app_class(Some(SharedString::from("text-sm text-muted-foreground")))
                .into_element()
        })
        .otherwise(move || {
            let new = new.clone();
            crate::ui::empty::empty()
                .pb(px(128.0))
                .child(
                    crate::ui::empty::empty_header()
                        .child(
                            crate::ui::empty::empty_title()
                                .child(text(move || d.labels.with(|l| l.no_conversations.clone()))),
                        )
                        .child(crate::ui::empty::empty_description().child(text(move || {
                            d.labels.with(|l| l.no_conversations_hint.clone())
                        }))),
                )
                .child(match new {
                    Some(new) => crate::ui::empty::empty_content()
                        .child(
                            crate::ui::button::button()
                                .variant(ButtonVariant::Outline)
                                .on_press(move || new())
                                .child(glyph_stroked(|| IconName::PencilEdit02, None, "2").size_4())
                                .child(text(move || d.labels.with(|l| l.new_conversation.clone()))),
                        )
                        .into_element(),
                    None => view().into_element(),
                })
                .into_element()
        })
        .into_element()
    };
    let rows = move || {
        let select = select.clone();
        let size = match untracked(move || d.density.get()) {
            AgentAppConversationListDensity::Compact => ItemSize::Compact,
            AgentAppConversationListDensity::Default => ItemSize::Sm,
        };
        let columns = untracked(move || facts.get() + usize::from(ends.get() && facts.get() > 0));
        crate::ui::item::item_group()
            .test_id("conversation-list")
            .size(size)
            .columns((columns > 0).then_some(columns as f64))
            .child(each(
                move || d.conversations.get(),
                |c: &AppConversation| c.id.clone(),
                move |c, _| conversation_item(d, c, select.clone(), size, facts),
            ))
            .into_element()
    };
    let load_more = move || {
        let more = more.clone();
        let has_more = more.is_some();
        when(
            move || has_more && d.more.get() && count() > 0,
            move || {
                let more = more.clone();
                crate::ui::button::button()
                    .variant(ButtonVariant::Outline)
                    .disabled(move || d.loading_more.get())
                    // agentui's `aria-busy` while the next ones load.
                    .busy(move || d.loading_more.get())
                    .on_press(move || {
                        if let Some(m) = &more {
                            m()
                        }
                    })
                    .self_center()
                    .child(when(
                        move || d.loading_more.get(),
                        crate::ui::spinner::spinner,
                    ))
                    .child(text(move || d.labels.with(|l| l.load_more.clone())))
            },
        )
        .into_element()
    };
    view()
        .gap_3()
        .child(when(move || count() == 0, empty.clone()).otherwise(rows))
        .child(load_more())
        .into_element()
}

/// A conversation's row: its icon, title (a link over the row), what it
/// is, its facts in the list's columns, its status, buttons and menu.
fn conversation_item(
    d: ListData,
    c: ReadSignal<AppConversation>,
    select: Rc<dyn Fn(AppTarget)>,
    size: ItemSize,
    facts: Memo<usize>,
) -> AnyElement {
    let id = move || c.with(|c| c.id.clone());
    let target = move || AppTarget {
        conversation: Some(c.with_untracked(|c| c.id.clone())),
        ..Default::default()
    };
    let linked = move || d.href.with(Option::is_some) || d.selectable.get();
    let href = move || d.href.with(|h| h.as_ref().and_then(|h| h(target())));
    let phone = matches!(idiom(), Idiom::Phone);
    let actions = move || {
        view()
            .flex_row()
            .items_center()
            .gap_2()
            .child(when(
                move || c.with(|c| c.status.is_some()),
                move || {
                    conversation_status_mark()
                        .status(move || c.with(|c| c.status))
                        .label(move || {
                            let s = c.with(|c| c.status).unwrap_or_default();
                            d.labels.with(|l| l.status.of(s))
                        })
                },
            ))
            .child(when(
                move || d.conversation_actions.with(Option::is_some),
                move || {
                    dynamic(move || {
                        untracked(move || {
                            d.conversation_actions
                                .get()
                                .map(|r| {
                                    r.render(format!("actions:{}", id()), c.get())
                                        .into_element()
                                })
                                .unwrap_or_else(|| view().into_element())
                        })
                    })
                },
            ))
            .child(when(
                move || d.conversation_menu.with(Option::is_some),
                move || {
                    crate::ui::dropdown_menu::dropdown_menu()
                        .align(crate::ui::dropdown_menu::DropdownMenuAlign::End)
                        .trigger(
                            crate::ui::button::button()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .accessibility_label(move || {
                                    let t = c.with(|c| c.title.clone());
                                    Some(d.labels.with(|l| (l.conversation_menu)(t)))
                                })
                                .child(
                                    glyph_stroked(|| IconName::MoreHorizontal, None, "2").size_4(),
                                ),
                        )
                        .child(dynamic(move || {
                            untracked(move || {
                                d.conversation_menu
                                    .get()
                                    .map(|r| {
                                        r.render(format!("conversation:{}", id()), c.get())
                                            .into_element()
                                    })
                                    .unwrap_or_else(|| view().into_element())
                            })
                        }))
                },
            ))
    };
    let select2 = select.clone();
    crate::ui::item::item()
        .variant(ItemVariant::Outline)
        .size(size)
        .pressable(move || linked() && d.href.with(Option::is_none))
        .href(href)
        .open_with(nsh_base::LinkOpenWith::App)
        .label(move || Some(c.with(|c| c.title.clone())))
        .test_id(SharedString::from(format!(
            "conversation-row:{}",
            c.with_untracked(|c| c.id.clone())
        )))
        .on_press(move || {
            if d.href.with(Option::is_none) {
                select(target())
            }
        })
        .on_open(move |_: &SharedString| select2(target()))
        .actions(actions())
        .child(when(
            move || c.with(|c| c.drawn_icon) && d.render_icon.with(Option::is_some),
            move || {
                crate::ui::item::item_media()
                    .test_id(&format!(
                        "conversation-icon:{}",
                        c.with_untracked(|c| c.id.clone())
                    ))
                    .child(dynamic(move || {
                        let render = d.render_icon.get()?;
                        let key = SharedString::from(format!(
                            "icon:{}",
                            c.with_untracked(|c| c.id.clone())
                        ));
                        Some(render.render(key, c.get()))
                    }))
            },
        ))
        .child(when(
            move || c.with(|c| c.icon.is_some()),
            move || {
                crate::ui::item::item_media()
                    .test_id(&format!(
                        "conversation-icon:{}",
                        c.with_untracked(|c| c.id.clone())
                    ))
                    .child(
                        glyph_stroked(
                            move || c.with(|c| c.icon.unwrap_or(IconName::Folder01)),
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4(),
                    )
            },
        ))
        .child(
            crate::ui::item::item_content()
                .child(
                    crate::ui::item::item_title().text(move || Some(c.with(|c| c.title.clone()))),
                )
                .child(when(
                    move || c.with(|c| c.description.is_some()),
                    move || {
                        crate::ui::item::item_description().child(text(move || {
                            c.with(|c| c.description.clone().unwrap_or_default())
                        }))
                    },
                ))
                .child(when(
                    move || {
                        phone && facts.get() > 0 && c.with(|c| c.meta.iter().any(Option::is_some))
                    },
                    move || {
                        crate::ui::item::item_description()
                            .phone_only(true)
                            .child(text(move || {
                                c.with(|c| {
                                    c.meta
                                        .iter()
                                        .flatten()
                                        .map(|f| f.as_str())
                                        .collect::<Vec<_>>()
                                        .join(" · ")
                                })
                            }))
                    },
                )),
        )
        .child(when(
            move || !phone,
            move || {
                // Its facts in the list's columns, an empty one where it has none.
                each(
                    move || (0..facts.get()).collect::<Vec<_>>(),
                    |i: &usize| *i,
                    move |i, _| {
                        let i = i.get_untracked();
                        crate::ui::item::item_meta()
                            .test_id(&format!(
                                "conversation-meta:{}:{i}",
                                c.with_untracked(|c| c.id.clone())
                            ))
                            .min_h(px(crate::theme::number::leading_xs()))
                            .align(move || {
                                d.meta_align
                                    .with(|a| a.get(i).copied().unwrap_or(ItemMetaAlign::Start))
                            })
                            .hide_below(move || {
                                d.meta_hide_below.with(|h| h.get(i).copied().flatten())
                            })
                            .child(text(move || {
                                c.with(|c| c.meta.get(i).cloned().flatten().unwrap_or_default())
                            }))
                    },
                )
            },
        ))
        .into_element()
}

/// The props of [`AgentAppConversationList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppConversationListProps {
    /// Newest first: the ones loaded so far.
    #[prop(default)]
    pub conversations: Prop<Vec<AppConversation>>,
    /// A conversation's address, to make its row a link.
    pub href: Prop<Option<Href>>,
    /// Rows go somewhere (agentui's `onSelect` given).
    #[prop(default)]
    pub selectable: Prop<bool>,
    /// A new one is offered where there are none (`onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// There are more to load (`onLoadMore` given).
    #[prop(default)]
    pub more: Prop<bool>,
    /// While the next ones load.
    #[prop(default)]
    pub loading_more: Prop<bool>,
    /// With none, a line, not a block offering to start one.
    #[prop(default)]
    pub quiet: Prop<bool>,
    /// `compact`, for a long list.
    #[prop(default)]
    pub density: Prop<AgentAppConversationListDensity>,
    /// Where each column of the rows' `meta` lines up.
    #[prop(default)]
    pub meta_align: Prop<Vec<ItemMetaAlign>>,
    /// Below which width each column of the rows' `meta` goes.
    #[prop(default)]
    pub meta_hide_below: Prop<Vec<Option<ItemMetaHideBelow>>>,
    /// Buttons at a row's end, before its menu.
    pub conversation_actions: Prop<Option<Renderer<AppConversation>>>,
    /// A row's menu items, made as it opens.
    pub conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    /// Draws the icons of the rows with `drawn_icon` (agentui's `icon` a
    /// node: an agent's mark): a TSX app's node in a row is not placed
    /// (nsh), a renderer's content is.
    pub render_icon: Prop<Option<Renderer<AppConversation>>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentAppProjectLabels>,
}

/// The events of a list of conversations and of the pages holding one.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppConversationListEvent {
    /// The reader goes to a conversation (`onSelect`).
    #[args(target)]
    Select(AppTarget),
    /// A new one (`onNewConversation`).
    NewConversation,
    /// The next ones (`onLoadMore`).
    LoadMore,
}

/// agentui's `AgentAppConversationList`.
#[component]
pub fn AgentAppConversationList(
    props: AgentAppConversationListProps,
    cx: Scope<AgentAppConversationListEvent>,
) -> impl IntoElement {
    let d = ListData {
        conversations: props.conversations,
        href: props.href,
        selectable: props.selectable,
        loading_more: props.loading_more,
        more: props.more,
        density: props.density,
        meta_align: props.meta_align,
        meta_hide_below: props.meta_hide_below,
        conversation_menu: props.conversation_menu,
        conversation_actions: props.conversation_actions,
        render_icon: props.render_icon,
        labels: computed(move || props.labels.get()),
    };
    let events = ListEvents {
        select: Rc::new(move |t| cx.emit(AgentAppConversationListEvent::Select(t))),
        new: untracked(|| props.new_conversations.get()).then(|| {
            Rc::new(move || cx.emit(AgentAppConversationListEvent::NewConversation)) as Rc<dyn Fn()>
        }),
        more: Some(
            Rc::new(move || cx.emit(AgentAppConversationListEvent::LoadMore)) as Rc<dyn Fn()>,
        ),
    };
    conversation_list(d, events, move || props.quiet.get())
}

/// The props of [`AgentAppProject`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppProjectProps {
    /// The project.
    #[prop(default)]
    pub project: Prop<AppProject>,
    /// Newest first: the ones loaded so far.
    #[prop(default)]
    pub conversations: Prop<Vec<AppConversation>>,
    /// A conversation's address.
    pub href: Prop<Option<Href>>,
    /// Rows go somewhere (`onSelect` given).
    #[prop(default)]
    pub selectable: Prop<bool>,
    /// The app starts conversations in it (`onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// There are more to load (`onLoadMore` given).
    #[prop(default)]
    pub more: Prop<bool>,
    /// While the next ones load.
    #[prop(default)]
    pub loading_more: Prop<bool>,
    /// The app's buttons beside "New conversation".
    pub actions: Prop<Option<Slot>>,
    /// Its list's density.
    #[prop(default)]
    pub density: Prop<AgentAppConversationListDensity>,
    /// Its list's columns' alignment.
    #[prop(default)]
    pub meta_align: Prop<Vec<ItemMetaAlign>>,
    /// Its list's columns' widths.
    #[prop(default)]
    pub meta_hide_below: Prop<Vec<Option<ItemMetaHideBelow>>>,
    /// Buttons at a row's end.
    pub conversation_actions: Prop<Option<Renderer<AppConversation>>>,
    /// A row's menu items.
    pub conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    /// Draws the icons of the rows with `drawn_icon` (agentui's `icon` a
    /// node: an agent's mark): a TSX app's node in a row is not placed
    /// (nsh), a renderer's content is.
    pub render_icon: Prop<Option<Renderer<AppConversation>>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<AgentAppProjectLabels>,
    /// The app's sections after the list.
    pub children: Prop<Children>,
}

/// The events of an [`AgentAppProject`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppProjectEvent {
    /// The reader goes to a conversation (`onSelect`).
    #[args(target)]
    Select(AppTarget),
    /// A new conversation in it, by its id (`onNewConversation`).
    #[args(project)]
    NewConversation(SharedString),
    /// The next ones (`onLoadMore`).
    LoadMore,
}

fn new_button(label: Memo<AgentAppProjectLabels>, press: Rc<dyn Fn()>) -> AnyElement {
    crate::ui::button::button()
        .variant(ButtonVariant::Outline)
        .on_press(move || press())
        .child(glyph_stroked(|| IconName::PencilEdit02, None, "2").size_4())
        .child(text(move || label.with(|l| l.new_conversation.clone())))
        .into_element()
}

/// agentui's `AgentAppProject`: a project's page, its name and directory, a
/// new conversation in it, its conversations, the app's sections after; one
/// that cannot be used says why and starts nothing.
#[component]
pub fn AgentAppProject(
    props: AgentAppProjectProps,
    cx: Scope<AgentAppProjectEvent>,
) -> impl IntoElement {
    let labels = computed(move || props.labels.get());
    let more = move || props.children.with(|c| !c.is_empty());
    let usable = move || props.project.with(|p| p.unavailable.is_none());
    let empty = move || props.conversations.with(Vec::is_empty) && !more();
    let start: Rc<dyn Fn()> = Rc::new(move || {
        cx.emit(AgentAppProjectEvent::NewConversation(
            props.project.with_untracked(|p| p.id.clone()),
        ))
    });
    let can_start = move || props.new_conversations.get() && usable();
    let d = ListData {
        conversations: props.conversations,
        href: props.href,
        selectable: props.selectable,
        loading_more: props.loading_more,
        more: props.more,
        density: props.density,
        meta_align: props.meta_align,
        meta_hide_below: props.meta_hide_below,
        conversation_menu: props.conversation_menu,
        conversation_actions: props.conversation_actions,
        render_icon: props.render_icon,
        labels,
    };
    let events = ListEvents {
        select: Rc::new(move |t| cx.emit(AgentAppProjectEvent::Select(t))),
        new: untracked(can_start).then(|| start.clone()),
        more: Some(Rc::new(move || cx.emit(AgentAppProjectEvent::LoadMore)) as Rc<dyn Fn()>),
    };
    let actions = {
        let start = start.clone();
        move || {
            let start = start.clone();
            view()
                .flex_row()
                .gap_2()
                .child(props.actions.place(|a| a))
                .child(when(
                    move || can_start() && !empty(),
                    move || new_button(labels, start.clone()),
                ))
        }
    };
    agent_app_page()
        .title(move || Some(props.project.with(own_name)))
        .description(move || Some(props.project.with(|p| p.path.clone())))
        .actions(when(
            move || props.actions.with(Option::is_some) || (can_start() && !empty()),
            actions,
        ))
        .child(when(
            move || !usable(),
            move || {
                crate::ui::alert::alert()
                    .variant(AlertVariant::Default)
                    .child(glyph_stroked(|| IconName::Alert02, None, "2").size_4())
                    .child(
                        crate::ui::alert::alert_title()
                            .child(text(move || labels.with(|l| l.unavailable.clone()))),
                    )
                    .child(crate::ui::alert::alert_description().child(text(move || {
                        props
                            .project
                            .with(|p| p.unavailable.clone().unwrap_or_default())
                    })))
            },
        ))
        .child(
            agent_app_project_section()
                .title(move || labels.with(|l| l.conversations.clone()))
                .style_with(move |s| if empty() { s.flex_1() } else { s })
                .child(conversation_list(d, events, more)),
        )
        .child(props.children)
}

/// The props of [`AgentAppConversations`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppConversationsProps {
    /// Newest first: the ones loaded so far.
    #[prop(default)]
    pub conversations: Prop<Vec<AppConversation>>,
    /// A conversation's address.
    pub href: Prop<Option<Href>>,
    /// Rows go somewhere (`onSelect` given).
    #[prop(default)]
    pub selectable: Prop<bool>,
    /// The app starts conversations (`onNewConversation` given).
    #[prop(default)]
    pub new_conversations: Prop<bool>,
    /// There are more to load (`onLoadMore` given).
    #[prop(default)]
    pub more: Prop<bool>,
    /// While the next ones load.
    #[prop(default)]
    pub loading_more: Prop<bool>,
    /// The app's buttons beside "New conversation".
    pub actions: Prop<Option<Slot>>,
    /// Its list's density.
    #[prop(default)]
    pub density: Prop<AgentAppConversationListDensity>,
    /// Its list's columns' alignment.
    #[prop(default)]
    pub meta_align: Prop<Vec<ItemMetaAlign>>,
    /// Its list's columns' widths.
    #[prop(default)]
    pub meta_hide_below: Prop<Vec<Option<ItemMetaHideBelow>>>,
    /// Buttons at a row's end.
    pub conversation_actions: Prop<Option<Renderer<AppConversation>>>,
    /// A row's menu items.
    pub conversation_menu: Prop<Option<Renderer<AppConversation>>>,
    /// Draws the icons of the rows with `drawn_icon` (agentui's `icon` a
    /// node: an agent's mark): a TSX app's node in a row is not placed
    /// (nsh), a renderer's content is.
    pub render_icon: Prop<Option<Renderer<AppConversation>>>,
    /// Its words (the hint: "Conversations started in no project show here.").
    #[prop(default = AgentAppProjectLabels {
        no_conversations_hint: "Conversations started in no project show here.".into(),
        ..Default::default()
    })]
    pub labels: Prop<AgentAppProjectLabels>,
    /// The app's sections after the list.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppConversations`: the page of the conversations in no
/// project, all of them as the app loads them, and a new one in none.
#[component]
pub fn AgentAppConversations(
    props: AgentAppConversationsProps,
    cx: Scope<AgentAppConversationListEvent>,
) -> impl IntoElement {
    let labels = computed(move || props.labels.get());
    let more = move || props.children.with(|c| !c.is_empty());
    let empty = move || props.conversations.with(Vec::is_empty) && !more();
    let start: Rc<dyn Fn()> =
        Rc::new(move || cx.emit(AgentAppConversationListEvent::NewConversation));
    let d = ListData {
        conversations: props.conversations,
        href: props.href,
        selectable: props.selectable,
        loading_more: props.loading_more,
        more: props.more,
        density: props.density,
        meta_align: props.meta_align,
        meta_hide_below: props.meta_hide_below,
        conversation_menu: props.conversation_menu,
        conversation_actions: props.conversation_actions,
        render_icon: props.render_icon,
        labels,
    };
    let events = ListEvents {
        select: Rc::new(move |t| cx.emit(AgentAppConversationListEvent::Select(t))),
        new: untracked(|| props.new_conversations.get()).then(|| start.clone()),
        more: Some(
            Rc::new(move || cx.emit(AgentAppConversationListEvent::LoadMore)) as Rc<dyn Fn()>,
        ),
    };
    let actions = {
        let start = start.clone();
        move || {
            let start = start.clone();
            view()
                .flex_row()
                .gap_2()
                .child(props.actions.place(|a| a))
                .child(when(
                    move || props.new_conversations.get() && !empty(),
                    move || new_button(labels, start.clone()),
                ))
        }
    };
    agent_app_page()
        .title(move || Some(labels.with(|l| l.conversations.clone())))
        .actions(when(
            move || {
                props.actions.with(Option::is_some) || (props.new_conversations.get() && !empty())
            },
            actions,
        ))
        .child(
            view()
                .role(AccessibilityRole::Group)
                .label(move || labels.with(|l| l.conversations.clone()))
                .gap_3()
                .style_with(move |s| if empty() { s.flex_1() } else { s })
                .child(conversation_list(d, events, more)),
        )
        .child(props.children)
}
