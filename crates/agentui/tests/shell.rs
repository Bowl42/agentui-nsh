//! App shell components from Rust, headless: the app shell's
//! leaves. The gallery's status-mark pages keep the TSX library's
//! StatusMark (their part test ids, `:shape` and `:spinner`, are the TSX
//! port's); these are their assertions on the generated one.

use agentui::components::{self, ConversationStatusMarkStatus, StatusMarkTone};
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

/// On a Mac: a mouse to hover with.
fn desktop<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

const TONES: [(StatusMarkTone, &str); 5] = [
    (StatusMarkTone::Neutral, "neutral"),
    (StatusMarkTone::Info, "info"),
    (StatusMarkTone::Success, "success"),
    (StatusMarkTone::Warning, "warning"),
    (StatusMarkTone::Destructive, "destructive"),
];

#[component]
fn Marks() -> impl IntoElement {
    let mut row = view().p_4().gap_4();
    for grey in [false, true] {
        for (tone, name) in TONES {
            let id = format!("{}:{name}", if grey { "grey" } else { "tone" });
            row = row.child(
                components::status_mark()
                    .test_id(Some(SharedString::from(id.clone())))
                    .tone(tone)
                    .grey(grey)
                    .label(SharedString::from(id.clone())),
            );
        }
    }
    row.child(
        components::status_mark()
            .test_id("busy")
            .busy(true)
            .label("Running"),
    )
    .child(
        components::conversation_status_mark()
            .test_id("conversation")
            .status(Some(ConversationStatusMarkStatus::Waiting))
            .label("Needs you"),
    )
    .child(
        components::conversation_status_mark()
            .test_id("none")
            .status(None)
            .label("Nothing"),
    )
}

/// The view a mark holds first: its shape, or its spinner.
fn first_child(app: &Headless, id: &str) -> Option<String> {
    let nodes = app.screen().layout_nodes();
    let mark = nodes.iter().find(|n| n.test_id.as_deref() == Some(id))?.id;
    nodes
        .iter()
        .find(|n| n.parent == mark)
        .map(|n| format!("view:{}", n.id))
}

#[test]
fn status_marks_keep_their_box_shapes_and_names() {
    let mut app = start::<Marks>();
    app.wait_for("id:busy").unwrap();
    let screen = app.screen();
    // Default: a 16pt box named by its label.
    let b = screen.layout("id:tone:success").unwrap().unwrap().bounds;
    assert_eq!((b.size.width.0, b.size.height.0), (16.0, 16.0));
    assert_eq!(
        screen
            .accessibility(Some("id:tone:success"))
            .unwrap()
            .unwrap()
            .name,
        "tone:success"
    );
    let fill = |id: &str| {
        let shape = first_child(&app, id).expect("a shape");
        screen.view_style(&shape).unwrap().unwrap().background_color
    };
    let width = |id: &str| {
        let shape = first_child(&app, id).expect("a shape");
        screen.layout(&shape).unwrap().unwrap().bounds.size.width.0
    };
    // Colors: four fills told apart; in grey, the dots one grey, the danger stronger.
    let colored: std::collections::HashSet<_> = ["neutral", "info", "success", "destructive"]
        .iter()
        .map(|t| fill(&format!("tone:{t}")))
        .collect();
    assert_eq!(colored.len(), 4);
    let grey: std::collections::HashSet<_> = ["neutral", "info", "success"]
        .iter()
        .map(|t| fill(&format!("grey:{t}")))
        .collect();
    assert_eq!(grey.len(), 1);
    let dot = *grey.iter().next().unwrap();
    let c = dot.expect("a grey fill");
    assert!(c >> 24 == (c >> 16) & 0xff && (c >> 16) & 0xff == (c >> 8) & 0xff);
    assert_ne!(fill("grey:destructive"), dot);
    // A warning's ring is 10pt, a dot 8pt.
    assert_eq!(width("tone:warning"), 10.0);
    assert_eq!(width("tone:neutral"), 8.0);
}

#[test]
fn a_busy_mark_is_a_named_spinner() {
    let mut app = start::<Marks>();
    app.wait_for("id:busy").unwrap();
    let screen = app.screen();
    assert!(screen.accessibility_state("id:busy").unwrap().busy);
    assert_eq!(
        screen.accessibility(Some("id:busy")).unwrap().unwrap().name,
        "Running"
    );
    // Exactly one named image: the mark, not its spinner.
    assert_eq!(screen.count("role:image[Running]").unwrap(), 1);
    assert_eq!(
        screen.accessibility(Some("id:busy")).unwrap().unwrap().role,
        Some(AccessibilityRole::Image)
    );
    // Its first view is the spinner: no fill of a shape.
    let first = first_child(&app, "busy").expect("a spinner");
    assert_eq!(
        screen.view_style(&first).unwrap().unwrap().background_color,
        None
    );
}

#[test]
fn a_busy_mark_s_spinner_is_hidden_from_screen_readers() {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    // The headless screen keeps a hidden subtree in its accessibility tree
    // (it does not read `accessibilityElementsHidden`), so the flag is read
    // from the props the core mounts: the spinner's progressbar sits in a
    // view hidden from screen readers, and the mark itself is not hidden.
    let mut app = start::<Marks>();
    let hidden: Arc<Mutex<HashMap<NodeIdOf, bool>>> = Arc::new(Mutex::new(HashMap::new()));
    let seen = Arc::clone(&hidden);
    app.observe(move |_step, batch| {
        let mut map = seen.lock().unwrap();
        for item in &batch.items {
            if let nsh_core::MountItem::ViewProps { id, props } = item {
                map.insert(*id, props.accessibility.hidden);
            }
        }
    });
    app.wait_for("id:busy:spinner").unwrap();
    app.settle();
    let screen = app.screen();
    let busy = screen.id("id:busy").unwrap();
    let nodes = screen.layout_nodes();
    let parent_of = |id: NodeIdOf| nodes.iter().find(|n| n.id == id).map(|n| n.parent);
    let map = hidden.lock().unwrap();
    let mut at = screen.id("id:busy:spinner").unwrap();
    let mut covered = false;
    while at != busy {
        covered |= map.get(&at).copied().unwrap_or(false);
        at = parent_of(at).expect("the spinner is inside the mark");
    }
    assert!(covered, "the spinner is hidden from screen readers");
    assert!(!map.get(&busy).copied().unwrap_or(false));
}

#[test]
fn a_conversation_status_is_its_mark_or_nothing() {
    let mut app = start::<Marks>();
    app.wait_for("id:busy").unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("label:Needs you").unwrap(), 1);
    // No status: nothing shown.
    assert_eq!(screen.count("label:Nothing").unwrap(), 0);
}

#[component]
fn Skeletons() -> impl IntoElement {
    view()
        .p_4()
        .w(px(400.0))
        .child(components::conversation_skeleton().test_id("conversation"))
        .child(
            components::skeleton_lines()
                .test_id("lines")
                .widths(vec!["w-1/2".into(), "w-1/3".into()]),
        )
}

#[test]
fn skeletons_keep_the_lines_of_the_text_they_stand_for() {
    let mut app = start::<Skeletons>();
    app.wait_for("id:conversation").unwrap();
    let screen = app.screen();
    let state = screen
        .accessibility(Some("id:conversation"))
        .unwrap()
        .unwrap();
    assert_eq!(state.name, "Loading conversation");
    let nodes = screen.layout_nodes();
    let children = |id: &str| {
        let at = nodes
            .iter()
            .find(|n| n.test_id.as_deref() == Some(id))
            .unwrap()
            .id;
        nodes
            .iter()
            .filter(move |n| n.parent == at)
            .collect::<Vec<_>>()
    };
    // The reader's bubble: 44pt of content inside its 1pt clear border (agentui's
    // `box-content h-11 border`), 46pt in all.
    assert_eq!(children("conversation")[0].bounds.size.height.0, 46.0);
    // Its own lines: three, each a line of the conversation's 28pt.
    let conversation = children("conversation");
    let lines = conversation.last().unwrap().id;
    let rows: Vec<_> = nodes.iter().filter(|n| n.parent == lines).collect();
    assert_eq!(rows.len(), 3);
    for r in &rows {
        assert_eq!(r.bounds.size.height.0, 28.0);
    }
    // Given widths: one line each, the bar's width the class's share of the row.
    let rows = children("lines");
    assert_eq!(rows.len(), 2);
    let bar = |row: NodeIdOf| {
        nodes
            .iter()
            .rfind(|n| n.parent == row)
            .unwrap()
            .bounds
            .size
            .width
            .0
    };
    let w = rows[0].bounds.size.width.0;
    assert_eq!(bar(rows[0].id), w / 2.0);
    assert!((bar(rows[1].id) - w / 3.0).abs() < 0.5);
}

type NodeIdOf = nsh_core::NodeId;

#[component]
fn Waiting() -> impl IntoElement {
    view()
        .p_4()
        .w(px(400.0))
        .child(components::conversation_skeleton().test_id("conversation"))
}

/// The conversation's placeholder on a clock the test moves; less motion asked or not.
fn waiting_app(reduce: bool) -> Headless {
    let root = Root::of::<Waiting>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    config.environment.reduce_motion = reduce;
    Headless::start(config).expect("the engine starts")
}

#[test]
fn a_conversation_placeholder_shows_only_after_the_wait() {
    use std::time::Duration;
    for reduce in [false, true] {
        let mut app = waiting_app(reduce);
        app.wait_for("id:conversation").unwrap();
        let opacity = |app: &Headless| {
            app.screen()
                .view_style("id:conversation")
                .unwrap()
                .unwrap()
                .opacity
        };
        // Unseen while it waits (agentui's `--motion-wait`, 300ms), however short the load.
        assert_eq!(opacity(&app), 0.0);
        app.run_for(Duration::from_millis(250)).unwrap();
        assert_eq!(opacity(&app), 0.0);
        // Then it comes in (a native fade over `--motion-fade`, none with less motion: the
        // screen reports the value it goes to).
        app.run_for(Duration::from_millis(80)).unwrap();
        assert_eq!(opacity(&app), 1.0);
    }
}

#[component]
fn FormSkeletons() -> impl IntoElement {
    use agentui::components::FieldSkeletonControl;
    use agentui::ui::field::FieldOrientation;
    use agentui::ui::item::ItemMediaVariant;
    view()
        .p_4()
        .w(px(400.0))
        .gap_4()
        .child(
            view()
                .test_id("vertical")
                .child(components::field_skeleton()),
        )
        .child(
            view().test_id("horizontal").child(
                components::field_skeleton()
                    .orientation(FieldOrientation::Horizontal)
                    .description("w-2/3"),
            ),
        )
        .child(
            view().test_id("switch").child(
                components::field_skeleton()
                    .orientation(FieldOrientation::Horizontal)
                    .control(FieldSkeletonControl::Switch),
            ),
        )
        .child(components::item_skeleton().test_id("item"))
        .child(
            components::item_skeleton()
                .test_id("media")
                .media(Some(ItemMediaVariant::Icon))
                .description(vec!["w-3/5".into(), "w-1/2".into()]),
        )
}

/// The drawn boxes under the view of `id` (no children, some size), in the tree's order.
fn drawn(app: &Headless, id: &str) -> Vec<Bounds<Points>> {
    let nodes = app.screen().layout_nodes();
    let mut under = vec![
        nodes
            .iter()
            .find(|n| n.test_id.as_deref() == Some(id))
            .unwrap()
            .id,
    ];
    let mut out = vec![];
    for n in &nodes {
        if !under.contains(&n.parent) {
            continue;
        }
        under.push(n.id);
        let leaf = !nodes.iter().any(|c| c.parent == n.id);
        if leaf && n.bounds.size.width.0 > 0.0 && n.bounds.size.height.0 > 0.0 {
            out.push(n.bounds);
        }
    }
    out
}

#[test]
fn field_and_item_skeletons_hold_the_places_of_what_comes() {
    let mut app = start::<FormSkeletons>();
    app.wait_for("id:media").unwrap();
    // Over its control: the label's bar (10pt in a 20pt line), then an input's 32pt.
    let v = drawn(&app, "vertical");
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].size.height.0, 10.0);
    assert_eq!(v[1].size.height.0, 32.0);
    assert!(v[1].origin.y.0 > v[0].origin.y.0 + 10.0);
    // Beside it: the words first (a label and a description), the input after them, 192pt.
    let h = drawn(&app, "horizontal");
    assert_eq!(h.len(), 3);
    assert_eq!(h[0].size.width.0, 48.0);
    assert!(h[1].origin.y.0 > h[0].origin.y.0);
    assert_eq!(h[2].size.width.0, 192.0);
    assert!(h[2].origin.x.0 > h[0].origin.x.0 + 48.0);
    // A switch's place: 32 by 16 at the row's end.
    let s = drawn(&app, "switch");
    assert_eq!(s.len(), 2);
    assert_eq!((s[1].size.width.0, s[1].size.height.0), (32.0, 16.0));
    assert!(s[1].origin.x.0 > s[0].origin.x.0);
    // An item: its title's bar alone; with an icon, a 16pt square before the title and a bar
    // for each line of its description, under the title.
    let i = drawn(&app, "item");
    assert_eq!(i.len(), 1);
    let m = drawn(&app, "media");
    assert_eq!(m.len(), 4);
    assert_eq!((m[0].size.width.0, m[0].size.height.0), (16.0, 16.0));
    assert!(m[1].origin.x.0 > m[0].origin.x.0 + 16.0);
    assert!(m[2].origin.y.0 > m[1].origin.y.0 && m[3].origin.y.0 > m[2].origin.y.0);
}

#[test]
fn a_marks_label_shows_while_the_pointer_rests_on_it() {
    let mut app = desktop::<Marks>();
    app.wait_for("id:busy").unwrap();
    assert!(!app.screen().shows("tone:warning"));
    app.hover("id:tone:warning").unwrap();
    app.wait_for("text:tone:warning").unwrap();
    app.hover("id:busy").unwrap();
    app.wait_for_gone("text:tone:warning", std::time::Duration::from_secs(5))
        .unwrap();
}

// The generated sidebar (crate::ui::sidebar, agentui's composition). The
// gallery's sidebar pages use the TSX library's sidebar (its `label` and
// `icon` API); these are their assertions on agentui's.

use agentui::ui::{self, SidebarCollapsible};

fn shell(collapsible: SidebarCollapsible) -> impl IntoElement {
    let opened = signal(SharedString::from("none"));
    view()
        .size_full()
        .child(
            ui::sidebar_provider()
                .on_open_change(move |open: &bool| opened.set(format!("{open}").into()))
                .child(
                    ui::sidebar()
                        .collapsible(collapsible)
                        .child(view().test_id("nav").h_8().child("Projects"))
                        .child(ui::sidebar_rail().test_id("rail")),
                )
                .child(
                    ui::sidebar_inset().child(
                        view()
                            .test_id("main")
                            .child(ui::sidebar_trigger().test_id("trigger")),
                    ),
                ),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Opened {}", opened.get()))
        }))
}

#[component]
fn Offcanvas() -> impl IntoElement {
    shell(SidebarCollapsible::Offcanvas)
}

fn variant_shell(variant: ui::SidebarVariant) -> impl IntoElement {
    view().size_full().child(
        ui::sidebar_provider()
            .child(ui::sidebar().variant(variant).child("Projects"))
            .child(ui::sidebar_inset().test_id("inset").child("Main")),
    )
}

#[component]
fn InsetVariant() -> impl IntoElement {
    variant_shell(ui::SidebarVariant::Inset)
}

#[component]
fn PlainVariant() -> impl IntoElement {
    variant_shell(ui::SidebarVariant::Sidebar)
}

#[test]
fn beside_an_inset_sidebar_the_main_area_is_a_card() {
    // agentui's `sm:peer-data-[variant=inset]:m-2 ml-0 rounded-xl shadow-sm`:
    // the provider counts its inset sidebars (crate::has).
    let mut app = desktop::<InsetVariant>();
    app.wait_for("id:inset").unwrap();
    app.settle();
    let card = app.screen().layout("id:inset").unwrap().unwrap().bounds;
    assert_eq!(card.origin.y.0, 8.0);
    let mut app = desktop::<PlainVariant>();
    app.wait_for("id:inset").unwrap();
    app.settle();
    let plain = app.screen().layout("id:inset").unwrap().unwrap().bounds;
    assert_eq!(plain.origin.y.0, 0.0);
}

#[component]
fn HoverActions() -> impl IntoElement {
    view().size_full().child(
        ui::sidebar_provider().child(
            ui::sidebar().child(
                ui::sidebar_menu().child(
                    ui::sidebar_menu_item()
                        .test_id("row")
                        .child(ui::sidebar_menu_button().child("Inbox"))
                        .child(
                            ui::sidebar_menu_action()
                                .test_id("more")
                                .show_on_hover(true)
                                .child("…"),
                        ),
                ),
            ),
        ),
    )
}

#[test]
fn a_menu_item_s_action_shows_on_hover_or_focus_on_a_desktop() {
    // agentui's `showOnHover`: `pointer-fine:opacity-0` and the menu item's
    // `group-hover/menu-item:` and `group-focus-within/menu-item:` `opacity-100`.
    let mut app = desktop::<HoverActions>();
    app.wait_for("id:more").unwrap();
    let opacity = |app: &Headless| app.screen().view_style("id:more").unwrap().unwrap().opacity;
    assert_eq!(opacity(&app), 0.0);
    app.hover("id:row").unwrap();
    assert_eq!(opacity(&app), 1.0);
}

#[component]
fn Icons() -> impl IntoElement {
    shell(SidebarCollapsible::Icon)
}

fn x_of(app: &Headless, id: &str) -> f32 {
    app.screen()
        .layout(&format!("id:{id}"))
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .x
        .0
}

fn width_of(app: &Headless, id: &str) -> f32 {
    app.screen()
        .layout(&format!("id:{id}"))
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0
}

#[test]
fn the_sidebar_opens_beside_the_main_area_and_slides_off_the_canvas() {
    let mut app = desktop::<Offcanvas>();
    app.wait_for("id:main").unwrap();
    // Open (`defaultOpen`): 16rem wide (its rule inside), the main area after it.
    assert_eq!(width_of(&app, "nav"), 255.0);
    assert_eq!(x_of(&app, "main"), 256.0);
    // The trigger toggles it: off the canvas, the main area the window's.
    app.press("id:trigger").unwrap();
    app.wait_for("Opened false").unwrap();
    app.settle();
    assert_eq!(x_of(&app, "main"), 0.0);
    let nav = app.screen().layout("id:nav").unwrap();
    assert!(nav.is_none_or(|n| n.bounds.origin.x.0 + n.bounds.size.width.0 <= 0.0));
    // Cmd+B (or Ctrl+B) toggles it back, as agentui's window shortcut.
    app.press_key("meta+b").unwrap();
    app.wait_for("Opened true").unwrap();
    app.settle();
    assert_eq!(x_of(&app, "main"), 256.0);
    app.press_key("ctrl+b").unwrap();
    app.wait_for("Opened false").unwrap();
}

#[test]
fn the_rail_toggles_it_and_is_out_of_the_keyboard_s_way() {
    let mut app = desktop::<Offcanvas>();
    // Named by its label, as the trigger is: two buttons of that name, the rail inside the sidebar.
    let rail = "id:rail >> role:button[Toggle Sidebar]";
    app.wait_for(rail).unwrap();
    app.press(rail).unwrap();
    app.wait_for("Opened false").unwrap();
    app.press(rail).unwrap();
    app.wait_for("Opened true").unwrap();
}

#[component]
fn SidebarTabOrder() -> impl IntoElement {
    let hit = signal(SharedString::from("none"));
    view()
        .size_full()
        .child(
            ui::sidebar_provider()
                .child(
                    ui::sidebar()
                        .child(
                            ui::sidebar_menu_button()
                                .on_press(move || hit.set("nav".into()))
                                .child("Inbox"),
                        )
                        .child(ui::sidebar_rail().test_id("rail")),
                )
                .child(
                    ui::sidebar_inset().child(
                        nsh_base::button()
                            .on_press(move || hit.set("main".into()))
                            .child("Main action"),
                    ),
                ),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Hit {}", hit.get()))
        }))
}

#[test]
fn sidebar_tab_order_visits_sidebar_before_inset_and_skips_rail() {
    let mut app = desktop::<SidebarTabOrder>();
    app.wait_for("text:Inbox").unwrap();
    // First Tab lands on the sidebar's button, not the inset's.
    app.press_key("Tab").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("Hit nav").unwrap();
    // Second Tab skips the rail and lands on the inset's button.
    app.press_key("Tab").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("Hit main").unwrap();
}

#[test]
fn collapsed_to_icons_it_keeps_a_3rem_column() {
    let mut app = desktop::<Icons>();
    app.wait_for("id:main").unwrap();
    app.press("id:trigger").unwrap();
    app.wait_for("Opened false").unwrap();
    app.settle();
    assert_eq!(x_of(&app, "main"), 48.0);
    assert_eq!(width_of(&app, "nav"), 47.0);
}

