//! agentui's popups from Rust, headless: a Popover's dialog is named by its
//! Title and described by its Description (on a phone, nsh-base's sheet
//! named by the Title), a HoverCard follows a controlled `open`, and a
//! Tooltip held by its trigger makes its content only while shown.

use std::time::Duration;

use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn config<C: Component<Props = ()>>(idiom: Idiom) -> EngineConfig {
    let root = if idiom == Idiom::Desktop {
        nsh_testing::windowed_root::<C>()
    } else {
        Root::of::<C>()
    }
    .tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.os = if idiom == Idiom::Desktop {
        Os::MacOs
    } else {
        Os::Ios
    };
    config
}

fn start<C: Component<Props = ()>>(idiom: Idiom) -> Headless {
    Headless::start(config::<C>(idiom)).expect("the engine starts")
}

#[component]
fn TopDrawer() -> impl IntoElement {
    ui::drawer()
        .default_open(true)
        .show_swipe_handle(true)
        .swipe_direction(ui::DrawerSwipeDirection::Up)
        .child(view().test_id("top-body").h_8().child("Notes"))
}

#[test]
fn top_drawer_places_handle_below_content() {
    let mut app = start::<TopDrawer>(Idiom::Desktop);
    app.wait_for("id:top-body").unwrap();
    let body = app.screen().layout("id:top-body").unwrap().unwrap().bounds;
    let handle = app
        .screen()
        .layout("id:drawer-top-handle")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(handle.origin.y >= body.origin.y + body.size.height);
}

#[component]
fn EditorPopover() -> impl IntoElement {
    view().p_4().child(
        ui::popover()
            .trigger(nsh_base::button().child("Edit"))
            .child(text("Name"))
            .child(nsh_core::element::input().test_id("editor")),
    )
}

#[test]
fn popover_focuses_first_field() {
    let mut app = start::<EditorPopover>(Idiom::Desktop);
    app.wait_for("role:button[Edit]").unwrap();
    app.press("role:button[Edit]").unwrap();
    app.wait_for("id:editor").unwrap();
    app.press_key("a").unwrap();
    assert_eq!(app.screen().input_text("id:editor").unwrap(), Some("a"));
}

#[component]
fn ExplicitFocus() -> impl IntoElement {
    let second = element_ref();
    ui::popover()
        .trigger(nsh_base::button().child("Edit"))
        .on_open(move || second.focus())
        .child(nsh_core::element::input().test_id("first"))
        .child(
            nsh_core::element::input()
                .element_ref(&second)
                .test_id("second"),
        )
}

#[test]
fn popover_respects_explicit_initial_focus() {
    let mut app = start::<ExplicitFocus>(Idiom::Desktop);
    app.wait_for("role:button[Edit]").unwrap();
    app.press("role:button[Edit]").unwrap();
    app.wait_for("id:second").unwrap();
    app.press_key("a").unwrap();
    assert_eq!(app.screen().input_text("id:second").unwrap(), Some("a"));
}

#[component]
fn FloatingSurfaces() -> impl IntoElement {
    use agentui::components::{composer_select, composer_select_content, composer_select_trigger};
    // Resolve the reference in the same appearance as the mounted popup.
    let sample = || {
        view()
            .test_id("sample")
            .size_4()
            .style_with(|s| s.shadow(agentui::theme::shadow::FLOAT.layers()))
    };
    view()
        .p_4()
        .child(
            ui::popover()
                .trigger(nsh_base::button().test_id("details").child("Details"))
                .test_id(Some("surface".into()))
                .child(sample()),
        )
        .child(
            composer_select()
                .child(
                    composer_select_trigger()
                        .test_id(Some("mode".into()))
                        .child("Mode"),
                )
                .child(
                    composer_select_content()
                        .title("Mode")
                        .test_id(Some("surface".into()))
                        .child(sample()),
                ),
        )
}

#[test]
fn floating_surfaces_include_the_theme_hairline_and_elevation() {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    for trigger in ["id:details", "id:mode"] {
        let mut app = start::<FloatingSurfaces>(Idiom::Desktop);
        app.wait_for(trigger).unwrap();
        let shadows = Arc::new(Mutex::new(HashMap::new()));
        let painted = shadows.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let nsh_core::MountItem::ViewStyle { id, style } = item
                    && let Some(fx) = &style.effects
                {
                    painted.lock().unwrap().insert(*id, fx.box_shadows.clone());
                }
            }
        });
        app.press(trigger).unwrap();
        app.wait_for("id:sample").unwrap();
        app.settle();
        let screen = app.screen();
        let map = shadows.lock().unwrap();
        let layers = &map[&screen.id("id:surface").unwrap()];
        assert_eq!(layers, &map[&screen.id("id:sample").unwrap()], "{trigger}");
        assert!(
            layers
                .iter()
                .any(|s| s.spread == px(1.0) && s.blur == px(0.0))
        );
    }
}

