//! VirtualList's `scroll_to_key` from Rust, headless: a key it has goes
//! where `align` says, a key it lacks answers false and leaves the list
//! where it was.

use agentui::components::{self, VirtualListAlign, VirtualListMethods, VirtualListRow};
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

const ROW: f32 = 40.0;
const VIEW: f32 = 400.0;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(600.0), px(700.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Keyed() -> impl IntoElement {
    let list = component_ref::<components::VirtualList>();
    let answer = signal(SharedString::from("none"));
    let go = move |key: &'static str, align: Option<VirtualListAlign>| {
        move || {
            if let Some(m) = list.api::<VirtualListMethods>() {
                let found = m.scroll_to_key(key.into(), align);
                answer.set(format!("{key} {found}").into());
            }
        }
    };
    let keys: Vec<SharedString> = (0..100).map(|i| format!("k{i}").into()).collect();
    let button = |label: &'static str, press: Box<dyn Fn()>| {
        view().test_id(label).on_press(press).child(text(label))
    };
    view()
        .size_full()
        .flex_col()
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(button(
                    "start",
                    Box::new(go("k50", Some(VirtualListAlign::Start))),
                ))
                .child(button(
                    "center",
                    Box::new(go("k50", Some(VirtualListAlign::Center))),
                ))
                .child(button(
                    "end",
                    Box::new(go("k50", Some(VirtualListAlign::End))),
                ))
                .child(button("auto", Box::new(go("k70", None))))
                .child(button(
                    "missing",
                    Box::new(go("k500", Some(VirtualListAlign::Start))),
                )),
        )
        .child(text(move || format!("answer: {}", answer.get())))
        .child(
            view().test_id("box").h(px(VIEW)).flex_col().child(
                components::virtual_list()
                    .component_ref(&list)
                    .estimate_size(ROW as f64)
                    .keys(keys)
                    .render_item(|row: &VirtualListRow| {
                        view()
                            .test_id(&format!("row-{}", row.key))
                            .h(px(ROW))
                            .child(text(format!("Item {}", row.key)))
                    }),
            ),
        )
}

/// The row's top less the list's, once it is on screen.
fn top_of(app: &mut Headless, key: &str) -> f32 {
    let row = format!("id:row-{key}");
    app.wait_for(&row).unwrap();
    let list = app.screen().layout("id:box").unwrap().unwrap();
    let row = app.screen().layout(&row).unwrap().unwrap();
    row.bounds.origin.y.0 - list.bounds.origin.y.0
}

fn near(what: &str, got: f32, want: f32) {
    assert!((got - want).abs() <= 2.0, "{what}: {got}, not {want}");
}

#[test]
fn scroll_to_key_aligns_a_found_key_and_refuses_a_missing_one() {
    let mut app = start::<Keyed>();
    app.wait_for("text:Item k0").unwrap();

    app.press("id:start").unwrap();
    app.wait_for("text:answer: k50 true").unwrap();
    let start = top_of(&mut app, "k50");
    near("start", start, 0.0);

    app.press("id:center").unwrap();
    app.wait_until("centered", std::time::Duration::from_secs(3), |s| {
        let (Ok(Some(b)), Ok(Some(r))) = (s.layout("id:box"), s.layout("id:row-k50")) else {
            return false;
        };
        (r.bounds.origin.y.0 - b.bounds.origin.y.0 - (VIEW - ROW) / 2.0).abs() <= 2.0
    })
    .unwrap();

    app.press("id:end").unwrap();
    app.wait_until("at the end", std::time::Duration::from_secs(3), |s| {
        let (Ok(Some(b)), Ok(Some(r))) = (s.layout("id:box"), s.layout("id:row-k50")) else {
            return false;
        };
        (r.bounds.origin.y.0 - b.bounds.origin.y.0 - (VIEW - ROW)).abs() <= 2.0
    })
    .unwrap();

    // `auto` (the default) places it as `start` does (VirtualListAlign::Auto).
    app.press("id:auto").unwrap();
    app.wait_for("text:answer: k70 true").unwrap();
    let auto = top_of(&mut app, "k70");
    near("auto", auto, 0.0);

    // A key it lacks: false, and the list stays where it was.
    app.press("id:missing").unwrap();
    app.wait_for("text:answer: k500 false").unwrap();
    let still = top_of(&mut app, "k70");
    near("missing", still, auto);
}