#[test]
fn on_a_phone_the_sidebar_is_a_sheet_the_trigger_opens() {
    let mut app = start::<Offcanvas>();
    app.wait_for("id:main").unwrap();
    // Closed: no column beside the main area, its content not made.
    assert_eq!(x_of(&app, "main"), 0.0);
    assert!(app.screen().layout("id:nav").unwrap().is_none());
    app.press("id:trigger").unwrap();
    app.wait_for("id:nav").unwrap();
    // The phone's sheet holds it, 18rem wide (agentui's SIDEBAR_WIDTH_MOBILE), at the start edge.
    assert_eq!(x_of(&app, "nav"), 0.0);
    assert_eq!(width_of(&app, "nav"), 287.0);
}

// The sidebar's smaller parts: a group's content, a sub menu and its rows,
// a loading row, the separator and the footer.

#[component]
fn SidebarParts() -> impl IntoElement {
    let hit = signal(SharedString::from("none"));
    let sub = ui::sidebar_menu_sub()
        .test_id("sub")
        .child(
            ui::sidebar_menu_sub_item().test_id("sub-item").child(
                ui::sidebar_menu_sub_button()
                    .test_id("sub-overview")
                    .pressable(true)
                    .is_active(true)
                    .on_press(move || hit.set("overview".into()))
                    .child("Overview"),
            ),
        )
        .child(
            ui::sidebar_menu_sub_item().child(
                ui::sidebar_menu_sub_button()
                    .test_id("sub-settings")
                    .pressable(true)
                    .on_press(move || hit.set("settings".into()))
                    .child("Settings"),
            ),
        )
        .child(
            ui::sidebar_menu_sub_item().child(
                ui::sidebar_menu_sub_button()
                    .test_id("sub-archived")
                    .pressable(true)
                    .disabled(true)
                    .on_press(move || hit.set("archived".into()))
                    .child("Archived"),
            ),
        );
    let menu = ui::sidebar_menu()
        .child(
            ui::sidebar_menu_item()
                .child(
                    ui::sidebar_menu_button()
                        .on_press(move || hit.set("projects".into()))
                        .child("Projects"),
                )
                .child(sub),
        )
        .child(
            ui::sidebar_menu_item().child(
                ui::sidebar_menu_skeleton()
                    .test_id("skeleton")
                    .show_icon(true),
            ),
        );
    view()
        .size_full()
        .child(
            ui::sidebar_provider().child(
                ui::sidebar()
                    .child(
                        ui::sidebar_group_content()
                            .test_id("group-content")
                            .child(menu),
                    )
                    .child(ui::sidebar_separator().test_id("separator"))
                    .child(
                        ui::sidebar_footer().test_id("footer").child(
                            ui::sidebar_menu_button()
                                .on_press(move || hit.set("account".into()))
                                .child("Account"),
                        ),
                    ),
            ),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Hit {}", hit.get()))
        }))
}

#[test]
fn sidebar_parts_render_their_look_and_roles() {
    let mut app = desktop::<SidebarParts>();
    app.wait_for("id:footer").unwrap();
    app.settle();
    let screen = app.screen();
    let content = screen.layout("id:group-content").unwrap().unwrap().bounds;
    // The group's content holds the menu and its sub menu, both lists.
    assert_eq!(screen.count("id:group-content >> role:list").unwrap(), 2);
    // The separator: a 1pt rule, 8pt in from each side (`mx-2`), not read out.
    let rule = screen.layout("id:separator").unwrap().unwrap().bounds;
    assert_eq!(rule.size.height.0, 1.0);
    assert_eq!(rule.origin.x.0 - content.origin.x.0, 8.0);
    assert_eq!(rule.size.width.0, content.size.width.0 - 16.0);
    assert!(rule.origin.y.0 >= content.origin.y.0 + content.size.height.0);
    assert_eq!(
        screen
            .accessibility(Some("id:separator"))
            .unwrap()
            .unwrap()
            .role,
        None
    );
    // The footer: after the separator, holding its button.
    let footer = screen.layout("id:footer").unwrap().unwrap().bounds;
    assert!(footer.origin.y.0 >= rule.origin.y.0 + 1.0);
    assert_eq!(
        screen.count("id:footer >> role:button[Account]").unwrap(),
        1
    );
    // The loading row: a 32pt row, a 16pt icon first, nothing to read or press.
    let skeleton = screen.layout("id:skeleton").unwrap().unwrap().bounds;
    assert_eq!(skeleton.size.height.0, 32.0);
    let icon = first_child(&app, "skeleton").expect("an icon's place");
    let icon = screen.layout(&icon).unwrap().unwrap().bounds;
    assert_eq!((icon.size.width.0, icon.size.height.0), (16.0, 16.0));
    let skeleton_node = screen.accessibility(Some("id:skeleton")).unwrap().unwrap();
    assert_eq!(skeleton_node.role, None);
    assert!(skeleton_node.children.is_empty());
    assert_eq!(screen.count("id:skeleton >> role:button").unwrap(), 0);
    // The sub menu: a list of its buttons, its items no element of their own.
    let sub = screen.accessibility(Some("id:sub")).unwrap().unwrap();
    assert_eq!(sub.role, Some(AccessibilityRole::List));
    let names: Vec<_> = sub.children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Overview", "Settings", "Archived"]);
    assert!(
        sub.children
            .iter()
            .all(|c| c.role == Some(AccessibilityRole::Button))
    );
    assert!(sub.children[2].disabled);
    assert_eq!(screen.count("id:sub-item >> id:sub-overview").unwrap(), 1);
    // A sub button is 28pt (`h-7`); the active one takes the accent fill.
    let row = screen.layout("id:sub-overview").unwrap().unwrap().bounds;
    assert_eq!(row.size.height.0, 28.0);
    assert_ne!(
        screen
            .view_style("id:sub-overview")
            .unwrap()
            .unwrap()
            .background_color,
        screen
            .view_style("id:sub-settings")
            .unwrap()
            .unwrap()
            .background_color
    );
}

#[test]
fn a_sidebar_sub_button_presses_unless_disabled() {
    let mut app = desktop::<SidebarParts>();
    app.wait_for("id:sub-overview").unwrap();
    app.press("role:button[Overview]").unwrap();
    app.wait_for("Hit overview").unwrap();
    app.press("id:sub-settings").unwrap();
    app.wait_for("Hit settings").unwrap();
    assert!(app.screen().enabled("id:sub-overview").unwrap());
    assert!(!app.screen().enabled("id:sub-archived").unwrap());
}

#[test]
fn tab_reaches_sub_menu_rows_and_skips_disabled_loading_and_separator() {
    let mut app = desktop::<SidebarParts>();
    app.wait_for("id:footer").unwrap();
    for hit in ["projects", "overview", "settings", "account"] {
        app.press_key("Tab").unwrap();
        app.press_key("Return").unwrap();
        app.wait_for(&format!("Hit {hit}")).unwrap();
    }
}

fn column_page(width: f32) -> impl IntoElement {
    view().test_id("page").w(px(width)).child(
        components::agent_app_column()
            .test_id("column")
            .child(view().test_id("line").h_8()),
    )
}

#[component]
fn WideColumn() -> impl IntoElement {
    column_page(1200.0)
}

#[component]
fn NarrowColumn() -> impl IntoElement {
    column_page(400.0)
}

#[test]
fn agent_app_column_is_784pt_at_most_centred_with_16pt_sides() {
    // Wide: 784pt, centred, its content 16pt in from each side.
    let mut app = desktop_at::<WideColumn>(1280.0, 800.0);
    app.wait_for("id:line").unwrap();
    let page = bounds_of(&app, "id:page");
    let column = bounds_of(&app, "id:column");
    let line = bounds_of(&app, "id:line");
    assert_eq!(column.size.width.0, 784.0);
    assert_eq!(column.origin.x.0 - page.origin.x.0, 208.0);
    assert_eq!(line.origin.x.0 - column.origin.x.0, 16.0);
    assert_eq!(line.size.width.0, 752.0);
    // Narrow: the whole width, still 16pt sides.
    let mut app = desktop_at::<NarrowColumn>(1280.0, 800.0);
    app.wait_for("id:line").unwrap();
    let page = bounds_of(&app, "id:page");
    let column = bounds_of(&app, "id:column");
    let line = bounds_of(&app, "id:line");
    assert_eq!(column.size.width.0, 400.0);
    assert_eq!(column.origin.x.0, page.origin.x.0);
    assert_eq!(line.size.width.0, 368.0);
}

// The project picker (crate::components::project_picker, written by hand):
// the gallery's project-picker pages keep the TSX library's (its own API:
// `testID`, `accessibilityLabel`, JSON row values); these are their
// assertions on agentui's.

use agentui::components::{
    AppProject, ProjectPickerEvent, ProjectPickerGroup, ProjectPickerVariant,
};

fn project(id: &str, path: &str) -> AppProject {
    AppProject {
        id: id.to_string().into(),
        path: path.to_string().into(),
        ..Default::default()
    }
}

fn local() -> Vec<AppProject> {
    vec![project("app", "~/code/app"), project("docs", "~/code/docs")]
}

/// A picker of `groups` (or `projects`), its value and the last event shown.
fn picker(
    id: &'static str,
    projects: Vec<AppProject>,
    groups: Option<Vec<ProjectPickerGroup>>,
    value: Option<&str>,
) -> impl IntoElement {
    let value = signal(value.map(|v| SharedString::from(v.to_string())));
    let heard = signal(SharedString::from("none"));
    view()
        .p_4()
        .gap_2()
        .child(
            components::project_picker()
                .test_id(id)
                .projects(projects)
                .groups(groups)
                .value(move || value.get())
                .addable(true)
                .on_value_change(move |e: &ProjectPickerEvent| {
                    if let ProjectPickerEvent::ValueChange(project, group) = e {
                        value.set(project.clone());
                        heard.set(
                            format!(
                                "Picked:{}:{}",
                                group.clone().unwrap_or_default(),
                                project.clone().unwrap_or_default()
                            )
                            .into(),
                        );
                    }
                })
                .on_add_project(move |e: &ProjectPickerEvent| {
                    if let ProjectPickerEvent::AddProject(group, query) = e {
                        heard.set(
                            format!("Add:{}:{query}", group.clone().unwrap_or_default()).into(),
                        );
                    }
                }),
        )
        .child(text(move || heard.get()))
}

fn places() -> Vec<ProjectPickerGroup> {
    vec![
        ProjectPickerGroup {
            id: "local".into(),
            label: "Local".into(),
            projects: local(),
            ..Default::default()
        },
        ProjectPickerGroup {
            id: "linux-box".into(),
            label: "linux-box".into(),
            unavailable: Some("Offline".into()),
            projects: vec![project("api", "~/srv/api")],
            ..Default::default()
        },
    ]
}

#[component]
fn Groups() -> impl IntoElement {
    picker("projects", vec![], Some(places()), Some("docs"))
}

#[component]
fn OneGroup() -> impl IntoElement {
    picker("one", local(), None, Some("app"))
}

fn name_of(app: &Headless, selector: &str) -> String {
    app.screen()
        .accessibility(Some(selector))
        .unwrap()
        .unwrap()
        .name
}

#[test]
fn project_picker_groups_filter_by_place_and_disable_unavailable_places() {
    let mut app = desktop::<Groups>();
    app.wait_for("id:projects").unwrap();
    assert_eq!(name_of(&app, "id:projects"), "Project: docs · Local");
    app.press("id:projects").unwrap();
    app.wait_for("label:Search projects").unwrap();
    // The unavailable place's rows are disabled, its heading says why.
    assert!(
        !app.screen()
            .enabled("role:option[Add project on linux-box]")
            .unwrap()
    );
    app.type_text("label:Search projects", "linux-box").unwrap();
    app.settle();
    assert_eq!(app.screen().count("text:Local").unwrap(), 0);
    assert_eq!(app.screen().count("text:linux-box · Offline").unwrap(), 1);
    assert_eq!(app.screen().count("text:docs").unwrap(), 0);
    assert!(!app.screen().enabled("role:option >> nth=0").unwrap());
    app.clear("label:Search projects").unwrap();
    app.type_text("label:Search projects", "docs").unwrap();
    app.settle();
    assert_eq!(app.screen().count("text:linux-box · Offline").unwrap(), 0);
    app.press("role:option >> text:docs").unwrap();
    app.wait_for("Picked:local:docs").unwrap();
    assert_eq!(name_of(&app, "id:projects"), "Project: docs · Local");
    // None, of a place: the trigger names the place.
    app.press("id:projects").unwrap();
    app.press("role:option[No project on Local]").unwrap();
    app.wait_for("Picked:local:").unwrap();
    assert_eq!(name_of(&app, "id:projects"), "Project: No project · Local");
    app.press("id:projects").unwrap();
    app.press("role:option[Add project on Local]").unwrap();
    app.wait_for("Add:local:").unwrap();
}

#[test]
fn project_picker_one_place_is_a_flat_list_its_add_row_apart() {
    let mut app = desktop::<OneGroup>();
    app.wait_for("id:one").unwrap();
    assert_eq!(name_of(&app, "id:one"), "Project: app");
    app.press("id:one").unwrap();
    app.wait_for("label:Search projects").unwrap();
    assert_eq!(app.screen().count("role:option[No project]").unwrap(), 1);
    assert_eq!(app.screen().count("role:button[Add project…]").unwrap(), 1);
    // The chosen one checked, its name a step bolder than another's.
    let chosen = "role:option[app ~/code/app]";
    assert_eq!(
        app.screen().accessibility_state(chosen).unwrap().checked,
        Some(nsh_core::Checked::True)
    );
    let bold = app
        .screen()
        .span_style(&format!("{chosen} >> text:app >> nth=0"))
        .unwrap();
    let plain = app
        .screen()
        .span_style("role:option[docs ~/code/docs] >> text:docs >> nth=0")
        .unwrap();
    assert!(bold.font_weight > plain.font_weight);
    // Typed at once: the field has the focus.
    for key in ["d", "o", "c", "s"] {
        app.press_key(key).unwrap();
    }
    app.settle();
    assert_eq!(
        app.screen().input_text("label:Search projects").unwrap(),
        Some("docs")
    );
    assert_eq!(app.screen().count("role:option[No project]").unwrap(), 0);
    app.press_key("enter").unwrap();
    app.wait_for("Picked::docs").unwrap();
    app.settle();
    assert_eq!(name_of(&app, "id:one"), "Project: docs");
    assert_eq!(app.screen().count("label:Search projects").unwrap(), 0);
    // Escape closes it.
    app.press("id:one").unwrap();
    app.wait_for("label:Search projects").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("label:Search projects", std::time::Duration::from_secs(5))
        .unwrap();
}

/// Searched by the app: 20 a page, the next as the list's end shows.
#[component]
fn Remote() -> impl IntoElement {
    let all: Vec<AppProject> = (1..=60)
        .map(|i| project(&format!("project-{i}"), &format!("~/code/project-{i}")))
        .collect();
    let query = signal(SharedString::default());
    let pages = signal(1usize);
    let loads = signal(0usize);
    let value = signal(None::<SharedString>);
    let added = signal(SharedString::default());
    let all2 = all.clone();
    let shown = computed(move || {
        let q = query.get().to_lowercase();
        all2.iter()
            .filter(|p| p.id.contains(q.as_str()))
            .take(20 * pages.get())
            .cloned()
            .collect::<Vec<_>>()
    });
    view()
        .p_4()
        .child(
            components::project_picker()
                .test_id("remote")
                .projects(move || shown.get())
                .value(move || value.get())
                .selected(move || {
                    let v = value.get()?;
                    all.iter().find(|p| p.id == v).cloned()
                })
                .remote(true)
                .more(move || shown.with(|s| s.len() == 20 * pages.get_untracked()))
                .addable(true)
                .on_query_change(move |q: &SharedString| {
                    pages.set(1);
                    query.set(q.clone());
                })
                .on_load_more(move || {
                    loads.set(loads.get_untracked() + 1);
                    pages.set(pages.get_untracked() + 1);
                })
                .on_value_change(move |e: &ProjectPickerEvent| {
                    if let ProjectPickerEvent::ValueChange(p, _) = e {
                        value.set(p.clone());
                    }
                })
                .on_add_project(move |e: &ProjectPickerEvent| {
                    if let ProjectPickerEvent::AddProject(_, q) = e {
                        added.set(format!("Add:{q}").into());
                    }
                }),
        )
        .child(text(move || {
            SharedString::from(format!("Rows: {}", shown.with(Vec::len)))
        }))
        .child(text(move || {
            SharedString::from(format!("Loads: {}", loads.get()))
        }))
        .child(text(move || added.get()))
}

#[test]
fn project_picker_searched_by_the_app_loads_the_next_page_at_the_end() {
    let mut app = desktop::<Remote>();
    app.wait_for("id:remote").unwrap();
    app.press("id:remote").unwrap();
    app.wait_for("label:Search projects").unwrap();
    app.settle();
    assert!(app.screen().shows("Rows: 20"));
    assert!(app.screen().shows("Loads: 0"));
    app.scroll("role:listbox", Points(2000.0)).unwrap();
    app.wait_for("Rows: 40").unwrap();
    assert!(app.screen().shows("Loads: 1"));
    app.press("role:option[project-12 ~/code/project-12]")
        .unwrap();
    app.settle();
    assert_eq!(name_of(&app, "id:remote"), "Project: project-12");
    // The app's results as they are: no "No project" while searched.
    app.press("id:remote").unwrap();
    app.type_text("label:Search projects", "project-4").unwrap();
    app.wait_for("Rows: 11").unwrap();
    app.settle();
    assert_eq!(app.screen().count("role:option[No project]").unwrap(), 0);
    assert_eq!(app.screen().count("text:No projects found").unwrap(), 0);
    assert_eq!(
        app.screen()
            .count("role:option[project-47 ~/code/project-47]")
            .unwrap(),
        1
    );
    app.type_text("label:Search projects", "x").unwrap();
    app.wait_for("text:No projects found").unwrap();
    app.press("role:button[Add project…]").unwrap();
    app.wait_for("Add:project-4x").unwrap();
    // The picked one stays named while the results do not have it.
    assert_eq!(name_of(&app, "id:remote"), "Project: project-12");
}

/// Opened by the app; a detail at a row's end; no "No project".
#[component]
fn Details() -> impl IntoElement {
    let open = signal(false);
    let value = signal(None::<SharedString>);
    let mut app = project("app", "~/code/app");
    app.detail = Some("main · 2h".into());
    let mut docs = project("docs", "~/code/docs");
    docs.detail = Some("A long project detail that must stay within its row".into());
    view()
        .p_4()
        .w(px(600.0))
        .child(
            components::project_picker()
                .test_id("controlled")
                .projects(vec![app, docs])
                .none(false)
                .variant(ProjectPickerVariant::Outline)
                .labels(agentui::components::ProjectPickerLabels {
                    none: "Choose a project".into(),
                    ..Default::default()
                })
                .open(move || Some(open.get()))
                .on_open_change(move |o: &bool| open.set(*o))
                .value(move || value.get())
                .on_value_change(move |e: &ProjectPickerEvent| {
                    if let ProjectPickerEvent::ValueChange(p, _) = e {
                        value.set(p.clone());
                    }
                }),
        )
        .child(
            nsh_base::button()
                .accessibility_label(Some(SharedString::from("Open from the app")))
                .on_press(move || open.set(true))
                .child("Open from the app"),
        )
        .child(text(move || {
            SharedString::from(if open.get() {
                "Picker open"
            } else {
                "Picker closed"
            })
        }))
}

#[test]
fn project_picker_opened_by_the_app_shows_details_at_the_rows_end() {
    let mut app = desktop::<Details>();
    app.wait_for("id:controlled").unwrap();
    assert_eq!(name_of(&app, "id:controlled"), "Project: Choose a project");
    app.press("role:button[Open from the app]").unwrap();
    app.wait_for("label:Search projects").unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 2);
    let row = app
        .screen()
        .layout("role:option[app ~/code/app main · 2h]")
        .unwrap()
        .unwrap()
        .bounds;
    let detail = app
        .screen()
        .layout("id:project-detail:app")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(detail.origin.x.0 > row.origin.x.0 + row.size.width.0 / 2.0);
    let long = app
        .screen()
        .layout("id:project-detail:docs")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(long.size.width.0 < row.size.width.0 * 0.4);
    assert!(long.size.height.0 < 24.0);
    // As wide as the field, at least 18rem.
    assert!(
        app.screen()
            .layout("role:listbox")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0
            > 280.0
    );
    for key in ["d", "o", "c", "s"] {
        app.press_key(key).unwrap();
    }
    app.press("role:option").unwrap();
    app.wait_for("Picker closed").unwrap();
    assert_eq!(name_of(&app, "id:controlled"), "Project: docs");
    app.press("id:controlled").unwrap();
    app.wait_for("Picker open").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("Picker closed").unwrap();
}