#[component]
fn Popovers() -> impl IntoElement {
    let card = signal(false);
    view()
        .p_4()
        .gap_2()
        .child(
            ui::popover()
                .trigger(nsh_base::button().child(text("Run details")))
                .child(
                    ui::popover_header()
                        .child(ui::popover_title().text("Run details"))
                        .child(ui::popover_description().text("Finished using three tools.")),
                ),
        )
        .child(
            nsh_base::button()
                .test_id("card")
                .on_press(move || card.set(true))
                .child("Show card"),
        )
        .child(
            ui::hover_card()
                .open(move || Some(card.get()))
                .trigger(nsh_base::button().child(text("sam")))
                .child(text("Owner of this workspace.")),
        )
}

#[test]
fn a_popover_dialog_is_named_and_described() {
    let mut app = start::<Popovers>(Idiom::Desktop);
    app.wait_for("role:button[Run details]").unwrap();
    app.press("role:button[Run details]").unwrap();
    app.wait_for("role:dialog[Run details]").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    let dialog = app
        .screen()
        .accessibility(Some("role:dialog[Run details]"))
        .unwrap()
        .unwrap();
    assert_eq!(
        dialog.description.as_deref(),
        Some("Finished using three tools.")
    );
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:dialog[Run details]", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn a_popover_is_a_sheet_named_by_its_title_on_a_phone() {
    let mut app = start::<Popovers>(Idiom::Phone);
    app.wait_for("role:button[Run details]").unwrap();
    app.press("role:button[Run details]").unwrap();
    app.wait_for("role:dialog[Run details]").unwrap();
    app.wait_for("label:Resize sheet").unwrap();
}

#[test]
fn a_hover_card_follows_a_controlled_open() {
    let mut app = start::<Popovers>(Idiom::Desktop);
    app.wait_for("id:card").unwrap();
    assert_eq!(
        app.screen().count("text:Owner of this workspace.").unwrap(),
        0
    );
    app.press("id:card").unwrap();
    app.wait_for("text:Owner of this workspace.").unwrap();
}

#[component]
fn Menus() -> impl IntoElement {
    let chosen = signal(SharedString::from(""));
    view()
        .p_4()
        .gap_2()
        .child(
            ui::dropdown_menu()
                .trigger(nsh_base::button().test_id("trigger").child(text("Actions")))
                .child(
                    ui::dropdown_menu_item()
                        .on_press(move || chosen.set("copy".into()))
                        .child("Copy"),
                )
                .child(ui::dropdown_menu_item().disabled(true).child("Unavailable")),
        )
        .child(text(move || format!("Chosen: {}", chosen.get())))
}

#[test]
fn a_dropdown_menu_opens_from_its_trigger_and_chooses() {
    let mut app = start::<Menus>(Idiom::Desktop);
    app.wait_for("text:Chosen: ").unwrap();
    app.wait_for("id:trigger").unwrap();
    app.press("id:trigger").unwrap();
    app.wait_for("role:menuitem[Copy]").unwrap();
    assert!(!app.screen().enabled("role:menuitem[Unavailable]").unwrap());
    app.press("role:menuitem[Copy]").unwrap();
    app.wait_for("text:Chosen: copy").unwrap();
    app.wait_for_gone("role:menuitem[Copy]", Duration::from_secs(1))
        .unwrap();
}

#[component]
fn HeldTooltips() -> impl IntoElement {
    view()
        .p_4()
        .gap_2()
        .child(
            ui::button()
                .test_id("copied")
                .tooltip(ui::tooltip().open(true).child("Copied"))
                .child("Copy"),
        )
        .child(
            ui::button()
                .test_id("resting")
                .tooltip(ui::tooltip().child("Not yet shown"))
                .child("Save"),
        )
        .child(
            ui::button()
                .test_id("off")
                .tooltip(ui::tooltip().open(true).disabled(true).child("Never shown"))
                .child("Share"),
        )
}

