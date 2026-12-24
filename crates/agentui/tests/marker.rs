//! Marker, MarkerIcon, and MarkerContent from Rust, headless: default/separator/border
//! variants, pressable button & href link forms, disabled guard, and live status role.

use agentui::ui::{self, IconName, MarkerVariant};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Markers() -> impl IntoElement {
    let clicks = signal(0_u32);
    view()
        .w(px(360.0))
        .p_4()
        .gap_3()
        .child(
            ui::marker().child(
                ui::marker_content().child(
                    ui::button_link()
                        .href(Some("https://example.com/guide".into()))
                        .variant(ui::ButtonVariant::Link)
                        .child("Open guide"),
                ),
            ),
        )
        .child(
            ui::marker()
                .test_id("status")
                .variant(MarkerVariant::Separator)
                .role(AccessibilityRole::Summary)
                .accessibility_live_region(nsh_core::LiveRegion::Polite)
                .child(ui::marker_icon().child(ui::icon().name(IconName::CheckmarkCircle02)))
                .child(ui::marker_content().child("Context compacted")),
        )
        .child(
            ui::marker()
                .test_id("action")
                .variant(MarkerVariant::Border)
                .pressable(true)
                .on_press(move || clicks.update(|n| *n += 1))
                .child(ui::marker_content().child("View diff")),
        )
        .child(
            ui::marker()
                .test_id("disabled-action")
                .pressable(true)
                .disabled(true)
                .on_press(move || clicks.update(|n| *n += 1))
                .child(ui::marker_content().child("Unavailable")),
        )
        .child(
            ui::marker()
                .test_id("link-marker")
                .href(Some("https://example.com/log".into()))
                .on_press(move || clicks.update(|n| *n += 1))
                .child(ui::marker_content().child("Open log")),
        )
        .child(text(move || {
            SharedString::from(format!("Clicks: {}", clicks.get()))
        }))
}

#[test]
fn marker_renders_status_separator_and_handles_button_and_link_presses() {
    let mut app = start::<Markers>();
    app.wait_for("text:Context compacted").unwrap();
    app.wait_for("Clicks: 0").unwrap();
    assert_eq!(
        app.screen()
            .span_style("text:Open guide")
            .unwrap()
            .underline_offset,
        Some(px(3.0))
    );
    assert_eq!(
        app.screen()
            .span_style("text:Open log")
            .unwrap()
            .underline_offset,
        Some(px(3.0))
    );

    let status = app
        .screen()
        .accessibility(Some("id:status"))
        .unwrap()
        .expect("status marker");
    assert_eq!(status.role, Some(AccessibilityRole::Summary));

    app.press("id:action").unwrap();
    app.wait_for("Clicks: 1").unwrap();

    // Disabled button marker refuses presses.
    assert!(app.press("id:disabled-action").is_err());
    app.wait_for("Clicks: 1").unwrap();

    // Href renders a link role and emits Press.
    let link = app
        .screen()
        .accessibility(Some("id:link-marker"))
        .unwrap()
        .expect("link marker");
    assert_eq!(link.role, Some(AccessibilityRole::Link));
    app.press("id:link-marker").unwrap();
    app.wait_for("Clicks: 2").unwrap();
}