#[component]
fn Context() -> impl IntoElement {
    let started = signal(false);
    let more = signal(true);
    view()
        .p_4()
        .w(px(500.0))
        .child(
            components::composer_context()
                .test_id("context")
                .started(started)
                .more(more)
                .project(Some(project("app", "~/code/app")))
                .picker(|_: &components::PickerAt| {
                    components::project_picker()
                        .test_id("picker")
                        .projects(local())
                        .value(Some(SharedString::from("app")))
                })
                .child(
                    components::composer_context_button()
                        .test_id("machine")
                        .child("linux-box"),
                ),
        )
        .child(
            nsh_base::button()
                .test_id("start")
                .on_press(move || started.set(true))
                .child("Start"),
        )
        .child(
            nsh_base::button()
                .test_id("less")
                .on_press(move || more.set(false))
                .child("Less"),
        )
}

#[test]
fn composer_context_picks_then_shows_the_project_and_goes_without_more() {
    let mut app = desktop::<Context>();
    app.wait_for("id:picker").unwrap();
    assert!(app.screen().shows("linux-box"));
    let picker = app.screen().layout("id:picker").unwrap().unwrap().bounds;
    // A context pill: 28pt tall.
    assert_eq!(picker.size.height.0, 28.0);
    app.press("id:start").unwrap();
    app.wait_for_gone("id:picker", std::time::Duration::from_secs(5))
        .unwrap();
    // Started: its project shown, named with its directory, a stop of the keyboard.
    assert_eq!(app.screen().count("role:text[app, ~/code/app]").unwrap(), 1);
    app.hover("role:text[app, ~/code/app]").unwrap();
    app.wait_for("text:~/code/app").unwrap();
    app.press("id:less").unwrap();
    app.wait_for_gone("id:machine", std::time::Duration::from_secs(5))
        .unwrap();
}

// AgentApp (crate::components::agent_app, written by hand): the gallery's
// shell pages keep the TSX library's AgentApp (its own API: `testID`,
// `titlebarContent`, `systemInsets`); these are their assertions on
// agentui's.

use agentui::components::RailMode;

fn shell_page(panel_open: Signal<bool>) -> impl IntoElement {
    let opened = signal(SharedString::from("Sidebar none"));
    view().size_full().child(
        components::agent_app()
            .on_open_change(move |o: &bool| opened.set(format!("Sidebar {o}").into()))
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar()
                    .variant(ui::SidebarVariant::Inset)
                    .child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_panels()
                    .title("Files")
                    .open(panel_open)
                    .on_open_change(move |o: &bool| panel_open.set(*o))
                    .panel(|_: &components::PanelAt| view().test_id("files").child("main.rs"))
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Fix the slow deploy")))
                            .project(Some(project("app", "~/code/app")))
                            .actions(|_: &components::ActionsPlace| {
                                components::agent_app_panel_trigger()
                            }),
                    )
                    .child(view().test_id("thread").flex_1())
                    .child(text(move || opened.get())),
            ),
    )
}

#[component]
fn AppShell() -> impl IntoElement {
    shell_page(signal(false))
}

fn desktop_at<C: Component<Props = ()>>(width: f32, height: f32) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(width), px(height));
    let mut app = Headless::start(config).expect("the engine starts");
    app.settle();
    app
}

fn bounds_of(app: &Headless, selector: &str) -> Bounds<Points> {
    app.screen().layout(selector).unwrap().unwrap().bounds
}

#[test]
fn agent_app_has_the_sidebar_beside_the_main_area_then_folds_it() {
    let mut app = desktop_at::<AppShell>(1280.0, 800.0);
    app.wait_for("id:thread").unwrap();
    // Beside: 240pt wide, the main area after it.
    let main = bounds_of(&app, "id:agent-app-main");
    assert!(
        (main.origin.x.0 - 240.0).abs() <= 9.0,
        "main at {}",
        main.origin.x.0
    );
    // The header: the sidebar's button, where the reader is, the page's heading.
    assert_eq!(
        app.screen().count("role:button[Toggle Sidebar]").unwrap(),
        1
    );
    assert_eq!(
        app.screen()
            .count("role:header[Fix the slow deploy]")
            .unwrap(),
        1
    );
    assert!(app.screen().shows("app"));
    // Narrower than the main area's 600 beside the sidebar's 208: folded, a
    // rail with the sidebar's button, the main area past it.
    let mut app = desktop_at::<AppShell>(800.0, 800.0);
    app.wait_for("id:agent-app-rail").unwrap();
    let main = bounds_of(&app, "id:agent-app-main");
    assert!(
        main.origin.x.0 >= 48.0 && main.origin.x.0 < 64.0,
        "main at {}",
        main.origin.x.0
    );
    assert!(app.screen().layout("id:nav").unwrap().is_none());
    // The rail's button opens the sidebar as a sheet.
    app.press("id:agent-app-rail >> role:button[Toggle Sidebar]")
        .unwrap();
    app.wait_for("id:nav").unwrap();
}

#[component]
fn ShellWithPanel() -> impl IntoElement {
    shell_page(signal(false))
}

#[test]
fn agent_app_panels_open_beside_folding_the_sidebar_and_as_a_sheet_when_narrow() {
    let mut app = desktop_at::<ShellWithPanel>(1280.0, 800.0);
    app.wait_for("id:thread").unwrap();
    // The dock keeps its state between openings. Its accessible name
    // belongs to the presented panel only.
    let named_panel = |app: &Headless| {
        let mut nodes = vec![app.screen().accessibility(None).unwrap().unwrap()];
        while let Some(node) = nodes.pop() {
            if node.role.is_none() && node.label.as_deref() == Some("Files") {
                return true;
            }
            nodes.extend(node.children);
        }
        false
    };
    assert!(!named_panel(&app));
    // Screen::accessibility lists retained descendants even when native
    // accessibility hides the entire subtree. Inspect the mounted flag too.
    let hidden = std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::new()));
    let seen = hidden.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewProps { id, props } = item {
                seen.lock().unwrap().insert(*id, props.accessibility.hidden);
            }
        }
    });
    let trigger = bounds_of(&app, "role:button[Files]");
    let image = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| {
            let o = n.bounds.origin;
            n.kind == nsh_core::ViewKind::Image
                && o.x >= trigger.origin.x
                && o.x < trigger.origin.x + trigger.size.width
                && o.y >= trigger.origin.y
                && o.y < trigger.origin.y + trigger.size.height
        })
        .expect("panel trigger icon");
    assert_eq!(image.bounds.size.width, px(16.0));
    assert_eq!(image.bounds.size.height, px(16.0));
    // agentui's `aria-expanded={open}`, `aria-controls` naming the panel while open.
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[Files]")
            .unwrap()
            .expanded,
        Some(false)
    );
    assert_eq!(
        app.screen()
            .accessibility_controls("role:button[Files]")
            .unwrap(),
        None
    );
    app.press("role:button[Files]").unwrap();
    app.wait_for("id:files").unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[Files]")
            .unwrap()
            .expanded,
        Some(true)
    );
    assert_eq!(
        app.screen()
            .accessibility_controls("role:button[Files]")
            .unwrap(),
        Some(app.screen().id("id:agent-app-panel-content").unwrap())
    );
    assert!(named_panel(&app));
    let dock = app.screen().id("id:agent-app-panel").unwrap();
    assert!(!hidden.lock().unwrap().get(&dock).copied().unwrap_or(false));
    // Beside the main area, the sidebar closed for it.
    app.wait_for("Sidebar false").unwrap();
    let panel = bounds_of(&app, "id:agent-app-panel");
    assert!(panel.size.width.0 >= 280.0);
    assert!(panel.origin.x.0 + panel.size.width.0 <= 1280.0 + 0.5);
    assert_eq!(app.screen().count("role:header[Files]").unwrap(), 1);
    // Its close button: closed, the sidebar opens again.
    app.press("role:button[Close]").unwrap();
    app.wait_for("Sidebar true").unwrap();
    assert!(app.screen().layout("id:files").unwrap().is_none());
    app.settle();
    assert!(!named_panel(&app));
    assert_eq!(hidden.lock().unwrap().get(&dock), Some(&true));
    // Narrow: no room beside, a sheet over the page.
    let mut app = desktop_at::<ShellWithPanel>(860.0, 800.0);
    app.wait_for("id:thread").unwrap();
    app.press("role:button[Files]").unwrap();
    app.wait_for("id:files").unwrap();
    assert!(app.screen().layout("id:agent-app-panel").unwrap().is_none());
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:files", std::time::Duration::from_secs(5))
        .unwrap();
}

fn desktop_motion<C: Component<Props = ()>>(reduce: bool) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.reduce_motion = reduce;
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    config.viewport = Size::new(px(1280.0), px(800.0));
    Headless::start(config).expect("the engine starts")
}

#[test]
fn a_panel_beside_moves_as_it_opens_and_closes_unless_motion_is_reduced() {
    // nsh's layout animation of the commit moves the frames natively, which a
    // headless run draws at once (crate::shell::motion's tests hold its curve):
    // here, the panel lands at the same width and goes the same way with
    // motion as without, its content gone once it has narrowed.
    let mut widths = Vec::new();
    for reduce in [false, true] {
        let mut app = desktop_motion::<ShellWithPanel>(reduce);
        app.wait_for("id:thread").unwrap();
        app.press("role:button[Files]").unwrap();
        app.wait_for("id:files").unwrap();
        app.run_for(std::time::Duration::from_millis(50)).unwrap();
        widths.push(bounds_of(&app, "id:agent-app-panel").size.width.0);
        app.press("role:button[Close]").unwrap();
        app.run_for(std::time::Duration::from_millis(250)).unwrap();
        assert_eq!(app.screen().count("id:files").unwrap(), 0);
        assert_eq!(app.screen().count("id:agent-app-panel").unwrap(), 0);
    }
    assert!(widths[0] >= 280.0, "{widths:?}");
    assert_eq!(widths[0], widths[1]);
}

#[test]
fn a_reopened_beside_panel_is_laid_out_synchronously_without_waiting_for_a_frame() {
    let mut app = desktop_motion::<ShellWithPanel>(false);
    app.wait_for("id:thread").unwrap();
    // Open while closed (manual clock: no animation frame advances).
    app.press("role:button[Files]").unwrap();
    let opened = bounds_of(&app, "id:agent-app-panel").size.width.0;
    assert!(
        opened >= 280.0,
        "expected full panel width on open, got {opened}"
    );
    assert_eq!(app.screen().count("id:files").unwrap(), 1);
    // Close then reopen immediately (mid-close, before the 200ms timer fires).
    app.press("role:button[Close]").unwrap();
    app.press("role:button[Files]").unwrap();
    let reopened_fast = bounds_of(&app, "id:agent-app-panel").size.width.0;
    assert!(
        reopened_fast >= 280.0,
        "expected full panel width on immediate reopen, got {reopened_fast}"
    );
    assert_eq!(app.screen().count("id:files").unwrap(), 1);
    // Advancing past the old close duration must NOT hide the reopened panel.
    app.run_for(std::time::Duration::from_millis(250)).unwrap();
    assert_eq!(app.screen().count("id:files").unwrap(), 1);
    assert!(bounds_of(&app, "id:agent-app-panel").size.width.0 >= 280.0);
    // Close completely, then reopen synchronously without advancing any frame.
    app.press("role:button[Close]").unwrap();
    app.run_for(std::time::Duration::from_millis(250)).unwrap();
    assert_eq!(app.screen().count("id:files").unwrap(), 0);
    app.press("role:button[Files]").unwrap();
    let reopened_after_close = bounds_of(&app, "id:agent-app-panel").size.width.0;
    assert!(
        reopened_after_close >= 280.0,
        "expected full panel width after full close, got {reopened_after_close}"
    );
    assert_eq!(app.screen().count("id:files").unwrap(), 1);
}

#[component]
fn CoveredMain() -> impl IntoElement {
    view().size_full().child(
        components::agent_app()
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::cover_page()
                    .test_id("search")
                    .trigger(ui::button().test_id("open-search").child("Search"))
                    .child(view().test_id("search-body").flex_1().child("Results")),
            ),
    )
}

#[test]
fn a_cover_page_opened_in_the_main_area_covers_it_not_the_window() {
    // agentui's `<CoverPageContainer container={main}>` around AgentApp's children.
    let mut app = desktop_at::<CoveredMain>(1280.0, 800.0);
    app.press("id:open-search").unwrap();
    app.wait_for("id:search-body").unwrap();
    app.settle();
    let main = bounds_of(&app, "id:agent-app-main");
    let page = bounds_of(&app, "id:search:content");
    assert!(main.origin.x.0 >= 200.0, "{main:?}");
    assert!(
        (page.origin.x.0 - main.origin.x.0).abs() < 1.0,
        "{page:?} {main:?}"
    );
    assert!(
        (page.size.width.0 - main.size.width.0).abs() < 1.0,
        "{page:?} {main:?}"
    );
}

/// What the main area's CoverPages take as their corners.
#[component]
fn CoverRadius() -> impl IntoElement {
    let cover = use_context::<components::CoverContainer>().expect("in AgentApp's main area");
    text(move || format!("radius {}", cover.radius.get()))
}

fn covered(variant: ui::sidebar::SidebarVariant) -> impl IntoElement {
    view().size_full().child(
        components::agent_app()
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar()
                    .variant(variant)
                    .child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(cover_radius()),
    )
}

#[component]
fn CoveredInset() -> impl IntoElement {
    covered(ui::sidebar::SidebarVariant::Inset)
}

#[component]
fn CoveredPlain() -> impl IntoElement {
    covered(ui::sidebar::SidebarVariant::Sidebar)
}

#[test]
fn a_cover_page_over_an_inset_card_takes_its_corners() {
    // agentui's `useBox` radius: a page over the main area beside an inset
    // sidebar has the card's `rounded-xl`; over a plain main area, none.
    let mut inset = desktop_at::<CoveredInset>(1280.0, 800.0);
    inset.wait_for("text:radius 14").unwrap();
    let mut plain = desktop_at::<CoveredPlain>(1280.0, 800.0);
    plain.wait_for("text:radius 0").unwrap();
}

#[component]
fn PanelWithDialog() -> impl IntoElement {
    let open = signal(false);
    view().size_full().child(
        components::agent_app()
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_panels()
                    .title("Files")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .panel(|_: &components::PanelAt| {
                        ui::dialog()
                            .test_id("rename-dialog")
                            .trigger(nsh_base::button().test_id("rename").child(text("Rename")))
                            .child(
                                ui::dialog_header().child(ui::dialog_title().text("Rename item")),
                            )
                            .child(
                                ui::dialog_footer().child(ui::dialog_close().render(
                                    nsh_base::button().test_id("done").child(text("Done")),
                                )),
                            )
                    })
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Fix the slow deploy")))
                            .actions(|_: &components::ActionsPlace| {
                                components::agent_app_panel_trigger()
                            }),
                    )
                    .child(view().test_id("thread").flex_1()),
            ),
    )
}

#[test]
fn a_panel_becoming_a_sheet_waits_for_a_dialog_over_it_to_close() {
    // agentui's `waiting`: a dialog opened from the panel's content, open as
    // the window narrows and the panel becomes a sheet, is not covered by it;
    // the sheet opens once the dialog closes.
    let mut app = desktop_at::<PanelWithDialog>(1280.0, 800.0);
    app.wait_for("id:thread").unwrap();
    app.press("role:button[Files]").unwrap();
    app.wait_for("id:rename").unwrap();
    app.settle();
    assert_eq!(app.screen().count("id:agent-app-panel").unwrap(), 1);
    app.press("id:rename").unwrap();
    app.wait_for("role:dialog[Rename item]").unwrap();
    app.set_viewport(Size::new(px(700.0), px(800.0))).unwrap();
    app.settle();
    // Narrow: the panel would be a sheet; it waits under the dialog.
    assert_eq!(app.screen().count("role:dialog").unwrap(), 1);
    assert_eq!(app.screen().count("role:dialog[Files]").unwrap(), 0);
    app.press("id:done").unwrap();
    app.wait_for("role:dialog[Files]").unwrap();
}

#[component]
fn TitledPanel() -> impl IntoElement {
    let open = signal(false);
    view().size_full().child(
        components::agent_app()
            .titlebar(true)
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_panels()
                    .title("Files")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .panel(|_: &components::PanelAt| view().test_id("files").child("main.rs"))
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Fix the slow deploy"))),
                    )
                    .child(
                        view().test_id("thread").flex_1().child(
                            nsh_base::button()
                                .test_id("show-files")
                                .on_press(move || open.set(true))
                                .child("Show files"),
                        ),
                    ),
            ),
    )
}

#[test]
fn tab_reaches_the_titlebar_panel_before_the_page() {
    let mut app = desktop_at::<TitledPanel>(1280.0, 800.0);
    app.wait_for("id:show-files").unwrap();
    app.press("id:show-files").unwrap();
    app.wait_for("id:agent-app-titlebar-panel").unwrap();
    app.press_key("tab").unwrap();
    app.wait_for("id:agent-app-skip-link-face").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("shift+tab").unwrap();
    app.wait_for("id:agent-app-skip-link-face").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    app.wait_for_gone(
        "id:agent-app-titlebar-panel",
        std::time::Duration::from_secs(2),
    )
    .unwrap();
}

#[test]
fn under_a_titlebar_a_panel_beside_has_its_bar_in_the_titlebar() {
    // agentui's `titlebarPanelSlot`: the panel's bar in the titlebar's row over
    // it, as wide as it; the header's trigger gives way to the bar's own.
    let mut app = desktop_at::<TitledPanel>(1280.0, 800.0);
    app.wait_for("id:thread").unwrap();
    app.press("id:show-files").unwrap();
    app.wait_for("id:files").unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .count("id:agent-app-titlebar >> role:header[Files]")
            .unwrap(),
        1
    );
    assert_eq!(
        app.screen()
            .count("id:agent-app-panel >> id:agent-app-panel-bar")
            .unwrap(),
        0
    );
    // Its close button: the panel's icon and name, expanded, naming the panel.
    let close = "id:agent-app-titlebar >> role:button[Files]";
    assert_eq!(
        app.screen().accessibility_state(close).unwrap().expanded,
        Some(true)
    );
    let bar = bounds_of(&app, "id:agent-app-titlebar-panel");
    let panel = bounds_of(&app, "id:agent-app-panel");
    assert!(
        (bar.size.width.0 - panel.size.width.0 - 2.0).abs() < 1.0,
        "{bar:?} {panel:?}"
    );
    app.press(close).unwrap();
    app.wait_for_gone("id:files", std::time::Duration::from_secs(5))
        .unwrap();
    assert_eq!(
        app.screen().count("id:agent-app-titlebar-panel").unwrap(),
        0
    );
}

/// A header's and a panel's actions under a titlebar: drawn in the
/// titlebar's row, pressable there (agentui's portal moves them there; a
/// slot would be dropped, as the titlebar is AgentApp's tree).
#[component]
fn TitledActions() -> impl IntoElement {
    let open = signal(false);
    let heard = signal(SharedString::from("none"));
    view().size_full().child(
        components::agent_app()
            .titlebar(true)
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_panels()
                    .title("Files")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .panel(|_: &components::PanelAt| view().test_id("files").child("main.rs"))
                    .actions(move |at: &components::ActionsPlace| {
                        let titlebar = at.titlebar;
                        nsh_base::button()
                            .accessibility_label("Refresh")
                            .on_press(move || heard.set(format!("Refresh {titlebar}").into()))
                            .child("R")
                    })
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Fix the slow deploy")))
                            .actions(move |at: &components::ActionsPlace| {
                                let titlebar = at.titlebar;
                                view()
                                    .flex_row()
                                    .child(
                                        nsh_base::button()
                                            .accessibility_label("Share")
                                            .on_press(move || {
                                                heard.set(format!("Share {titlebar}").into())
                                            })
                                            .child("S"),
                                    )
                                    .child(components::agent_app_panel_trigger())
                            }),
                    )
                    .child(
                        view()
                            .test_id("thread")
                            .flex_1()
                            .child(text(move || heard.get())),
                    ),
            ),
    )
}

#[test]
fn under_a_titlebar_the_header_s_and_the_panel_s_actions_are_in_it() {
    let mut app = desktop_at::<TitledActions>(1280.0, 800.0);
    app.wait_for("id:agent-app-titlebar").unwrap();
    app.settle();
    let share = "id:agent-app-titlebar >> role:button[Share]";
    assert_eq!(app.screen().count(share).unwrap(), 1);
    assert_eq!(
        app.screen()
            .count("id:agent-app-main >> role:button[Share]")
            .unwrap(),
        0
    );
    app.press(share).unwrap();
    app.wait_for("Share true").unwrap();
    // The header's actions hold the panel's trigger: it opens the panel,
    // whose bar goes up into the titlebar with its own actions.
    app.press("id:agent-app-titlebar >> role:button[Files]")
        .unwrap();
    app.wait_for("id:files").unwrap();
    app.settle();
    let refresh = "id:agent-app-titlebar-panel >> role:button[Refresh]";
    assert_eq!(app.screen().count(refresh).unwrap(), 1);
    assert_eq!(
        app.screen()
            .count("id:agent-app-panel >> role:button[Refresh]")
            .unwrap(),
        0
    );
    app.press(refresh).unwrap();
    app.wait_for("Refresh true").unwrap();
}