#[test]
fn a_held_tooltip_makes_its_content_only_while_shown() {
    let mut app = start::<HeldTooltips>(Idiom::Desktop);
    app.wait_for("Copied").unwrap();
    let screen = app.screen();
    assert!(!screen.texts().contains(&"Not yet shown"));
    assert!(!screen.texts().contains(&"Never shown"));
}

#[component]
fn ReopenedTooltip() -> impl IntoElement {
    let open = signal(true);
    // press() settles even a manual clock through native animations.
    // Close between driver steps so we can inspect the exit mid-frame.
    set_timeout(Duration::from_millis(400), move || open.set(false));
    view()
        .p_4()
        .child(text(move || if open.get() { "Open" } else { "Closing" }))
        .gap_2()
        .child(
            nsh_base::button()
                .test_id("toggle")
                .on_press(move || open.set(!open.get_untracked()))
                .child(text("Toggle")),
        )
        .child(
            view().test_id("anchor").child(text("Anchor")).tooltip(
                ui::tooltip()
                    .open(move || Some(open.get()))
                    .child(text("Hint words")),
            ),
        )
}

/// A tooltip's content is there each time it shows, not only the first.
#[test]
fn a_tooltip_shows_its_content_again_when_reopened() {
    let mut config = config::<ReopenedTooltip>(Idiom::Desktop);
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:Hint words").unwrap();
    app.wait_for("text:Closing").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(app.screen().count("text:Hint words").unwrap(), 1);
    app.wait_for_gone("text:Hint words", Duration::from_millis(150))
        .unwrap();
    app.press("id:toggle").unwrap();
    app.wait_for("text:Hint words").unwrap();
    app.press("id:toggle").unwrap();
    app.press("id:toggle").unwrap();
    app.wait_for("text:Hint words").unwrap();
}

#[component]
fn RichTooltipInk() -> impl IntoElement {
    view()
        .p_4()
        .gap_2()
        .child(
            ui::button()
                .test_id("quote")
                .tooltip(
                    ui::tooltip().open(Some(true)).child(
                        view()
                            .child(
                                ui::text()
                                    .child("the ")
                                    .child(agentui::components::search_mark().child("cache"))
                                    .child(" key"),
                            )
                            .child(
                                ui::text()
                                    .tone(ui::TextTone::Muted)
                                    .child("From the answer"),
                            ),
                    ),
                )
                .child("Quote"),
        )
        .child(ui::text().child("Outside the hints"))
}

/// Text and inline SearchMark inside a Tooltip share its inverted surface ink
/// in light and dark modes, while muted text fades that inverse ink.
#[test]
fn tooltip_text_and_search_mark_share_inverted_ink() {
    for scheme in [
        nsh_core::platform::ColorScheme::Light,
        nsh_core::platform::ColorScheme::Dark,
    ] {
        let root = nsh_testing::windowed_root::<RichTooltipInk>()
            .tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.idiom = Idiom::Desktop;
        config.environment.os = Os::MacOs;
        config.environment.color_scheme = scheme;
        let mut app = Headless::start(config).expect("the engine starts");
        app.wait_for("text:From the answer").unwrap();
        let screen = app.screen();
        let mark = screen.span_style("text:cache").unwrap();
        let surrounding = screen.span_style("text: key").unwrap();
        let detail = screen.span_style("text:From the answer").unwrap();
        let outside = screen.span_style("text:Outside the hints").unwrap();
        assert_eq!(mark.color, surrounding.color);
        assert_ne!(mark.color, outside.color);
        assert_ne!(detail.color, outside.color);
        assert!(mark.background.is_some());
    }
}

#[component]
fn NestedDrawers() -> impl IntoElement {
    ui::drawer().default_open(true).child(
        ui::drawer()
            .default_open(true)
            .child(view().test_id("nested-body").h_8().child("Details")),
    )
}

#[test]
fn a_nested_drawer_scales_its_parent() {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let mut app = start::<NestedDrawers>(Idiom::Desktop);
    let scaled = Arc::new(AtomicBool::new(false));
    let seen = scaled.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewStyle { style, .. } = item
                && style
                    .transform
                    .ops()
                    .iter()
                    .any(|op| (op.value - 0.95).abs() < 0.001)
            {
                seen.store(true, Ordering::Relaxed);
            }
        }
    });
    app.wait_for("id:nested-body").unwrap();
    app.settle();
    assert!(scaled.load(Ordering::Relaxed));
}