/// Without a titlebar the same actions are the header's and the bar's own.
#[component]
fn UntitledActions() -> impl IntoElement {
    let heard = signal(SharedString::from("none"));
    view().size_full().child(
        components::agent_app()
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_header()
                    .title(Some(SharedString::from("Fix the slow deploy")))
                    .actions(move |at: &components::ActionsPlace| {
                        let titlebar = at.titlebar;
                        nsh_base::button()
                            .accessibility_label("Share")
                            .on_press(move || heard.set(format!("Share {titlebar}").into()))
                            .child("S")
                    }),
            )
            .child(
                view()
                    .test_id("thread")
                    .flex_1()
                    .child(text(move || heard.get())),
            ),
    )
}

#[test]
fn without_a_titlebar_the_header_s_actions_are_its_own() {
    let mut app = desktop_at::<UntitledActions>(1280.0, 800.0);
    let share = "id:agent-app-header-actions >> role:button[Share]";
    app.wait_for(share).unwrap();
    app.press(share).unwrap();
    app.wait_for("Share false").unwrap();
}

#[component]
fn Titled() -> impl IntoElement {
    let heard = signal(SharedString::from("none"));
    view().size_full().child(
        components::agent_app()
            .titlebar(true)
            .back(Some(agentui::components::AgentAppTitlebarAction {
                disabled: false,
            }))
            .forward(Some(agentui::components::AgentAppTitlebarAction {
                disabled: true,
            }))
            .on_back(move || heard.set("Back".into()))
            .on_open_change(move |o: &bool| heard.set(format!("Open {o}").into()))
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_header()
                    .title(Some(SharedString::from("Fix the slow deploy"))),
            )
            .child(text(move || heard.get())),
    )
}

#[test]
fn agent_app_titlebar_holds_its_buttons_and_the_header() {
    let mut app = desktop_at::<Titled>(1280.0, 800.0);
    app.wait_for("id:agent-app-titlebar").unwrap();
    // The header is the titlebar's: its heading there, none in the main area.
    assert_eq!(
        app.screen()
            .count("id:agent-app-titlebar >> role:header[Fix the slow deploy]")
            .unwrap(),
        1
    );
    assert_eq!(
        app.screen()
            .count("id:agent-app-main >> role:header[Fix the slow deploy]")
            .unwrap(),
        0
    );
    assert!(!app.screen().enabled("role:button[Forward]").unwrap());
    app.press("role:button[Back]").unwrap();
    app.wait_for("Back").unwrap();
    // Its sidebar button toggles the sidebar.
    app.press("id:agent-app-titlebar >> role:button[Toggle Sidebar]")
        .unwrap();
    app.wait_for("Open false").unwrap();
    app.settle();
    let main = bounds_of(&app, "id:agent-app-main");
    assert!(main.origin.x.0 < 40.0, "main at {}", main.origin.x.0);
}

#[component]
fn Railed() -> impl IntoElement {
    let heard = signal(SharedString::from("none"));
    view().size_full().child(
        components::agent_app()
            .rail(move |_: &RailMode| {
                components::agent_app_rail()
                    .label("Areas")
                    .child(
                        components::agent_app_rail_item()
                            .icon(agentui::ui::icon::IconName::BubbleChat)
                            .label("Chat")
                            .current(true)
                            .on_press(move || heard.set("Chat".into())),
                    )
                    .child(
                        components::agent_app_rail_item()
                            .icon(agentui::ui::icon::IconName::Folder01)
                            .label("Archive")
                            .disabled(true)
                            .on_press(move || heard.set("Unexpected".into())),
                    )
                    .child(
                        components::agent_app_rail_item()
                            .icon(agentui::ui::icon::IconName::Folder01)
                            .label("Help")
                            .href(Some("https://example.com".into()))
                            .disabled(true)
                            .on_press(move || heard.set("Unexpected".into())),
                    )
                    .child(
                        components::agent_app_rail_item()
                            .icon(agentui::ui::icon::IconName::Folder01)
                            .label("Files")
                            .on_press(move || heard.set("Files".into())),
                    )
            })
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(view().test_id("thread").child(text(move || heard.get()))),
    )
}

#[test]
fn agent_app_rail_is_a_column_before_the_sidebar() {
    let mut app = desktop_at::<Railed>(1280.0, 800.0);
    app.wait_for("id:agent-app-rail").unwrap();
    let rail = bounds_of(&app, "id:agent-app-rail");
    assert_eq!(rail.origin.x.0, 0.0);
    assert_eq!(rail.size.width.0, 48.0);
    // The sidebar after it, the main area after both.
    assert!(bounds_of(&app, "id:nav").origin.x.0 >= 48.0);
    // agentui's `aria-current="page"` on the area the reader is in: selected
    // (nsh-base's button has no current state).
    let state = |name: &str| {
        app.screen()
            .accessibility_state(&format!("id:agent-app-rail >> role:button[{name}]"))
            .unwrap()
    };
    assert!(state("Chat").selected);
    assert!(!app.screen().enabled("role:button[Archive]").unwrap());
    assert!(!state("Files").selected);
    assert!(!app.screen().enabled("role:link[Help]").unwrap());
    let _ = app.press("role:link[Help]");
    let _ = app.press("role:button[Archive]");
    assert!(!app.screen().shows("Unexpected"));
    app.press("role:button[Files]").unwrap();
    app.wait_for("Files").unwrap();
    // Its name in a hint while the pointer rests on it.
    app.hover("role:button[Chat]").unwrap();
    app.wait_for("text:Chat").unwrap();
}

#[component]
fn PhoneRail() -> impl IntoElement {
    let fired = signal(false);
    let item = |label: &'static str, icon: agentui::ui::icon::IconName| {
        components::agent_app_rail_item().icon(icon).label(label)
    };
    view().size_full().child(
        components::agent_app()
            .rail(move |_: &RailMode| {
                components::agent_app_rail()
                    .label("Areas")
                    .child(item("Chat", agentui::ui::icon::IconName::BubbleChat))
                    .child(
                        item("Files", agentui::ui::icon::IconName::Folder01)
                            .disabled(true)
                            .on_press(move || fired.set(true)),
                    )
                    .child(
                        item("Help", agentui::ui::icon::IconName::Folder01)
                            .href(Some("https://example.com".into()))
                            .disabled(true)
                            .on_press(move || fired.set(true)),
                    )
            })
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar()
                    .child(view().test_id("nav").h_8().child("Projects"))
                    .child(components::agent_app_rail_menu())
                    .child(text(
                        move || if fired.get() { "Unexpected" } else { "Idle" },
                    ))
            })
            .child(components::agent_app_header().title(Some(SharedString::from("Chat")))),
    )
}

#[test]
fn on_a_phone_the_rail_is_a_bar_of_named_areas_in_the_sidebar() {
    let mut app = start::<PhoneRail>();
    app.wait_for("id:agent-app-header").unwrap();
    // No column on a phone.
    assert!(app.screen().layout("id:agent-app-rail").unwrap().is_none());
    app.press("role:button[Toggle Sidebar]").unwrap();
    app.wait_for("id:agent-app-rail-menu").unwrap();
    app.settle();
    // Room for both names: shown under their icons.
    assert!(app.screen().shows("Files"));
    let bar = bounds_of(&app, "id:agent-app-rail-menu");
    let chat = bounds_of(&app, "id:agent-app-rail-menu >> role:button[Chat]");
    assert!(chat.size.height.0 >= 48.0);
    assert!(chat.size.width.0 < bar.size.width.0);
    for target in ["role:button[Files]", "role:link[Help]"] {
        assert!(!app.screen().enabled(target).unwrap());
        let _ = app.press(target);
    }
    assert!(app.screen().shows("Idle"));
}

// AgentAppSidebar (crate::components::agent_app_sidebar, written by hand):
// the gallery's sidebar pages keep the TSX library's (its own API: test
// ids per row, JSX icons); these are their assertions on agentui's.

use agentui::components::{
    AgentAppSidebarEvent, AgentAppSidebarGroupBy, AgentAppSidebarLayout, AppConversation,
    AppCurrent, AppSidebarGroup, AppSidebarProject, AppTarget, ConversationStatus,
};

fn conversation(id: &str, title: &str, status: Option<ConversationStatus>) -> AppConversation {
    AppConversation {
        id: SharedString::from(id.to_string()),
        title: SharedString::from(title.to_string()),
        status,
        ..Default::default()
    }
}

fn sidebar_project(id: &str, conversations: Vec<AppConversation>) -> AppSidebarProject {
    AppSidebarProject {
        id: SharedString::from(id.to_string()),
        path: SharedString::from(format!("~/code/{id}")),
        conversations,
        ..Default::default()
    }
}

fn tree_projects() -> Vec<AppSidebarProject> {
    let mut parent = conversation(
        "parent",
        "Review the parser",
        Some(ConversationStatus::Running),
    );
    parent.children = vec![
        conversation(
            "second",
            "Second opinion",
            Some(ConversationStatus::Waiting),
        ),
        conversation("check", "Check the config", None),
    ];
    vec![
        sidebar_project(
            "app",
            vec![
                parent,
                conversation("retry", "Fix retry test", None),
                conversation("notes", "Read notes", Some(ConversationStatus::Error)),
            ],
        ),
        sidebar_project("docs", vec![]),
    ]
}

/// The events heard, as text the test waits for.
fn heard_of(e: &AgentAppSidebarEvent) -> String {
    match e {
        AgentAppSidebarEvent::Select(t) => format!(
            "Went {}",
            t.conversation
                .clone()
                .or(t.project.clone())
                .or(t.group.clone())
                .unwrap_or_else(|| "loose".into())
        ),
        AgentAppSidebarEvent::NewConversation(p) => {
            format!("New in {}", p.clone().unwrap_or_else(|| "none".into()))
        }
        AgentAppSidebarEvent::Search => "Searched".into(),
        AgentAppSidebarEvent::AddProject(g) => {
            format!("Add in {}", g.clone().unwrap_or_else(|| "none".into()))
        }
        AgentAppSidebarEvent::GroupByChange(g) => format!("Grouped {g:?}"),
        AgentAppSidebarEvent::ProjectOpenChange(p, o) => format!("Project {p} {o}"),
    }
}

fn sidebar_page(
    sidebar: impl Fn() -> agentui::components::AgentAppSidebarElement + 'static,
    current: Signal<Option<AppCurrent>>,
) -> impl IntoElement {
    let heard = signal(SharedString::from("Ready"));
    view().size_full().child(
        components::agent_app()
            .sidebar(move |_: &components::SidebarAt| {
                sidebar()
                    .current(move || current.get())
                    .on_select(move |t: &AppTarget| {
                        heard.set(heard_of(&AgentAppSidebarEvent::Select(t.clone())).into())
                    })
                    .on_new_conversation(move |p: &Option<SharedString>| {
                        heard
                            .set(heard_of(&AgentAppSidebarEvent::NewConversation(p.clone())).into())
                    })
                    .on_search(move || heard.set(heard_of(&AgentAppSidebarEvent::Search).into()))
                    .on_add_project(move |g: &Option<SharedString>| {
                        heard.set(heard_of(&AgentAppSidebarEvent::AddProject(g.clone())).into())
                    })
                    .on_group_by_change(move |g: &AgentAppSidebarGroupBy| {
                        heard.set(heard_of(&AgentAppSidebarEvent::GroupByChange(*g)).into())
                    })
                    .on_project_open_change(move |e: &AgentAppSidebarEvent| {
                        heard.set(heard_of(e).into())
                    })
            })
            .child(
                view()
                    .test_id("thread")
                    .child(components::agent_app_header())
                    .child(text(move || heard.get()))
                    .child(
                        nsh_base::button()
                            .test_id("to-check")
                            .on_press(move || {
                                current.set(Some(AppCurrent {
                                    conversation: Some("check".into()),
                                    ..Default::default()
                                }))
                            })
                            .child("To check"),
                    ),
            ),
    )
}

#[component]
fn TreeSidebar() -> impl IntoElement {
    sidebar_page(
        move || {
            components::agent_app_sidebar()
                .layout(AgentAppSidebarLayout::Tree)
                .projects(Some(tree_projects().into()))
                .new_conversations(true)
                .searchable(true)
        },
        signal(None),
    )
}

#[test]
fn agent_app_sidebar_tree_folds_projects_and_their_conversations() {
    let mut app = desktop_at::<TreeSidebar>(1280.0, 800.0);
    app.wait_for("Fix retry test").unwrap();
    let screen = app.screen();
    // Open, a project keeps its count; its conversations under it, the parent's own too.
    assert_eq!(screen.count("role:button[app]").unwrap(), 1);
    assert_eq!(
        screen
            .accessibility_state("role:button[app]")
            .unwrap()
            .expanded,
        Some(true)
    );
    assert!(screen.shows("Second opinion"));
    assert!(screen.shows("No conversations yet"));
    assert_eq!(screen.count("role:image[Needs you]").unwrap(), 1);
    // The parent folds its own: "+2" after its title, its mark the most pressing of them.
    app.press("role:button[Hide 2 conversations under Review the parser]")
        .unwrap();
    app.wait_for_gone("Second opinion", std::time::Duration::from_secs(5))
        .unwrap();
    assert!(app.screen().shows("+2"));
    assert_eq!(
        app.screen()
            .count("role:button[Review the parser, 2 conversations Needs you]")
            .unwrap(),
        1
    );
    // A conversation goes to its page.
    app.press("role:button[Fix retry test]").unwrap();
    app.wait_for("Went retry").unwrap();
    // Closed, a project shows its most pressing status in its count's place.
    app.press("role:button[app]").unwrap();
    app.wait_for("Project app false").unwrap();
    app.wait_for_gone("Fix retry test", std::time::Duration::from_secs(5))
        .unwrap();
    assert_eq!(app.screen().count("role:button[app Needs you]").unwrap(), 1);
    // A project's own new conversation; the top's, in no project here.
    app.press("role:button[New conversation in docs]").unwrap();
    app.wait_for("New in docs").unwrap();
    app.press("role:button[New conversation]").unwrap();
    app.wait_for("New in none").unwrap();
    // Search, by its row and by ⌘K.
    app.press("role:button[Search]").unwrap();
    app.wait_for("Searched").unwrap();
    app.press("role:button[Fix retry test]").ok();
    app.press_key("meta+k").unwrap();
    app.wait_for("Searched").unwrap();
}

fn sidebar_with_actions() -> components::AgentAppSidebarElement {
    components::agent_app_sidebar()
        .layout(AgentAppSidebarLayout::Tree)
        .projects(Some(tree_projects().into()))
        .conversation_menu(|c: &AppConversation| {
            ui::dropdown_menu_item().child(format!("Rename {}", c.title))
        })
}

#[component]
fn MenuSidebar() -> impl IntoElement {
    sidebar_page(sidebar_with_actions, signal(None))
}

#[component]
fn TouchMenuSidebar() -> impl IntoElement {
    ui::sidebar_provider().child(sidebar_with_actions().collapsible(SidebarCollapsible::None))
}

#[test]
fn holding_a_sidebar_row_on_touch_leaves_its_menu_closed() {
    let root =
        nsh_testing::windowed_root::<TouchMenuSidebar>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Phone;
    config.environment.os = nsh_core::platform::Os::Ios;
    config.viewport = Size::new(px(390.0), px(844.0));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("role:button[Fix retry test]").unwrap();
    app.long_press("role:button[Fix retry test]").unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .count("role:menuitem[Rename Fix retry test]")
            .unwrap(),
        0
    );
    app.press("role:button[More for Fix retry test]").unwrap();
    app.wait_for("role:menuitem[Rename Fix retry test]")
        .unwrap();
}

#[test]
fn a_row_s_secondary_click_opens_its_menu_as_its_button_does() {
    // agentui's RowMenu: the row's `contextmenu` opens the menu of its "…" button.
    let mut app = desktop_at::<MenuSidebar>(1280.0, 800.0);
    app.wait_for("Fix retry test").unwrap();
    app.right_click("role:button[Fix retry test]").unwrap();
    app.wait_for("role:menuitem[Rename Fix retry test]")
        .unwrap();
    let secondary = bounds_of(&app, "role:menuitem[Rename Fix retry test]");
    app.press_key("escape").unwrap();
    app.wait_for_gone(
        "role:menuitem[Rename Fix retry test]",
        std::time::Duration::from_secs(5),
    )
    .unwrap();
    // Its button opens it too.
    app.press("role:button[More for Fix retry test]").unwrap();
    app.wait_for("role:menuitem[Rename Fix retry test]")
        .unwrap();
    let button = bounds_of(&app, "role:menuitem[Rename Fix retry test]");
    assert_eq!(secondary.origin, button.origin);
}

#[component]
fn ArrivingSidebar() -> impl IntoElement {
    sidebar_page(
        move || {
            components::agent_app_sidebar()
                .layout(AgentAppSidebarLayout::Tree)
                .projects(Some(tree_projects().into()))
        },
        signal(None),
    )
}

#[test]
fn agent_app_sidebar_opens_what_holds_where_the_reader_arrives() {
    let mut app = desktop_at::<ArrivingSidebar>(1280.0, 800.0);
    app.wait_for("Fix retry test").unwrap();
    app.press("role:button[Hide 2 conversations under Review the parser]")
        .unwrap();
    app.press("role:button[app]").unwrap();
    app.wait_for_gone("Fix retry test", std::time::Duration::from_secs(5))
        .unwrap();
    // Arriving at a grandchild opens its project and its parent.
    app.press("id:to-check").unwrap();
    app.wait_for("Check the config").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[app]")
            .unwrap()
            .expanded,
        Some(true)
    );
    assert!(app.screen().shows("Second opinion"));
    // agentui's `aria-current="page"` on the row of where the reader is:
    // selected (nsh-base's button has no current state), that row only.
    app.settle();
    assert!(
        app.screen()
            .accessibility_state("role:button[Check the config]")
            .unwrap()
            .selected
    );
    assert!(
        !app.screen()
            .accessibility_state("role:button[Fix retry test]")
            .unwrap()
            .selected
    );
}

#[component]
fn ListSidebar() -> impl IntoElement {
    let loose: Vec<AppConversation> = (0..7)
        .map(|i| conversation(&format!("loose{i}"), &format!("Loose example {i}"), None))
        .collect();
    sidebar_page(
        move || {
            components::agent_app_sidebar()
                .projects(Some(tree_projects().into()))
                .conversations(Some(loose.clone().into()))
                .addable(true)
        },
        signal(Some(AppCurrent {
            project: Some("docs".into()),
            ..Default::default()
        })),
    )
}

#[test]
fn agent_app_sidebar_list_links_projects_then_the_latest_conversations() {
    let mut app = desktop_at::<ListSidebar>(1280.0, 800.0);
    app.wait_for("Loose example 0").unwrap();
    let screen = app.screen();
    // Projects are rows to their pages, with their status (or count) at the end.
    assert_eq!(screen.count("role:button[app Needs you]").unwrap(), 1);
    assert!(!screen.shows("Fix retry test"));
    assert_eq!(screen.count("role:header[Projects]").unwrap(), 1);
    assert_eq!(screen.count("role:header[Conversations]").unwrap(), 1);
    // The first five of the loose ones, then "Show all".
    assert!(screen.shows("Loose example 4"));
    assert!(!screen.shows("Loose example 5"));
    let docs = bounds_of(&app, "role:button[docs]");
    let loose = bounds_of(&app, "role:button[Loose example 0]");
    assert!(docs.origin.y.0 < loose.origin.y.0);
    app.press("role:button[Show all (7)]").unwrap();
    app.wait_for("Went loose").unwrap();
    app.press("role:button[docs]").unwrap();
    app.wait_for("Went docs").unwrap();
    app.press("role:button[Add project]").unwrap();
    app.wait_for("Add in none").unwrap();
}

#[component]
fn GroupedSidebar() -> impl IntoElement {
    let groups = vec![
        AppSidebarGroup {
            id: "local".into(),
            label: "Local".into(),
            projects: tree_projects(),
            ..Default::default()
        },
        AppSidebarGroup {
            id: "linux-box".into(),
            label: "linux-box".into(),
            projects: vec![sidebar_project("api", vec![])],
            conversations: vec![conversation("unassigned", "Unassigned example", None)],
            ..Default::default()
        },
        AppSidebarGroup {
            id: "off".into(),
            label: "Offline place".into(),
            unavailable: Some("Offline".into()),
            projects: vec![sidebar_project("archive", vec![])],
            ..Default::default()
        },
    ];
    sidebar_page(
        move || {
            components::agent_app_sidebar()
                .layout(AgentAppSidebarLayout::Tree)
                .groups(Some(groups.clone().into()))
                .default_group_by(AgentAppSidebarGroupBy::Group)
                .new_conversations(true)
                .addable(true)
        },
        signal(None),
    )
}

#[test]
fn agent_app_sidebar_groups_by_place_and_by_project() {
    let mut app = desktop_at::<GroupedSidebar>(1280.0, 800.0);
    app.wait_for("Unassigned example").unwrap();
    let screen = app.screen();
    assert_eq!(
        screen
            .count("role:button[Offline place · Offline]")
            .unwrap(),
        1
    );
    // An unavailable place starts nothing and adds nothing.
    assert_eq!(
        screen
            .count("role:button[Add project in Offline place]")
            .unwrap(),
        0
    );
    assert_eq!(
        screen
            .count("role:button[New conversation in archive]")
            .unwrap(),
        0
    );
    assert_eq!(
        screen
            .count("role:button[New conversation in api]")
            .unwrap(),
        1
    );
    // A group folds by its heading.
    app.press("role:button[linux-box]").unwrap();
    app.wait_for_gone("Unassigned example", std::time::Duration::from_secs(5))
        .unwrap();
    app.press("role:button[linux-box]").unwrap();
    app.wait_for("Unassigned example").unwrap();
    app.press("role:button[Add project in linux-box]").unwrap();
    app.wait_for("Add in linux-box").unwrap();
    // By project: the projects of all places merged, no place headings.
    app.press("role:tab[Projects]").unwrap();
    app.wait_for("Grouped Project").unwrap();
    app.wait_for_gone("role:button[linux-box]", std::time::Duration::from_secs(5))
        .unwrap();
    assert_eq!(app.screen().count("role:button[api]").unwrap(), 1);
    let _ = AppTarget::default();
}

#[component]
fn SidebarOverview() -> impl IntoElement {
    components::fold_provider().child(
        components::agent_app()
            .sidebar(|_: &components::SidebarAt| {
                components::agent_app_sidebar()
                    .layout(AgentAppSidebarLayout::Tree)
                    .projects(Some(tree_projects().into()))
                    .new_conversations(true)
                    .searchable(true)
            })
            .child(components::agent_app_header())
            .child(text("Searches: 0")),
    )
}

#[test]
fn sidebar_overview_removes_the_whole_replacement_column_when_widened() {
    let mut app = desktop_at::<SidebarOverview>(800.0, 900.0);
    app.wait_for("id:agent-app-rail-controls").unwrap();
    app.set_viewport(Size::new(px(1100.0), px(900.0))).unwrap();
    app.wait_for("Fix retry test").unwrap();
    app.settle();
    let screen = app.screen();
    for name in ["Toggle Sidebar", "New conversation", "Search"] {
        assert_eq!(screen.count(&format!("role:button[{name}]")).unwrap(), 1);
    }
    for node in screen.layout_nodes() {
        assert!(!matches!(
            node.test_id.as_deref(),
            Some("agent-app-rail" | "agent-app-rail-controls")
        ));
    }
}

#[test]
fn expanded_sidebar_has_one_set_of_actions_and_closed_navigation_skips_tab() {
    let mut app = desktop_at::<TreeSidebar>(1100.0, 900.0);
    app.wait_for("Fix retry test").unwrap();
    app.settle();
    let screen = app.screen();
    assert!(
        !screen
            .layout_nodes()
            .iter()
            .any(|n| n.test_id.as_deref() == Some("agent-app-rail-controls"))
    );
    let search = "role:button[Search]";
    let toggle = "role:button[Toggle Sidebar]";
    assert_eq!(screen.count(toggle).unwrap(), 1);
    assert_eq!(screen.count(search).unwrap(), 1);
    assert!(screen.enabled(search).unwrap());
    let edge = "role:adjustable[Sidebar width]";
    app.press(edge).unwrap();
    app.settle();
    assert_eq!(app.screen().count(search).unwrap(), 0);
    assert_eq!(app.screen().count(edge).unwrap(), 0);
    assert_eq!(app.screen().count(toggle).unwrap(), 1);
    assert!(app.screen().enabled(toggle).unwrap());
    let tree = app.screen().accessibility(None).unwrap().unwrap();
    assert!(
        tree.children
            .iter()
            .all(|node| node.name != "Projects and conversations")
    );
    app.press(toggle).unwrap();
    app.settle();
    assert!(app.screen().enabled(search).unwrap());
    assert_eq!(app.screen().count(edge).unwrap(), 1);
}

#[component]
fn ClosedNavigation() -> impl IntoElement {
    let reached = signal(false);
    components::agent_app()
        .default_open(false)
        .sidebar(|_: &components::SidebarAt| {
            components::agent_app_sidebar()
                .new_conversations(true)
                .searchable(true)
        })
        .child(components::agent_app_header())
        .child(
            nsh_base::button()
                .test_id("main-stop")
                .on_press(move || reached.set(true))
                .child("Main"),
        )
        .child(text(move || {
            if reached.get() {
                "Reached main"
            } else {
                "Waiting"
            }
        }))
}

#[test]
fn tab_skips_offcanvas_sidebar_buttons() {
    let mut app = desktop_at::<ClosedNavigation>(1240.0, 800.0);
    app.wait_for("id:main-stop").unwrap();
    app.settle();
    app.press_key("Tab").unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("Reached main").unwrap();
    app.press_key("shift+tab").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("role:button[Search]").unwrap();
}

#[test]
fn agent_app_sidebar_edge_is_a_splitter_a_press_toggles() {
    let mut app = desktop_at::<TreeSidebar>(800.0, 800.0);
    app.wait_for("id:agent-app-rail-controls").unwrap();
    let toggle = "role:button[Toggle Sidebar]";
    assert_eq!(app.screen().count(toggle).unwrap(), 1);
    assert!(app.screen().enabled(toggle).unwrap());
    let edge = "role:adjustable[Sidebar width]";
    assert_eq!(app.screen().count(edge).unwrap(), 0);
    app.set_viewport(Size::new(px(1280.0), px(800.0))).unwrap();
    app.wait_for("Fix retry test").unwrap();
    app.settle();
    // A splitter of the sidebar's width.
    assert_eq!(app.screen().count(edge).unwrap(), 1);
    let before = bounds_of(&app, "id:agent-app-main").origin.x.0;
    assert!(before > 0.0);
    let splitter = bounds_of(&app, edge);
    assert!((splitter.origin.x.0 - before).abs() <= 1.0);
    let tree = app.screen().accessibility(None).unwrap().unwrap();
    for n in &tree.children {
        assert!(
            !matches!(
                n.name.as_str(),
                "Toggle Sidebar" | "New conversation" | "Search"
            ),
            "unexpected rail action {} beside the expanded navigation",
            n.name
        );
    }
    assert_eq!(app.screen().count("id:agent-app-rail-controls").unwrap(), 0);
    // A press closes it, as its rail did.
    app.press(edge).unwrap();
    app.settle();
    assert!(bounds_of(&app, "id:agent-app-main").origin.x.0 < before);
}

// AgentAppProject (crate::components::agent_app_project, written by hand):
// the gallery's project pages keep the TSX library's (JSX facts and actions).

use agentui::components::{AgentAppConversationListEvent, AgentAppProjectEvent};

fn project_view(project: AppProject, conversations: Vec<AppConversation>) -> impl IntoElement {
    let heard = signal(SharedString::from("Ready"));
    let list = signal(conversations);
    view()
        .size_full()
        .child(text(move || heard.get()))
        .child(
            nsh_base::button()
                .test_id("change")
                .on_press(move || {
                    list.update(|l| {
                        if let Some(c) = l.first_mut() {
                            c.status = Some(ConversationStatus::Error);
                        }
                    })
                })
                .child("Change"),
        )
        .child(
            components::agent_app_project()
                .project(project)
                .conversations(move || list.get())
                .selectable(true)
                .new_conversations(true)
                .more(true)
                .on_select(move |t: &AppTarget| {
                    heard.set(format!("Went {}", t.conversation.clone().unwrap_or_default()).into())
                })
                .on_new_conversation(move |p: &SharedString| {
                    heard.set(format!("New in {p}").into())
                })
                .on_load_more(move || heard.set("More".into())),
        )
}

#[component]
fn ProjectPage() -> impl IntoElement {
    project_view(
        project("app", "~/code/app"),
        vec![
            conversation(
                "a",
                "Fix the slow deploy",
                Some(ConversationStatus::Waiting),
            ),
            conversation("b", "Read notes", None),
        ],
    )
}

#[component]
fn EmptyProjectPage() -> impl IntoElement {
    project_view(project("app", "~/code/app"), vec![])
}

#[component]
fn UnavailableProjectPage() -> impl IntoElement {
    let mut p = project("archive", "~/code/archive");
    p.unavailable = Some("Offline".into());
    project_view(p, vec![conversation("a", "Fix the slow deploy", None)])
}

#[test]
fn agent_app_project_lists_its_conversations_and_starts_one() {
    let mut app = desktop_at::<ProjectPage>(1280.0, 800.0);
    app.wait_for("Fix the slow deploy").unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("role:header[app]").unwrap(), 1);
    assert!(screen.shows("~/code/app"));
    assert_eq!(screen.count("role:header[Conversations]").unwrap(), 1);
    assert_eq!(screen.count("role:image[Needs you]").unwrap(), 1);
    // A row goes to its conversation; the page's button starts one in the project.
    app.press("role:button[Read notes]").unwrap();
    app.wait_for("Went b").unwrap();
    app.press("role:button[New conversation]").unwrap();
    app.wait_for("New in app").unwrap();
    app.press("role:button[Load more]").unwrap();
    app.wait_for("More").unwrap();
    // A conversation changing rebinds its row.
    app.press("id:change").unwrap();
    app.wait_for("role:image[Failed]").unwrap();
    let _ = AgentAppConversationListEvent::LoadMore;
    let _ = AgentAppProjectEvent::LoadMore;
}

#[test]
fn agent_app_project_with_none_offers_to_start_one_and_unavailable_starts_none() {
    let mut app = desktop_at::<EmptyProjectPage>(1280.0, 800.0);
    app.wait_for("No conversations yet").unwrap();
    assert!(
        app.screen()
            .shows("Conversations started in this project show here.")
    );
    // The empty state's button is the only one.
    assert_eq!(
        app.screen().count("role:button[New conversation]").unwrap(),
        1
    );
    assert_eq!(app.screen().count("role:button[Load more]").unwrap(), 0);
    let mut app = desktop_at::<UnavailableProjectPage>(1280.0, 800.0);
    app.wait_for("This project cannot be used").unwrap();
    assert!(app.screen().shows("Offline"));
    assert_eq!(
        app.screen().count("role:button[New conversation]").unwrap(),
        0
    );
}

// agentui's ContextMenu parts, generated (crate::ui::context_menu: nsh-base's
// ContextMenu held by the element it is about). The gallery's context-menu
// pages and fixtures keep the TSX library's (its items are DropdownMenu's,
// with `icon` and `shortcut`); these are their assertions on agentui's.

#[component]
fn ContextMenus() -> impl IntoElement {
    let chosen = signal(SharedString::from(""));
    let details = signal(true);
    view()
        .p_4()
        .gap_2()
        .child(
            ui::context_menu()
                .title("report.pdf")
                .trigger(
                    view()
                        .test_id("area")
                        .w(px(200.0))
                        .h(px(80.0))
                        .child(text("Report")),
                )
                .child(
                    ui::context_menu_item()
                        .on_press(move || chosen.set("copy".into()))
                        .child("Copy"),
                )
                .child(ui::context_menu_item().disabled(true).child("Unavailable"))
                .child(
                    ui::context_menu_checkbox_item()
                        .checked(move || Some(details.get()))
                        .close_on_click(false)
                        .on_checked_change(move |v: &bool| details.set(*v))
                        .child("Show details"),
                )
                .child(ui::context_menu_separator())
                .child(
                    ui::context_menu_item()
                        .variant(ui::ContextMenuItemVariant::Destructive)
                        .on_press(move || chosen.set("remove".into()))
                        .child("Remove"),
                ),
        )
        .child(text(move || format!("Chosen: {}", chosen.get())))
        .child(text(move || format!("Details: {}", details.get())))
}

#[test]
fn a_context_menu_opens_at_a_secondary_click_and_chooses() {
    let mut app = desktop::<ContextMenus>();
    app.wait_for("id:area").unwrap();
    assert_eq!(app.screen().count("role:menuitem[Copy]").unwrap(), 0);
    app.right_click("id:area").unwrap();
    app.wait_for("role:menuitem[Copy]").unwrap();
    assert!(!app.screen().enabled("role:menuitem[Unavailable]").unwrap());
    // No heading on the desktop (it is the phone's sheet's).
    assert!(!app.screen().texts().contains(&"report.pdf"));
    // A checkbox row keeps it open and flips.
    app.press("role:menuitemcheckbox[Show details]").unwrap();
    app.wait_for("text:Details: false").unwrap();
    app.wait_for("role:menuitem[Copy]").unwrap();
    // The keys: the first enabled row, then choose.
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Chosen: copy").unwrap();
    app.wait_for_gone("role:menuitem[Copy]", std::time::Duration::from_secs(1))
        .unwrap();
    // Escape closes it without a choice.
    app.right_click("id:area").unwrap();
    app.wait_for("role:menuitem[Remove]").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:menuitem[Remove]", std::time::Duration::from_secs(1))
        .unwrap();
    app.wait_for("text:Chosen: copy").unwrap();
}

#[test]
fn on_a_phone_a_held_finger_opens_it_as_a_sheet_with_its_heading() {
    let root = Root::of::<ContextMenus>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Phone;
    config.environment.os = nsh_core::platform::Os::Ios;
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:area").unwrap();
    app.long_press("id:area").unwrap();
    app.wait_for("role:menuitem[Copy]").unwrap();
    app.wait_for("text:report.pdf").unwrap();
    app.press("role:menuitem[Remove]").unwrap();
    app.wait_for("text:Chosen: remove").unwrap();
}

// agentui's Menubar, generated on DropdownMenu's held menu (crate::ui::menubar).
// The gallery's menubar pages keep the TSX library's (`title` strings).

#[component]
fn Menubars() -> impl IntoElement {
    let chosen = signal(SharedString::from(""));
    view()
        .p_4()
        .gap_2()
        .child(
            ui::menubar()
                .accessibility_label("Document")
                .child(
                    ui::menubar_menu()
                        .trigger(ui::menubar_trigger().test_id("file").child("File"))
                        .child(
                            ui::menubar_item()
                                .on_press(move || chosen.set("new".into()))
                                .child("New file"),
                        )
                        .child(ui::menubar_separator())
                        .child(
                            ui::menubar_item()
                                .variant(ui::DropdownMenuItemVariant::Destructive)
                                .on_press(move || chosen.set("delete".into()))
                                .child("Delete"),
                        ),
                )
                .child(
                    ui::menubar_menu()
                        .trigger(
                            ui::menubar_trigger()
                                .disabled(true)
                                .test_id("locked")
                                .child("Locked"),
                        )
                        .child(ui::menubar_item().child("Unavailable")),
                )
                .child(
                    ui::menubar_menu()
                        .trigger(ui::menubar_trigger().test_id("edit").child("Edit"))
                        .child(ui::menubar_item().child("Undo")),
                ),
        )
        .child(text(move || format!("Chosen: {}", chosen.get())))
}

#[test]
fn menubar_traverses_open_menus() {
    let mut app = desktop::<Menubars>();
    app.wait_for("id:file").unwrap();
    app.press("id:file").unwrap();
    app.wait_for("role:menuitem[New file]").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("role:menuitem[Undo]").unwrap();
    app.hover("id:locked").unwrap();
    assert_eq!(app.screen().count("role:menuitem[Unavailable]").unwrap(), 0);
    app.hover("id:file").unwrap();
    app.wait_for("role:menuitem[New file]").unwrap();
    assert_eq!(app.screen().count("role:menuitem[Undo]").unwrap(), 0);
}

#[component]
fn DynamicMenubar() -> impl IntoElement {
    let inserted = signal(false);
    let menu = |id: &'static str, title: &'static str, item: &'static str| {
        ui::menubar_menu()
            .trigger(ui::menubar_trigger().test_id(id).child(title))
            .child(ui::menubar_item().child(item))
    };
    view()
        .p_4()
        .child(
            nsh_base::button()
                .test_id("insert")
                .on_press(move || inserted.set(true))
                .child("Insert Edit"),
        )
        .child(
            ui::menubar()
                .child(menu("file", "File", "New file"))
                .child(when(
                    move || inserted.get(),
                    move || menu("edit", "Edit", "Undo"),
                ))
                .child(menu("view", "View", "Zoom")),
        )
}

#[test]
fn open_menubar_follows_tree_order_after_a_middle_insertion() {
    let mut app = desktop::<DynamicMenubar>();
    app.wait_for("id:view").unwrap();
    assert_eq!(app.screen().count("id:edit").unwrap(), 0);
    app.press("id:insert").unwrap();
    app.wait_for("id:edit").unwrap();
    app.press("id:file").unwrap();
    app.wait_for("role:menuitem[New file]").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("role:menuitem[Undo]").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("role:menuitem[Zoom]").unwrap();
}

#[test]
fn a_menubar_holds_menus_its_triggers_open() {
    let mut app = desktop::<Menubars>();
    app.wait_for("id:file").unwrap();
    let screen = app.screen();
    assert_eq!(
        screen
            .accessibility(Some("role:toolbar"))
            .unwrap()
            .unwrap()
            .name,
        "Document"
    );
    // agentui's 24pt triggers in its 32pt bar.
    assert_eq!(
        screen
            .layout("id:file")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        24.0
    );
    app.press("id:file").unwrap();
    app.wait_for("role:menuitem[New file]").unwrap();
    assert_eq!(app.screen().count("role:menuitem[Undo]").unwrap(), 0);
    app.press("role:menuitem[Delete]").unwrap();
    app.wait_for("text:Chosen: delete").unwrap();
    app.wait_for_gone("role:menuitem[New file]", std::time::Duration::from_secs(1))
        .unwrap();
    app.press("id:edit").unwrap();
    app.wait_for("role:menuitem[Undo]").unwrap();
}

// Toasts (crate::ui::toast): the gallery's toast pages keep the TSX library's
// `toast()` and Toaster (tests/toast-manager.test.tsx, toast-stories.test.tsx);
// these are their assertions on the generated Toaster and agentui's manager.

use agentui::ui::{ToastAction, ToastKind, ToastOptions, ToastPosition};

thread_local! {
    static RESULT: std::cell::RefCell<Option<agentui::answer::Reply<String>>> =
        const { std::cell::RefCell::new(None) };
}

#[component]
fn Toasts() -> impl IntoElement {
    let manager = ui::toast();
    let actions = signal(0u32);
    let result = signal(SharedString::default());
    let button = |id: &'static str, label: &'static str, f: Box<dyn Fn()>| {
        ui::button().test_id(id).on_press(f).child(label)
    };
    ui::toaster().child(
        view()
            .p_4()
            .gap_2()
            .child(button(
                "show-loading",
                "Loading",
                Box::new(move || {
                    manager.add(
                        ToastOptions::title("Saving workspace")
                            .id("managed")
                            .kind(ToastKind::Loading),
                    );
                }),
            ))
            .child(button(
                "show-managed",
                "Saved",
                Box::new(move || {
                    manager.update(
                        "managed",
                        ToastOptions::title("Workspace saved")
                            .kind(ToastKind::Success)
                            .timeout(std::time::Duration::from_secs(2)),
                    );
                }),
            ))
            .child(button(
                "dismiss-managed",
                "Dismiss",
                Box::new(move || manager.close(Some("managed"))),
            ))
            .child(button(
                "archive",
                "Archive chat",
                Box::new(move || {
                    let id = std::rc::Rc::new(std::cell::RefCell::new(SharedString::default()));
                    let undo = id.clone();
                    *id.borrow_mut() = manager.add(
                        ToastOptions::title("Chat archived")
                            .description("You can undo this action.")
                            .action(ToastAction::new("Undo", move || {
                                actions.update(|n| *n += 1);
                                manager.close(Some(&undo.borrow()));
                                manager.add(ToastOptions::title("Chat restored"));
                            })),
                    );
                }),
            ))
            .child(button(
                "start",
                "Start run",
                Box::new(move || {
                    let (reply, replied) = agentui::answer::reply::<String>();
                    RESULT.with_borrow_mut(|r| *r = Some(reply));
                    let run = manager.promise(
                        replied,
                        // One toast for the run: a second run takes its place.
                        ToastOptions::title("Starting run").id("run"),
                        |name: &String| ToastOptions::title(format!("{name} finished")),
                        |_: &SharedString| ToastOptions::title("The run failed"),
                    );
                    spawn(async move {
                        result.set(match run.await {
                            Ok(name) => name.into(),
                            _ => "rejected".into(),
                        })
                    });
                }),
            ))
            .child(button(
                "resolve",
                "Resolve",
                Box::new(|| RESULT.with_borrow(|r| r.as_ref().unwrap().ok("Deploy agent".into()))),
            ))
            .child(button(
                "reject",
                "Reject",
                Box::new(|| RESULT.with_borrow(|r| r.as_ref().unwrap().fail("no"))),
            ))
            .child(button(
                "error",
                "Error",
                Box::new(move || {
                    manager.add(
                        ToastOptions::title("A error toast")
                            .kind(ToastKind::Error)
                            .timeout(std::time::Duration::ZERO),
                    );
                }),
            ))
            .child(text(move || {
                format!("Actions: {} Result: {}", actions.get(), result.get())
            })),
    )
}

#[component]
fn TopToasts() -> impl IntoElement {
    let manager = ui::create_toast_manager();
    ui::toaster()
        .toast_manager(Some(manager))
        .position(ToastPosition::TopEnd)
        .inset_end(100.0)
        .pinned(
            view()
                .test_id("pinned")
                .p_3()
                .child("Allow notifications to hear when a run ends."),
        )
        .child(
            view().pt(px(300.0)).items_start().child(
                ui::button()
                    .test_id("copy")
                    .on_press(move || {
                        manager.add(ToastOptions::title("Copied the link").test_id("copied"));
                    })
                    .child("Copy link"),
            ),
        )
}

/// On a Mac, 800x640, on a clock the test moves.
fn toasts_app<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(800.0), px(640.0));
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).expect("the engine starts");
    app.settle();
    app
}

fn texts(app: &Headless, text: &str) -> usize {
    app.screen().count(&format!("text:{text}")).unwrap()
}

#[test]
fn the_toast_manager_replaces_a_loading_toast_and_expires_it() {
    use std::time::Duration;
    let mut app = toasts_app::<Toasts>();
    app.press("id:show-loading").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(texts(&app, "Saving workspace"), 1);
    // A loading toast stays (no timeout).
    app.run_for(Duration::from_secs(6)).unwrap();
    assert_eq!(texts(&app, "Saving workspace"), 1);
    app.press("id:show-managed").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(texts(&app, "Saving workspace"), 0);
    assert_eq!(texts(&app, "Workspace saved"), 1);
    // Its 2 s timeout once present, then its exit (`--motion-slide`).
    app.run_for(Duration::from_millis(3000)).unwrap();
    assert_eq!(texts(&app, "Workspace saved"), 0);
    app.press("id:show-loading").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app.press("id:dismiss-managed").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(texts(&app, "Saving workspace"), 0);
}

#[test]
fn a_toast_s_action_replaces_it_once() {
    use std::time::Duration;
    let mut app = toasts_app::<Toasts>();
    app.press("id:archive").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:alert"))
            .unwrap()
            .unwrap()
            .name,
        "Chat archived. You can undo this action."
    );
    app.press("role:button[Undo]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(texts(&app, "Chat archived"), 0);
    assert_eq!(texts(&app, "Chat restored"), 1);
    assert_eq!(texts(&app, "Actions: 1 Result: "), 1);
}

#[test]
fn a_promise_s_toast_turns_into_its_outcome() {
    use std::time::Duration;
    let mut app = toasts_app::<Toasts>();
    app.press("id:start").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    assert_eq!(texts(&app, "Starting run"), 1);
    app.press("id:resolve").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    assert_eq!(texts(&app, "Starting run"), 0);
    assert_eq!(texts(&app, "Deploy agent finished"), 1);
    assert_eq!(texts(&app, "Actions: 0 Result: Deploy agent"), 1);
    app.press("id:start").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    app.press("id:reject").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    assert_eq!(texts(&app, "Starting run"), 0);
    assert_eq!(texts(&app, "Deploy agent finished"), 0);
    assert_eq!(texts(&app, "The run failed"), 1);
    assert_eq!(texts(&app, "Actions: 0 Result: rejected"), 1);
}

#[test]
fn a_toast_closes_by_its_named_close_button() {
    use std::time::Duration;
    let mut app = toasts_app::<Toasts>();
    app.press("id:error").unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    assert_eq!(texts(&app, "A error toast"), 1);
    // A timeout of zero: it stays.
    app.run_for(Duration::from_secs(10)).unwrap();
    assert_eq!(texts(&app, "A error toast"), 1);
    app.press("role:button[Close toast]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(texts(&app, "A error toast"), 0);
}

#[test]
fn a_toast_is_swiped_away_down_or_right_at_the_bottom() {
    // base-ui's `swipeDirection={["down", "right"]}` at the bottom: along the
    // stack by the row, sideways by nsh-base's toast; a short swipe goes back.
    use std::time::Duration;
    for (by, gone) in [
        (Point::new(px(0.0), px(20.0)), false),
        (Point::new(px(0.0), px(90.0)), true),
        (Point::new(px(120.0), px(0.0)), true),
        (Point::new(px(0.0), px(-90.0)), false),
    ] {
        let mut app = toasts_app::<Toasts>();
        app.press("id:error").unwrap();
        app.run_for(Duration::from_millis(500)).unwrap();
        app.drag("text:A error toast", by, Default::default())
            .unwrap();
        app.run_for(Duration::from_millis(600)).unwrap();
        assert_eq!(texts(&app, "A error toast") == 0, gone, "{by:?}");
    }
}

#[test]
fn top_end_toasts_sit_below_a_pinned_card_clear_of_the_end_inset() {
    use std::time::Duration;
    let mut app = toasts_app::<TopToasts>();
    app.wait_for("id:pinned").unwrap();
    let pinned = bounds_of(&app, "id:pinned");
    assert_eq!(pinned.origin.y.0, 16.0);
    assert_eq!(800.0 - pinned.origin.x.0 - pinned.size.width.0, 116.0);
    app.press("id:copy").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    let toast = bounds_of(&app, "id:copied");
    let below = toast.origin.y.0 - pinned.origin.y.0 - pinned.size.height.0;
    assert!((0.0..=13.0).contains(&below), "{below} below the card");
    app.press("role:button[Close toast]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(texts(&app, "Copied the link"), 0);
    assert_eq!(app.screen().count("id:pinned").unwrap(), 1);
}

// The navigation menu (crate::ui::navigation_menu): the gallery's page keeps
// the TSX library's NavigationMenu (one component of entries,
// tests/navigation-menus.test.tsx); these are its assertions on agentui's
// parts, each Item's Content a held popup its trigger opens.

#[component]
fn Navigation() -> impl IntoElement {
    let went = signal(SharedString::from("none"));
    let link = move |id: &'static str, title: &'static str| {
        ui::navigation_menu_link()
            .on_press(move || went.set(id.into()))
            .child(title)
    };
    view()
        .p_4()
        .gap_4()
        .child(
            ui::navigation_menu().child(
                ui::navigation_menu_list()
                    .accessibility_label("Docs")
                    .child(
                        ui::navigation_menu_item().child(
                            ui::navigation_menu_content()
                                .test_id("start-panel")
                                .trigger(
                                    ui::navigation_menu_trigger()
                                        .test_id("start")
                                        .child("Getting started"),
                                )
                                .child(link("introduction", "Introduction"))
                                .child(link("install", "Install")),
                        ),
                    )
                    .child(
                        ui::navigation_menu_item().child(
                            ui::navigation_menu_content()
                                .trigger(
                                    ui::navigation_menu_trigger()
                                        .test_id("guides")
                                        .child("Guides"),
                                )
                                .child(link("runs", "Runs"))
                                .child(
                                    ui::navigation_menu_link()
                                        .test_id("unavailable")
                                        .disabled(true)
                                        .child("Unavailable"),
                                ),
                        ),
                    )
                    .child(
                        ui::navigation_menu_item()
                            .child(link("docs", "Docs").test_id("docs").active(true)),
                    )
                    .child(ui::navigation_menu_indicator().test_id("indicator")),
            ),
        )
        .child(text(move || format!("Went: {}", went.get())))
}

#[test]
fn navigation_indicator_tracks_the_open_trigger() {
    let mut app = desktop::<Navigation>();
    app.wait_for("id:start").unwrap();
    for trigger in ["id:start", "id:guides"] {
        app.hover(trigger).unwrap();
        app.wait(std::time::Duration::from_millis(150)).unwrap();
        let target = bounds_of(&app, trigger);
        let marker = bounds_of(&app, "id:indicator");
        assert!((target.origin.x.0 - marker.origin.x.0).abs() < 2.0);
        assert!((target.size.width.0 - marker.size.width.0).abs() < 2.0);
    }
}

#[component]
fn RemovableNavigation() -> impl IntoElement {
    let present = signal(true);
    set_timeout(std::time::Duration::from_secs(1), move || {
        present.set(false)
    });
    ui::navigation_menu().child(
        ui::navigation_menu_list()
            .child(when(
                move || present.get(),
                || {
                    ui::navigation_menu_item().child(
                        ui::navigation_menu_content()
                            .trigger(
                                ui::navigation_menu_trigger()
                                    .test_id("guides")
                                    .child("Guides"),
                            )
                            .child(ui::navigation_menu_link().child("Install")),
                    )
                },
            ))
            .child(ui::navigation_menu_link().child("Docs"))
            .child(ui::navigation_menu_indicator().test_id("indicator")),
    )
}

#[test]
fn removing_an_open_item_clears_the_navigation_indicator() {
    use std::time::Duration;
    let mut app = desktop_motion::<RemovableNavigation>(false);
    app.wait_for("id:guides").unwrap();
    app.hover("id:guides").unwrap();
    app.wait(Duration::from_millis(150)).unwrap();
    assert!(bounds_of(&app, "id:indicator").size.width.0 > 0.0);
    app.wait(Duration::from_secs(1)).unwrap();
    assert_eq!(app.screen().count("id:guides").unwrap(), 0);
    assert_eq!(app.screen().count("role:link[Docs]").unwrap(), 1);
    assert!(
        app.screen()
            .layout("id:indicator")
            .unwrap()
            .is_none_or(|marker| marker.bounds.size.width.0 == 0.0)
    );
}

#[test]
fn navigation_menu_items_open_their_panels_and_links_go() {
    use std::time::Duration;
    let mut app = desktop::<Navigation>();
    app.wait_for("id:start").unwrap();
    assert_eq!(app.screen().count("role:toolbar[Docs]").unwrap(), 1);
    // agentui's 36pt triggers, the chevron turning while open.
    assert_eq!(bounds_of(&app, "id:start").size.height.0, 36.0);
    assert!(
        !app.screen()
            .accessibility_state("id:start")
            .unwrap()
            .expanded
            .unwrap_or(false)
    );
    app.press("id:start").unwrap();
    app.wait_for("role:link[Introduction]").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("id:start")
            .unwrap()
            .expanded,
        Some(true)
    );
    // Below its trigger, 8pt away (the Positioner's `sideOffset`).
    let trigger = bounds_of(&app, "id:start");
    let panel = bounds_of(&app, "id:start-panel");
    assert!(panel.origin.y.0 >= trigger.origin.y.0 + trigger.size.height.0 + 7.0);
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:link[Introduction]", Duration::from_secs(1))
        .unwrap();
    // The bar is one tab stop, its arrows move between the triggers (nsh-base's Toolbar).
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("role:link[Runs]").unwrap();
    assert!(!app.screen().enabled("id:unavailable").unwrap());
    app.press("role:link[Runs]").unwrap();
    app.wait_for("text:Went: runs").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:link[Runs]", Duration::from_secs(1))
        .unwrap();
    // A link of its own in the bar; the page the reader is on is its `current`.
    app.press("id:docs").unwrap();
    app.wait_for("text:Went: docs").unwrap();
    assert_eq!(
        app.screen().accessibility_state("id:docs").unwrap().current,
        Some(nsh_core::AccessibilityCurrent::Page)
    );
}

#[test]
fn navigation_menu_panels_open_on_the_pointer_s_rest_and_move_with_it() {
    // base-ui's NavigationMenu: the pointer's rest on a trigger opens its panel
    // (the Root's 50 ms `delay`), another trigger's then opens and the first
    // closes (its 50 ms `closeDelay`), the panel keeps itself open under the
    // pointer; a press still toggles.
    use std::time::Duration;
    let mut app = desktop::<Navigation>();
    app.wait_for("id:start").unwrap();
    app.hover("id:start").unwrap();
    app.wait_for("role:link[Introduction]").unwrap();
    app.hover("id:start-panel").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    app.settle();
    assert_eq!(app.screen().count("role:link[Introduction]").unwrap(), 1);
    app.hover("id:guides").unwrap();
    app.wait_for("role:link[Runs]").unwrap();
    app.wait_for_gone("role:link[Introduction]", Duration::from_secs(1))
        .unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("id:guides")
            .unwrap()
            .expanded,
        Some(true)
    );
    app.press("id:guides").unwrap();
    app.wait_for_gone("role:link[Runs]", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn navigation_menu_shared_popup_switches_instantly_and_closes_on_link_press() {
    use std::time::Duration;
    let mut app = desktop::<Navigation>();
    app.wait_for("id:start").unwrap();
    app.press("id:start").unwrap();
    app.wait_for("role:link[Introduction]").unwrap();
    // Moving the pointer to another trigger while a panel is open switches
    // immediately (0 ms delay) and closes the previous panel with no overlap.
    app.hover("id:guides").unwrap();
    app.settle();
    assert_eq!(app.screen().count("role:link[Runs]").unwrap(), 1);
    assert_eq!(app.screen().count("role:link[Introduction]").unwrap(), 0);
    // Choosing a link inside the panel closes the active menu.
    app.press("role:link[Runs]").unwrap();
    app.wait_for("text:Went: runs").unwrap();
    app.wait_for_gone("role:link[Runs]", Duration::from_secs(1))
        .unwrap();
}

// The sign-in page (crate::components::auth_page): the gallery's auth pages
// keep the TSX library's AuthPage (its part test ids and its 52pt bar are the
// TSX port's: tests/auth-page-stories.test.tsx, auth-titlebar.test.tsx);
// these are their assertions on the generated one (agentui's 40pt bar).

fn auth_page_of(titlebar: bool) -> impl IntoElement {
    components::auth_page()
        .test_id("auth")
        .flex_1()
        .titlebar(titlebar)
        .title(text("Sign in"))
        .description(text("Use your work email."))
        .brand(text("acme").test_id("brand"))
        .switch_to(
            ui::button()
                .test_id("switch")
                .variant(ui::ButtonVariant::Link)
                .child("Sign up"),
        )
        .aside(Some(components::AuthPageAside {
            title: Some("Work together".into()),
            description: Some("A place for your team's tasks.".into()),
            children: None,
        }))
        .terms(text("By continuing you agree to the Terms."))
        .child(
            ui::input()
                .accessibility_label("Email")
                .placeholder("sam@example.com"),
        )
        .child(ui::button().child("Continue"))
}

#[component]
fn Auth() -> impl IntoElement {
    view().flex_1().child(auth_page_of(false))
}

#[component]
fn AuthTitlebar() -> impl IntoElement {
    view().flex_1().child(auth_page_of(true))
}

#[test]
fn a_wide_auth_page_halves_its_width_and_keeps_the_terms_at_the_foot() {
    let mut app = desktop_at::<Auth>(1280.0, 800.0);
    app.wait_for("text:Work together").unwrap();
    let aside = bounds_of(&app, "id:auth:aside");
    let main = bounds_of(&app, "id:auth:main");
    assert_eq!((aside.origin.x.0, aside.size.width.0), (0.0, 640.0));
    assert_eq!((main.origin.x.0, main.size.width.0), (640.0, 640.0));
    assert_eq!(bounds_of(&app, "id:auth:form").size.width.0, 384.0);
    let brand = bounds_of(&app, "id:brand");
    let link = bounds_of(&app, "id:switch");
    let mid = |b: Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!((mid(brand) - mid(link)).abs() < 1.0);
    let terms = bounds_of(&app, "id:auth:terms");
    let foot = main.origin.y.0 + main.size.height.0 - terms.origin.y.0 - terms.size.height.0;
    assert_eq!(foot.round(), 32.0);
}

#[test]
fn a_narrow_auth_page_hides_the_aside_and_keeps_the_brand_and_form() {
    let mut app = desktop_at::<Auth>(390.0, 844.0);
    app.wait_for("id:auth:form").unwrap();
    assert_eq!(app.screen().count("text:Work together").unwrap(), 0);
    assert_eq!(app.screen().count("text:acme").unwrap(), 1);
    assert_eq!(app.screen().count("text:Sign up").unwrap(), 1);
    assert!(bounds_of(&app, "id:auth:form").size.width.0 <= 390.0 - 48.0);
    assert_eq!(bounds_of(&app, "label:Email").size.height.0, 32.0);
}

#[test]
fn an_auth_page_s_titlebar_drags_the_window_above_its_brand() {
    for width in [1280.0, 390.0] {
        let mut app = desktop_at::<AuthTitlebar>(width, 844.0);
        app.wait_for("id:auth:top").unwrap();
        let bar = bounds_of(&app, "id:auth:titlebar");
        assert_eq!(
            (bar.origin.y.0, bar.size.height.0, bar.size.width.0),
            (0.0, 40.0, width)
        );
        // 8pt under it.
        assert_eq!(bounds_of(&app, "id:auth:top").origin.y.0, 48.0);
        assert!(bounds_of(&app, "id:brand").origin.y.0 >= 48.0);
        if width > 768.0 {
            assert_eq!(bounds_of(&app, "id:auth:aside").origin.y.0, 0.0);
        }
    }
}

#[component]
fn AuthCustomTitlebar() -> impl IntoElement {
    view().flex_1().child(
        components::auth_page()
            .test_id("auth")
            .flex_1()
            .titlebar(true)
            .titlebar_height(52.0)
            .title(text("Sign in"))
            .brand(text("acme").test_id("brand"))
            .aside(Some(components::AuthPageAside {
                title: Some("Work together".into()),
                description: None,
                children: None,
            }))
            .aside_children(text("Max"))
            .child(ui::button().child("Continue")),
    )
}

#[test]
fn auth_page_custom_titlebar_height_and_aside_children() {
    let mut app = desktop_at::<AuthCustomTitlebar>(1280.0, 844.0);
    app.wait_for("text:Max").unwrap();
    let bar = bounds_of(&app, "id:auth:titlebar");
    assert_eq!((bar.origin.y.0, bar.size.height.0), (0.0, 52.0));
    assert_eq!(bounds_of(&app, "id:auth:top").origin.y.0, 60.0);
    assert_eq!(bounds_of(&app, "id:auth:aside").origin.y.0, 0.0);
}

// Connections (crate::components::connection): the gallery's pages keep the
// TSX library's (tests/connection-details.test.tsx,
// connection-stories.test.tsx); these are their assertions on the generated
// ones, agentui's parts (a list item's button is nsh-base's selected button
// for agentui's `aria-current`).

use agentui::components::ConnectionStatusStatus as Conn;

const LONG_NAME: &str = "acme service in the second floor rack";
const ADDRESS: &str = "https://example.com/api/very-long-service-name/another-long-segment/models?region=example&revision=latest";
const CONNECTIONS: [(&str, Conn); 4] = [
    ("acme", Conn::Available),
    (LONG_NAME, Conn::Rejected),
    ("sam", Conn::Unknown),
    ("Archive", Conn::Disabled),
];

#[component]
fn ConnectionDetailsPage() -> impl IntoElement {
    let chosen = signal(0usize);
    let list = components::connection_list().children(CONNECTIONS.iter().enumerate().map(
        |(i, (label, status))| {
            components::connection_list_item()
                .test_id(&format!("connection-{i}"))
                .label(*label)
                .status(*status)
                .checked_at(Some("1h ago".into()))
                .stale(i == 2)
                .selected(move || chosen.get() == i)
                .on_select(move || chosen.set(i))
                .into_element()
        },
    ));
    view()
        .p_4()
        .gap_4()
        .flex_row()
        .child(view().flex_1().min_w_0().test_id("list").child(list))
        .child(
            view().flex_1().min_w_0().test_id("details").child(
                components::connection_details()
                    .child(dynamic(move || {
                        let (label, status) = CONNECTIONS[chosen.get()];
                        components::connection_details_header()
                            .label(text(label))
                            .status(status)
                    }))
                    .child(when(
                        move || chosen.get() == 1,
                        || components::connection_notice().title(text("Enter its key again")),
                    ))
                    .child(components::connection_credential().child("Masked credential"))
                    .child(
                        components::connection_target()
                            .test_id("long")
                            .children(ADDRESS),
                    )
                    .child(
                        components::connection_target()
                            .test_id("short")
                            .children("example.com"),
                    ),
            ),
        )
}

fn selected(app: &Headless, id: &str) -> bool {
    app.screen()
        .accessibility_state(&format!("id:{id} >> role:button"))
        .unwrap()
        .selected
}

#[test]
fn a_connection_list_selects_one_and_its_details_show_it_read_only() {
    let mut app = desktop_at::<ConnectionDetailsPage>(800.0, 700.0);
    app.wait_for("text:Masked credential").unwrap();
    assert!(selected(&app, "connection-0"));
    app.press(&format!("text:{LONG_NAME} >> nth=0")).unwrap();
    app.settle();
    assert!(selected(&app, "connection-1"));
    assert!(!selected(&app, "connection-0"));
    assert_eq!(
        app.screen()
            .count(&format!("role:header[{LONG_NAME}]"))
            .unwrap(),
        1
    );
    assert_eq!(texts(&app, "Enter its key again"), 1);
    assert_eq!(app.screen().count("role:textbox").unwrap(), 0);
    // A status in words, its facts one line: a dot between them.
    assert_eq!(
        texts(&app, "Unknown · Checked 1h ago · May be out of date"),
        1
    );
    assert_eq!(texts(&app, "Off · Checked 1h ago"), 1);
    assert_eq!(texts(&app, "Not shown in full"), 1);
    assert_eq!(app.screen().count("role:list[Connections]").unwrap(), 1);
}

#[test]
fn only_a_cut_address_offers_its_whole_and_both_copy() {
    let mut app = desktop_at::<ConnectionDetailsPage>(800.0, 700.0);
    app.wait_for("text:Masked credential").unwrap();
    app.settle();
    assert_eq!(
        app.screen().count("label:Show the whole address").unwrap(),
        1
    );
    assert_eq!(app.screen().count("label:Copy address").unwrap(), 2);
    let short = bounds_of(&app, &format!("text:{ADDRESS}"));
    // agentui's `aria-expanded={whole}` and `aria-controls` naming the address.
    let address = app.screen().id(&format!("text:{ADDRESS}")).unwrap();
    let expand = "label:Show the whole address";
    assert_eq!(
        app.screen().accessibility_state(expand).unwrap().expanded,
        Some(false)
    );
    assert_eq!(
        app.screen().accessibility_controls(expand).unwrap(),
        Some(address)
    );
    app.press("label:Show the whole address").unwrap();
    app.settle();
    assert_eq!(app.screen().count("label:Show less").unwrap(), 1);
    assert_eq!(
        app.screen()
            .accessibility_state("label:Show less")
            .unwrap()
            .expanded,
        Some(true)
    );
    let whole = bounds_of(&app, &format!("text:{ADDRESS}"));
    assert!(
        whole.size.height.0 > short.size.height.0,
        "{whole:?} {short:?}"
    );
    app.press("label:Show less").unwrap();
    app.settle();
    assert_eq!(
        app.screen().count("label:Show the whole address").unwrap(),
        1
    );
}

#[component]
fn ConnectionStates() -> impl IntoElement {
    let query = signal(SharedString::default());
    let retries = signal(0);
    let matches = move || "acme".contains(query.get().as_str());
    view()
        .p_4()
        .gap_4()
        .child(
            ui::input()
                .accessibility_label("Filter connections")
                .on_value_change(move |v: &SharedString| query.set(v.clone())),
        )
        .child(
            components::connection_list()
                .test_id("filtered")
                .is_empty(move || !matches())
                .empty(text("No connection matches"))
                .child(when(matches, || {
                    components::connection_list_item()
                        .label("acme")
                        .status(Conn::Available)
                })),
        )
        .child(
            components::connection_list()
                .test_id("loading")
                .loading(true)
                .is_empty(true),
        )
        .child(
            components::connection_list()
                .test_id("failed")
                .is_empty(true)
                .error(text("Couldn't load the connections"))
                .has_retry(true)
                .on_retry(move || retries.set(retries.get() + 1)),
        )
        .child(text(move || format!("Retries: {}", retries.get())))
        .child(
            components::connection_details()
                .state(agentui::components::ConnectionDetailsState::None),
        )
        .child(
            components::connection_details()
                .state(agentui::components::ConnectionDetailsState::Loading),
        )
        .child(
            components::connection_details()
                .state(agentui::components::ConnectionDetailsState::Unavailable),
        )
        .child(
            components::connection_status()
                .status(Conn::Unknown)
                .checked_at(Some("3 days ago".into()))
                .stale(true)
                .reason(text("The last check timed out.")),
        )
}

#[test]
fn a_connection_list_says_none_loading_and_failed_and_retries() {
    let mut app = desktop_at::<ConnectionStates>(640.0, 900.0);
    app.wait_for("text:Retries: 0").unwrap();
    // Loading: one loading state, no empty words.
    assert_eq!(app.screen().count("label:Loading connections…").unwrap(), 2);
    assert!(
        app.screen()
            .accessibility(Some("id:loading >> label:Loading connections…"))
            .unwrap()
            .unwrap()
            .busy
    );
    // Failed: why, a Retry, no empty words; the filtered list has its row.
    assert_eq!(texts(&app, "No connections"), 0);
    assert_eq!(texts(&app, "Couldn't load the connections"), 1);
    assert_eq!(texts(&app, "acme"), 1);
    app.press("role:button[Retry]").unwrap();
    app.wait_for("text:Retries: 1").unwrap();
    // No match: the caller's words.
    app.type_text("label:Filter connections", "zzz").unwrap();
    app.wait_for("text:No connection matches").unwrap();
    assert_eq!(texts(&app, "acme"), 0);
    assert_eq!(texts(&app, "No connections"), 0);
}

#[test]
fn connection_details_tell_none_loading_and_unavailable() {
    let mut app = desktop_at::<ConnectionStates>(640.0, 900.0);
    app.wait_for("text:Choose a connection to see its details.")
        .unwrap();
    assert_eq!(
        app.screen()
            .count("role:alert >> text:This connection can't be shown.")
            .unwrap(),
        1
    );
    assert_eq!(
        texts(&app, "Unknown · Checked 3 days ago · May be out of date"),
        1
    );
    assert_eq!(texts(&app, "The last check timed out."), 1);
}

#[component]
fn RenamedConnections() -> impl IntoElement {
    use agentui::components::PartialConnectionLabels;
    components::connection_list()
        .labels(PartialConnectionLabels {
            available: Some("Up".into()),
            ..Default::default()
        })
        .child(
            components::connection_list_item()
                .label("acme")
                .status(Conn::Available),
        )
        .child(
            components::connection_list_item()
                .label("sam")
                .status(Conn::Disabled)
                .reason(Some("Turned off by sam".into())),
        )
}

#[test]
fn a_connection_list_s_labels_reach_its_items_statuses() {
    let mut app = desktop_at::<RenamedConnections>(640.0, 480.0);
    app.wait_for("text:acme").unwrap();
    assert_eq!(texts(&app, "Up"), 1);
    assert_eq!(texts(&app, "Available"), 0);
    assert_eq!(texts(&app, "Off"), 1);
    assert_eq!(texts(&app, "Turned off by sam"), 1);
}

// nsh limit (0.8.1), the minimal form of AgentApp's empty sheet: a Rust
// caller's children that a component places one by one (`children_each`,
// as the generated sidebar does) in a region made after mount (a `when`
// branch switched to, the sidebar's sheet as it folds) are not placed there;
// placed whole (`.child(props.children)`) they are. A JS caller's children
// are made again either way. AgentApp places its sidebar only once its place
// is known. This test holds the limit: when it fails, nsh
// places them and the workaround can go.

/// The switch, from the component around (AgentApp's sidebar context).
#[derive(Clone, Copy)]
struct Second(Signal<bool>);

#[derive(Debug, Clone, PartialEq, Props)]
struct TwoPlacesProps {
    #[prop(default)]
    each: Prop<bool>,
    children: Prop<Children>,
}

#[component]
fn TwoPlaces(props: TwoPlacesProps) -> impl IntoElement {
    let second = use_context::<Second>().expect("inside Around").0;
    let place = move |id: &'static str| {
        if untracked(|| props.each.get()) {
            view()
                .test_id(id)
                .children_each(props.children, |child, _| child.into_element())
        } else {
            view().test_id(id).child(props.children)
        }
    };
    when(move || second.get(), move || place("second")).otherwise(move || place("first"))
}

#[derive(Debug, Clone, PartialEq, Props)]
struct AroundProps {
    #[prop(default)]
    each: Prop<bool>,
}

#[component]
fn Around(props: AroundProps) -> impl IntoElement {
    let second = signal(false);
    provide_context(Second(second));
    view()
        .child(
            two_places()
                .each(props.each)
                .child(view().test_id("kid").h_4().child("Kid")),
        )
        .child(
            nsh_base::button()
                .test_id("switch")
                .on_press(move || second.set(true))
                .child("Switch"),
        )
}

#[component]
fn PlacedWhole() -> impl IntoElement {
    around()
}

#[component]
fn PlacedEach() -> impl IntoElement {
    around().each(true)
}

#[test]
fn nsh_limit_children_placed_one_by_one_are_not_placed_in_a_later_region() {
    let mut whole = desktop::<PlacedWhole>();
    whole.wait_for("id:first >> id:kid").unwrap();
    whole.press("id:switch").unwrap();
    whole.wait_for("id:second >> id:kid").unwrap();
    let mut each = desktop::<PlacedEach>();
    each.wait_for("id:first >> id:kid").unwrap();
    each.press("id:switch").unwrap();
    each.settle();
    assert_eq!(each.screen().count("id:kid").unwrap(), 0);
}

#[component]
fn WidePage() -> impl IntoElement {
    view().size_full().child(
        components::agent_app_page()
            .title(Some(SharedString::from("Settings")))
            .child(view().test_id("page-body").h_8().w_full()),
    )
}

#[test]
fn a_page_s_column_is_agentui_s_column_wide_and_centred() {
    // agentui's `max-w-column` (49rem): the column 784pt at most, its
    // padding 16pt in, centred in a wide window.
    let mut app = desktop_at::<WidePage>(1280.0, 800.0);
    app.wait_for("id:page-body").unwrap();
    let body = bounds_of(&app, "id:page-body");
    assert!((body.size.width.0 - (784.0 - 32.0)).abs() < 1.0, "{body:?}");
    let centre = body.origin.x.0 + body.size.width.0 / 2.0;
    assert!((centre - 640.0).abs() < 1.0, "{body:?}");
}

#[component]
fn PageWithTabs() -> impl IntoElement {
    view().size_full().child(
        ui::tabs().size_full().default_value("keys").child(
            components::agent_app_page()
                .title(Some(SharedString::from("Settings")))
                .tabs(
                    ui::tabs_list()
                        .variant(ui::TabsListVariant::Line)
                        .rule(true)
                        .accessibility_label(Some(SharedString::from("Settings views")))
                        .child(ui::tabs_trigger().value("keys").child(text("Keys")))
                        .child(ui::tabs_trigger().value("usage").child(text("Usage"))),
                )
                .child(ui::tabs_content().value("keys").child(text("Two keys")))
                .child(
                    ui::tabs_content()
                        .value("usage")
                        .child(text("No usage yet")),
                ),
        ),
    )
}

#[test]
fn page_tabs_align_first_tab_with_page_start() {
    let mut app = desktop_at::<PageWithTabs>(1000.0, 800.0);
    app.wait_for("text:Keys").unwrap();
    let title = bounds_of(&app, "role:header[Settings]");
    let list = bounds_of(&app, "role:tablist[Settings views]");
    let tab = bounds_of(&app, "role:tab[Keys]");
    let first = bounds_of(&app, "role:tab[Keys] >> text:Keys");
    assert!(
        (title.origin.x.0 - list.origin.x.0).abs() < 1.0,
        "list={list:?} title={title:?}"
    );
    assert!(
        (title.origin.x.0 - first.origin.x.0).abs() < 1.0,
        "tab={tab:?} first={first:?} title={title:?}"
    );
}

#[component]
fn Skippable() -> impl IntoElement {
    view().size_full().child(
        components::agent_app()
            .sidebar(|_: &components::SidebarAt| {
                ui::sidebar().child(
                    nsh_base::button()
                        .test_id("nav")
                        .accessibility_label("Projects")
                        .child("Projects"),
                )
            })
            .child(
                components::agent_app_header()
                    .title(Some(SharedString::from("Fix the slow deploy"))),
            )
            .child(view().test_id("thread").flex_1()),
    )
}

#[test]
fn the_skip_link_is_first_shows_while_focused_and_focuses_the_main_area() {
    // agentui's skip link: the first stop, heard but not seen until the
    // keyboard is on it, then at the window's top start; it sends the
    // focus to the main area, no stop of Tab otherwise.
    let mut app = desktop_at::<Skippable>(1280.0, 800.0);
    app.wait_for("id:thread").unwrap();
    let link = "id:agent-app-skip-link";
    assert_eq!(
        app.screen()
            .accessibility(Some(link))
            .unwrap()
            .unwrap()
            .name
            .as_str(),
        "Skip to main content"
    );
    // At rest a 1x1 unseen box; on the keyboard, its face shows at the
    // window's top start, over the page. The link itself is never raised
    // (nsh orders Tab by stacking), so the next stop is the sidebar's.
    let face = "id:agent-app-skip-link-face";
    assert!(bounds_of(&app, link).size.width.0 <= 1.0);
    assert_eq!(app.screen().count(face).unwrap(), 0);
    app.press_key("Tab").unwrap();
    let shown = bounds_of(&app, face);
    assert!(shown.size.width.0 > 40.0, "{shown:?}");
    assert!(
        (shown.origin.x.0 - 8.0).abs() < 1.0 && (shown.origin.y.0 - 8.0).abs() < 1.0,
        "{shown:?}"
    );
    let main = app.screen().id("id:agent-app-main").unwrap();
    app.press_key("Return").unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == main && format!("{c:?}") == "Focus"),
        "{:?}",
        app.screen().commands()
    );
    assert_eq!(app.screen().count(face).unwrap(), 0);
}

#[component]
fn TabOrder() -> impl IntoElement {
    let pressed = signal(false);
    view().size_full().child(
        components::agent_app()
            .sidebar(move |_: &components::SidebarAt| {
                ui::sidebar().child(
                    nsh_base::button()
                        .test_id("nav")
                        .accessibility_label("Projects")
                        .on_press(move || pressed.set(true))
                        .child("Projects"),
                )
            })
            .child(
                components::agent_app_header()
                    .title(Some(SharedString::from("Fix the slow deploy"))),
            )
            .child(view().test_id("thread").flex_1())
            .child(when(
                move || pressed.get(),
                || view().test_id("pressed").size_1(),
            )),
    )
}

#[test]
fn tab_goes_from_the_skip_link_to_the_sidebar_then_the_main_area() {
    // agentui's order: the skip link, the sidebar's controls, the main
    // area's (the DOM's). A raised skip link, or a lowered main area, put
    // the stops in another order (nsh orders Tab by stacking).
    let mut app = desktop_at::<TabOrder>(1280.0, 800.0);
    app.wait_for("id:thread").unwrap();
    let nav = app.screen().id("id:nav").unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("Tab").unwrap();
    // Return on the sidebar's button presses it.
    let _ = nav;
    app.press_key("Return").unwrap();
    app.settle();
    assert_eq!(
        app.screen().count("id:pressed").unwrap(),
        1,
        "the second stop is not the sidebar's"
    );
}

#[component]
fn PanelNoTrigger() -> impl IntoElement {
    let open = signal(true);
    view().size_full().child(
        components::agent_app()
            .sidebar(|_: &components::SidebarAt| {
                ui::sidebar().child(view().test_id("nav").h_8().child("Projects"))
            })
            .child(
                components::agent_app_panels()
                    .title("Files")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .panel(move |_: &components::PanelAt| {
                        nsh_base::button()
                            .test_id("done")
                            .accessibility_label("Done")
                            .focus_visible(|s| s.opacity(0.5))
                            .on_press(move || open.set(false))
                            .child("Done")
                    })
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Fix the slow deploy"))),
                    )
                    .child(view().test_id("thread").flex_1()),
            ),
    )
}

#[test]
fn a_panel_closing_with_the_focus_and_no_trigger_gives_it_to_the_main_area() {
    // agentui's `returnFrom`: the trigger, else `#agent-app-main`.
    let mut app = desktop_at::<PanelNoTrigger>(1280.0, 800.0);
    app.wait_for("id:done").unwrap();
    app.settle();
    let focused =
        |app: &Headless| app.screen().view_style("id:done").unwrap().unwrap().opacity == 0.5;
    for _ in 0..20 {
        if focused(&app) {
            break;
        }
        app.press_key("Tab").unwrap();
    }
    assert!(focused(&app), "Tab never reached the panel's button");
    let main = app.screen().id("id:agent-app-main").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for_gone("id:done", std::time::Duration::from_secs(5))
        .unwrap();
    assert!(
        app.screen()
            .commands()
            .iter()
            .any(|(id, c)| *id == main && format!("{c:?}") == "Focus"),
        "the main area was not focused"
    );
}

fn pad_folded<C: Component<Props = ()>>(
    width: f32,
    height: f32,
    division: Option<(f32, f32, f32, f32)>,
) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Pad;
    config.environment.os = nsh_core::platform::Os::Ios;
    config.viewport = Size::new(px(width), px(height));
    if let Some((x, y, w, h)) = division {
        config.environment.reserved_regions =
            nsh_core::platform::ReservedRegions::new([nsh_core::platform::ReservedRegion::new(
                nsh_core::platform::ReservedRegionKind::Division,
                Bounds::new(Point::new(px(x), px(y)), Size::new(px(w), px(h))),
            )]);
    }
    let mut app = Headless::start(config).expect("the engine starts");
    app.settle();
    app
}

#[component]
fn BookApp() -> impl IntoElement {
    let open = signal(false);
    view().size_full().child(
        components::agent_app()
            .rail(|_: &components::RailMode| {
                components::agent_app_rail().label("Areas").child(
                    components::agent_app_rail_item()
                        .icon(ui::IconName::Folder01)
                        .label("Projects")
                        .current(true),
                )
            })
            .sidebar(|_: &components::SidebarAt| {
                components::agent_app_sidebar().projects(Some(
                    vec![components::AppSidebarProject {
                        id: "app".into(),
                        path: "~/code/app".into(),
                        ..Default::default()
                    }]
                    .into(),
                ))
            })
            .child(
                components::agent_app_panels()
                    .title("Preview")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .min_size(400.0)
                    .actions(|_: &components::ActionsPlace| components::agent_app_panel_expand())
                    .panel(|_: &components::PanelAt| view().test_id("preview-body").flex_1())
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Review app")))
                            .actions(|_: &components::ActionsPlace| {
                                components::agent_app_panel_trigger()
                            }),
                    )
                    .child(view().test_id("thread").flex_1()),
            ),
    )
}

#[test]
fn book_layout_pins_sidebar_to_first_screen_and_splits_for_open_panel() {
    let mut app = pad_folded::<BookApp>(1102.0, 694.0, Some((540.0, 0.0, 22.0, 694.0)));
    app.wait_for("id:thread").unwrap();
    app.settle();
    // Pinned sidebar fills the first screen up to the second screen's inset card.
    let main = bounds_of(&app, "role:group[Main]");
    assert_eq!(main.origin.x.0, 570.0, "{main:?}");
    assert_eq!(main.origin.x.0 + main.size.width.0, 1094.0, "{main:?}");
    let row = bounds_of(
        &app,
        "role:navigation[Projects and conversations] >> role:button[app]",
    );
    assert_eq!(row.origin.x.0 + row.size.width.0, 532.0, "{row:?}");
    assert_eq!(
        app.screen().count("role:button[Toggle Sidebar]").unwrap(),
        0
    );
    // Ctrl+B keeps the pinned sidebar open.
    app.press_key("ctrl+b").unwrap();
    app.settle();
    assert_eq!(bounds_of(&app, "role:group[Main]").origin.x.0, 570.0);
    // Opening the panel splits main on the first screen and the panel on the second.
    app.press("role:button[Preview]").unwrap();
    app.wait_for("id:preview-body").unwrap();
    app.settle();
    let pane = bounds_of(&app, "id:agent-app-panel");
    assert_eq!(pane.origin.x.0, 570.0, "{pane:?}");
    assert_eq!(pane.origin.x.0 + pane.size.width.0, 1094.0, "{pane:?}");
    let main_panel = bounds_of(&app, "id:agent-app-main-panel");
    assert_eq!(
        main_panel.origin.x.0 + main_panel.size.width.0,
        532.0,
        "{main_panel:?}"
    );
    assert_eq!(app.screen().count("role:button[Expand]").unwrap(), 0);
    assert_eq!(app.screen().count("role:dialog").unwrap(), 0);
}

#[component]
fn TabletopApp() -> impl IntoElement {
    view().size_full().child(
        components::agent_app()
            .sidebar(|_: &components::SidebarAt| components::agent_app_sidebar())
            .child(
                view()
                    .flex_1()
                    .min_h_0()
                    .child(view().test_id("conversation").flex_1().min_h_0())
                    .child(components::agent_app_dock().child(view().test_id("composer").h_12())),
            ),
    )
}

#[test]
fn tabletop_layout_places_dock_on_bottom_screen_below_the_hinge() {
    let mut app = pad_folded::<TabletopApp>(880.0, 690.0, Some((0.0, 334.0, 880.0, 22.0)));
    app.wait_for("id:composer").unwrap();
    // Wait a couple of frames for async measure() in AgentAppDock to settle.
    for _ in 0..5 {
        app.settle();
    }
    let dock = bounds_of(&app, "id:agent-app-dock");
    let conversation = bounds_of(&app, "id:conversation");
    let composer = bounds_of(&app, "id:composer");
    assert!((dock.origin.y.0 - 334.0).abs() <= 1.0, "{dock:?}");
    assert!(
        conversation.origin.y.0 + conversation.size.height.0 <= 334.0,
        "{conversation:?}"
    );
    assert_eq!(composer.origin.y.0, 334.0 + 22.0 + 12.0, "{composer:?}");
}

#[component]
fn SystemRowApp() -> impl IntoElement {
    let open = signal(true);
    view().size_full().child(
        components::agent_app()
            .titlebar_insets(Some(components::AgentAppTitlebarInsets {
                top: Some(8.0),
                end: Some(120.0),
                height: Some(52.0),
                inset: None,
                bottom: None,
            }))
            .sidebar(|_: &components::SidebarAt| components::agent_app_sidebar())
            .child(
                components::agent_app_panels()
                    .title("Preview")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .min_size(400.0)
                    .bar(false)
                    .panel(|_: &components::PanelAt| {
                        view()
                            .flex_1()
                            .min_h_0()
                            .child(components::agent_app_panel_tab_bar().content(
                                |_: &components::ActionsPlace| {
                                    view()
                                        .test_id("custom-bar")
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .child(components::agent_app_panel_expand())
                                        .child(components::agent_app_panel_close())
                                },
                            ))
                            .child(view().test_id("panel-body").flex_1())
                    })
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Review app")))
                            .actions(|_: &components::ActionsPlace| {
                                components::agent_app_panel_trigger()
                            }),
                    )
                    .child(view().test_id("thread").flex_1()),
            ),
    )
}

#[test]
fn expanded_sheet_places_custom_panel_bar_in_host_system_row() {
    let mut app = pad_folded::<SystemRowApp>(768.0, 1024.0, None);
    app.wait_for("id:custom-bar").unwrap();
    app.settle();
    assert_eq!(app.screen().count("id:agent-app-panel-row").unwrap(), 0);
    app.press("role:button[Expand]").unwrap();
    app.wait_for("id:agent-app-panel-row").unwrap();
    app.settle();
    let row = bounds_of(&app, "id:agent-app-panel-row");
    assert_eq!(row.origin.y.0, 8.0, "{row:?}");
    assert_eq!(row.size.height.0, 44.0, "{row:?}");
    assert_eq!(
        app.screen()
            .count("id:agent-app-panel-row >> id:custom-bar")
            .unwrap(),
        1
    );
    let collapse = bounds_of(&app, "role:button[Collapse]");
    assert!(
        collapse.origin.x.0 + collapse.size.width.0 <= 648.0,
        "{collapse:?}"
    );
    app.press("role:button[Collapse]").unwrap();
    app.settle();
    assert_eq!(app.screen().count("id:agent-app-panel-row").unwrap(), 0);
}

#[component]
fn TitlebarCustomBarApp() -> impl IntoElement {
    let open = signal(true);
    view().size_full().child(
        components::agent_app()
            .titlebar(true)
            .sidebar(|_: &components::SidebarAt| components::agent_app_sidebar())
            .child(
                components::agent_app_panels()
                    .title("Preview")
                    .open(open)
                    .on_open_change(move |o: &bool| open.set(*o))
                    .min_size(400.0)
                    .bar(false)
                    .panel(|_: &components::PanelAt| {
                        view()
                            .flex_1()
                            .min_h_0()
                            .child(components::agent_app_panel_tab_bar().content(
                                |_: &components::ActionsPlace| {
                                    view()
                                        .test_id("custom-bar")
                                        .flex_1()
                                        .h_full()
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .child(components::agent_app_panel_expand())
                                        .child(components::agent_app_panel_close())
                                },
                            ))
                            .child(view().test_id("panel-body").flex_1())
                    })
                    .child(
                        components::agent_app_header()
                            .title(Some(SharedString::from("Review app")))
                            .actions(|_: &components::ActionsPlace| {
                                components::agent_app_panel_trigger()
                            }),
                    )
                    .child(view().test_id("thread").flex_1()),
            ),
    )
}

#[test]
fn titlebar_hosts_custom_panel_bar_over_docked_panel() {
    let mut app = desktop_at::<TitlebarCustomBarApp>(1280.0, 900.0);
    app.wait_for("id:agent-app-titlebar >> id:custom-bar")
        .unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .count("id:agent-app-panel >> id:custom-bar")
            .unwrap(),
        0
    );
    assert_eq!(
        app.screen()
            .count("id:agent-app-header >> role:button[Preview]")
            .unwrap(),
        0
    );
    let bar = bounds_of(&app, "id:custom-bar");
    let titlebar = bounds_of(&app, "id:agent-app-titlebar");
    assert_eq!(bar.size.height.0, titlebar.size.height.0, "{bar:?}");
    app.press("role:button[Expand]").unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .count("id:agent-app-titlebar >> id:custom-bar")
            .unwrap(),
        1
    );
    assert_eq!(app.screen().count("id:agent-app-header").unwrap(), 0);
}

#[component]
fn CollapsedInsetVariant() -> impl IntoElement {
    let open = signal(true);
    view().size_full().child(
        ui::sidebar_provider()
            .open(move || Some(open.get()))
            .on_open_change(move |v: &bool| open.set(*v))
            .child(ui::sidebar().variant(ui::SidebarVariant::Inset))
            .child(
                ui::sidebar_inset().test_id("inset").child(
                    nsh_base::button()
                        .test_id("toggle")
                        .on_press(move || open.set(!open.get()))
                        .child("Toggle"),
                ),
            ),
    )
}

#[test]
fn sidebar_inset_gets_ml_2_when_collapsed() {
    let mut app = desktop::<CollapsedInsetVariant>();
    app.wait_for("id:inset").unwrap();
    app.settle();
    let expanded = bounds_of(&app, "id:inset");
    assert_eq!(expanded.origin.x.0, 256.0, "{expanded:?}");
    app.press("id:toggle").unwrap();
    app.settle();
    let collapsed = bounds_of(&app, "id:inset");
    assert_eq!(collapsed.origin.x.0, 8.0, "{collapsed:?}");
}

#[component]
fn SidebarMenuPeerAndHas() -> impl IntoElement {
    use agentui::ui::sidebar::SidebarMenuButtonSize;
    let active = signal(false);
    view().size_full().child(
        ui::sidebar_provider().child(
            ui::sidebar().child(
                ui::sidebar_menu()
                    .child(
                        ui::sidebar_menu_item().test_id("item-plain").child(
                            ui::sidebar_menu_button()
                                .test_id("btn-plain")
                                .child(view().test_id("inner-plain").flex_1().h_4()),
                        ),
                    )
                    .child(
                        ui::sidebar_menu_item()
                            .test_id("item-default")
                            .child(
                                ui::sidebar_menu_button()
                                    .test_id("btn-default")
                                    .is_active(active)
                                    .child(view().test_id("inner-default").flex_1().h_4()),
                            )
                            .child(ui::sidebar_menu_action().test_id("act-default").child("…"))
                            .child(ui::sidebar_menu_badge().test_id("badge-default").child("5")),
                    )
                    .child(
                        ui::sidebar_menu_item()
                            .test_id("item-sm")
                            .child(
                                ui::sidebar_menu_button()
                                    .test_id("btn-sm")
                                    .size(SidebarMenuButtonSize::Sm)
                                    .child("Small"),
                            )
                            .child(ui::sidebar_menu_action().test_id("act-sm").child("…"))
                            .child(ui::sidebar_menu_badge().test_id("badge-sm").child("2")),
                    )
                    .child(
                        ui::sidebar_menu_item()
                            .test_id("item-lg")
                            .child(
                                ui::sidebar_menu_button()
                                    .test_id("btn-lg")
                                    .size(SidebarMenuButtonSize::Lg)
                                    .child("Large"),
                            )
                            .child(ui::sidebar_menu_action().test_id("act-lg").child("…"))
                            .child(ui::sidebar_menu_badge().test_id("badge-lg").child("9")),
                    )
                    .child(
                        nsh_base::button()
                            .test_id("set-active")
                            .on_press(move || active.set(true))
                            .child("Activate"),
                    ),
            ),
        ),
    )
}

#[test]
fn sidebar_menu_item_peer_and_group_has_styles() {
    // Distinguish `sidebar-accent-foreground` from `sidebar-foreground` so peer color changes are observable.
    let json = agentui::theme::THEME_JSON.replace(
        "\"sidebar-accent-foreground\": \"oklch(0.205 0 0)\"",
        "\"sidebar-accent-foreground\": \"#cc2222\"",
    );
    assert_ne!(json, agentui::theme::THEME_JSON);
    let theme = nsh_base::Theme::from_json(&json).unwrap();
    let root = nsh_testing::windowed_root::<SidebarMenuPeerAndHas>().tokens(theme.into_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:act-lg").unwrap();
    app.settle();
    // `group-has-data-[sidebar=menu-action]/menu-item:pr-8`: inner child narrows by 24pt (32 - 8).
    let plain = bounds_of(&app, "id:inner-plain");
    let with_action = bounds_of(&app, "id:inner-default");
    assert!(
        ((plain.size.width.0 - with_action.size.width.0) - 24.0).abs() < 1.0,
        "plain={plain:?}, with_action={with_action:?}"
    );
    // `peer-data-[size=...]/menu-button:top-*` on both SidebarMenuAction and SidebarMenuBadge.
    let item_sm = bounds_of(&app, "id:item-sm");
    let act_sm = bounds_of(&app, "id:act-sm");
    let badge_sm = bounds_of(&app, "id:badge-sm");
    assert!((act_sm.origin.y.0 - item_sm.origin.y.0 - 2.0).abs() < 0.5);
    assert!((badge_sm.origin.y.0 - item_sm.origin.y.0 - 2.0).abs() < 0.5);

    let item_def = bounds_of(&app, "id:item-default");
    let act_def = bounds_of(&app, "id:act-default");
    assert!((act_def.origin.y.0 - item_def.origin.y.0 - 4.0).abs() < 0.5);

    let item_lg = bounds_of(&app, "id:item-lg");
    let act_lg = bounds_of(&app, "id:act-lg");
    let badge_lg = bounds_of(&app, "id:badge-lg");
    assert!((act_lg.origin.y.0 - item_lg.origin.y.0 - 12.0).abs() < 0.5);
    assert!((badge_lg.origin.y.0 - item_lg.origin.y.0 - 12.0).abs() < 0.5);

    // `peer-hover/menu-button:text-sidebar-accent-foreground` & `peer-data-active/menu-button:...`.
    let rest_act = app
        .screen()
        .span_style("id:act-default >> text:…")
        .unwrap()
        .color;
    let rest_badge = app
        .screen()
        .span_style("id:badge-default >> text:5")
        .unwrap()
        .color;
    app.hover("id:btn-default").unwrap();
    app.settle();
    let hover_act = app
        .screen()
        .span_style("id:act-default >> text:…")
        .unwrap()
        .color;
    let hover_badge = app
        .screen()
        .span_style("id:badge-default >> text:5")
        .unwrap()
        .color;
    assert_ne!(
        hover_act, rest_act,
        "peer-hover should recolor SidebarMenuAction"
    );
    assert_eq!(hover_act, hover_badge);
    // Unhover and activate peer: `peer-data-active/menu-button` keeps accent foreground on badge.
    app.hover("id:btn-plain").unwrap();
    app.press("id:set-active").unwrap();
    app.settle();
    let active_badge = app
        .screen()
        .span_style("id:badge-default >> text:5")
        .unwrap()
        .color;
    assert_ne!(
        active_badge, rest_badge,
        "peer-data-active should recolor SidebarMenuBadge"
    );
    assert_eq!(active_badge, hover_badge);
}

#[component]
fn SidebarTouchActions() -> impl IntoElement {
    let clicks = signal(0u32);
    view().size_full().child(
        ui::sidebar_provider().child(
            ui::sidebar()
                .collapsible(SidebarCollapsible::None)
                .child(
                    ui::sidebar_group()
                        .child(ui::sidebar_group_label().child("Group"))
                        .child(
                            ui::sidebar_group_action()
                                .test_id("group-action")
                                .on_press(move || clicks.update(|n| *n += 1))
                                .child("+"),
                        )
                        .child(
                            ui::sidebar_menu().child(
                                ui::sidebar_menu_item()
                                    .child(ui::sidebar_menu_button().child("Item"))
                                    .child(
                                        ui::sidebar_menu_action()
                                            .test_id("menu-action")
                                            .on_press(move || clicks.update(|n| *n += 1))
                                            .child("…"),
                                    ),
                            ),
                        ),
                )
                .child(text(move || format!("clicks={}", clicks.get())).test_id("clicks")),
        ),
    )
}

#[test]
fn sidebar_actions_work_on_touch_and_desktop() {
    let root = nsh_testing::windowed_root::<SidebarTouchActions>()
        .tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Phone;
    config.environment.os = nsh_core::platform::Os::Ios;
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:menu-action").unwrap();
    app.press("id:group-action").unwrap();
    app.press("id:menu-action").unwrap();
    app.wait_for("text:clicks=2").unwrap();
}

#[component]
fn BesideToSheet() -> impl IntoElement {
    let sheet = signal(false);
    view().size_full().child(
        ui::sidebar_provider()
            .sheet(sheet)
            .child(ui::sidebar().child(
                ui::sidebar_content().child(view().test_id("sidebar-kid").h_8().child("Inbox")),
            ))
            .child(
                ui::sidebar_inset()
                    .child(
                        nsh_base::button()
                            .test_id("to-sheet")
                            .on_press(move || sheet.set(true))
                            .child("Sheet"),
                    )
                    .child(ui::sidebar_trigger().test_id("trigger")),
            ),
    )
}

#[test]
fn sidebar_switching_from_beside_to_sheet_keeps_children() {
    let mut app = desktop::<BesideToSheet>();
    app.wait_for("id:sidebar-kid").unwrap();
    app.settle();
    app.press("id:to-sheet").unwrap();
    app.settle();
    app.press("id:trigger").unwrap();
    app.wait_for("id:sidebar-kid").unwrap();
    app.settle();
    assert!(app.screen().shows("Inbox"));
}

#[component]
fn ShellWindowTest() -> impl IntoElement {
    components::agent_app_window()
        .id("shell-window-test")
        .title("Shell Window")
        .default_size(size(px(800.0), px(600.0)))
        .child(view().test_id("window-body").child("Inside shell window"))
}

#[test]
fn agent_app_window_renders_content_in_hidden_titlebar_window() {
    let root = Root::of::<ShellWindowTest>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:window-body").unwrap();
    assert!(app.screen().shows("Inside shell window"));
}

#[component]
fn FoldProviderTest() -> impl IntoElement {
    let mounted = signal(true);
    let last = signal(SharedString::from("none"));
    view()
        .p_4()
        .gap_2()
        .child(
            components::fold_provider()
                .default_value(components::FoldChoices(vec![("alpha".into(), false)]))
                .on_value_change(move |choices: &components::FoldChoices| {
                    let s = choices
                        .0
                        .iter()
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect::<Vec<_>>()
                        .join(",");
                    last.set(s.into());
                })
                .child(
                    nsh_base::button()
                        .test_id("toggle-mount")
                        .on_press(move || mounted.set(!mounted.get_untracked()))
                        .child("Toggle mount"),
                )
                .child(when(move || mounted.get(), fold_probe)),
        )
        .child(text(move || last.get()).test_id("last-choices"))
}

#[component]
fn FoldProbe() -> impl IntoElement {
    let store = agentui::shell::fold::use_fold_store();
    let open = move || store.open("alpha", true);
    view()
        .child(
            nsh_base::button()
                .test_id("toggle-fold")
                .on_press(move || store.set("alpha", !open()))
                .child(text(move || if open() { "Close" } else { "Open" })),
        )
        .child(when(open, || text("Alpha body").test_id("alpha-body")))
}

#[test]
fn fold_provider_retains_choices_across_unmounts_and_emits_changes() {
    let mut app = start::<FoldProviderTest>();
    app.wait_for("id:toggle-fold").unwrap();
    assert_eq!(app.screen().count("id:alpha-body").unwrap(), 0);
    app.press("id:toggle-fold").unwrap();
    app.wait_for("id:alpha-body").unwrap();
    assert!(app.screen().shows("alpha=true"));
    app.press("id:toggle-mount").unwrap();
    app.settle();
    assert_eq!(app.screen().count("id:alpha-body").unwrap(), 0);
    app.press("id:toggle-mount").unwrap();
    app.wait_for("id:alpha-body").unwrap();
}

#[component]
fn ConversationRowTest() -> impl IntoElement {
    let picked = signal(SharedString::from("none"));
    let conv = components::AppConversation {
        id: "run".into(),
        title: "Review app".into(),
        status: Some(ConversationStatusMarkStatus::Running),
        ..Default::default()
    };
    view()
        .w(px(300.0))
        .p_4()
        .gap_2()
        .child(
            components::agent_app_conversation_row()
                .conversation(conv)
                .has_menu(true)
                .menu(
                    ui::dropdown_menu_item()
                        .on_press(move || picked.set("renamed".into()))
                        .child("Rename"),
                )
                .on_select(move |t: &components::AppTarget| {
                    picked.set(t.conversation.clone().unwrap_or_default());
                }),
        )
        .child(text(move || picked.get()).test_id("row-picked"))
}

#[test]
fn agent_app_conversation_row_reveals_menu_on_hover_and_selects() {
    let mut app = desktop::<ConversationRowTest>();
    app.wait_for("id:sidebar-row:run").unwrap();
    assert_eq!(
        app.screen()
            .count("role:button[More for Review app]")
            .unwrap(),
        0
    );
    app.hover("role:button[Review app · Running]").unwrap();
    app.settle();
    assert_eq!(
        app.screen()
            .count("role:button[More for Review app]")
            .unwrap(),
        1
    );
    app.press("role:button[More for Review app]").unwrap();
    app.wait_for("role:menuitem[Rename]").unwrap();
    app.press("role:menuitem[Rename]").unwrap();
    app.wait_for("text:renamed").unwrap();
}

#[component]
fn SidebarTitleBarAndPhoneSheetTest() -> impl IntoElement {
    let open = signal(false);
    view()
        .size_full()
        .child(
            ui::sidebar_title_bar()
                .test_id("tb")
                .height(Some(44.0))
                .start(Some(72.0))
                .child(text("Workspace")),
        )
        .child(
            nsh_base::button()
                .test_id("open-sheet")
                .on_press(move || open.set(true))
                .child("Open"),
        )
        .child(
            ui::phone_sheet()
                .open(move || Some(open.get()))
                .on_open_change(move |o: &bool| open.set(*o))
                .title(Some("Details".into()))
                .detents(vec!["medium".into(), "large".into()])
                .child(text("Sheet body")),
        )
}

#[test]
fn sidebar_title_bar_and_phone_sheet_render_and_dismiss() {
    let mut app = desktop::<SidebarTitleBarAndPhoneSheetTest>();
    app.wait_for("id:tb").unwrap();
    let bar = app.screen().layout("id:tb").unwrap().unwrap().bounds;
    assert_eq!(bar.size.height.0, 44.0);
    app.press("id:open-sheet").unwrap();
    app.wait_for("role:dialog[Details]").unwrap();
    assert!(app.screen().shows("Sheet body"));
    app.press_key("escape").unwrap();
    app.settle();
    assert_eq!(app.screen().count("role:dialog[Details]").unwrap(), 0);
}

#[test]
fn status_mark_and_skeletons_expose_part_test_ids() {
    let mut app = start::<Marks>();
    app.wait_for("id:tone:neutral:shape").unwrap();
    assert_eq!(app.screen().count("id:busy:spinner").unwrap(), 1);
    assert_eq!(app.screen().count("id:busy:shape").unwrap(), 0);

    let mut skel = start::<Skeletons>();
    skel.wait_for("id:conversation:bubble").unwrap();
    assert_eq!(
        skel.screen().count("id:conversation:lines:line:0").unwrap(),
        1
    );
    assert_eq!(
        skel.screen().count("id:conversation:lines:line:2").unwrap(),
        1
    );
    assert_eq!(skel.screen().count("id:lines:line:0").unwrap(), 1);
}
