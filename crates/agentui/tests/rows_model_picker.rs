//! ModelPicker benchmarks: what agentui's ModelPicker costs, headless. 1,000
//! models in 10 groups: opened (a press on its trigger to the first row on
//! screen) and searched (a query typed to its one match), against two
//! floors: nsh-base's command alone, inline, listing the same items under
//! the same headings; and the same command in the same popup (the crate's
//! ComposerSelect and its content) with a rail of 10 plain rows beside it
//! and a foot of plain rows, so what is left is the picker's own work.
//! `ROWS_LOOP=<n>` repeats one row n times, to sample it. Run on demand: `cargo test
//! --release --test rows_model_picker -- --ignored --nocapture
//! --test-threads 1` (`ROWS=<name>` for one).

use std::time::{Duration, Instant};

use agentui::components::{ModelGroup, ModelOption, model_picker};
use nsh_base::CommandItem;
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

const GROUPS: usize = 10;
const PER: usize = 100;
/// The one model the query finds.
const QUERY: &str = "9-99";
const FOUND: &str = "role:option[Model 9-99]";

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(900.0), px(800.0));
    Headless::start(config).expect("the engine starts")
}

/// 10 groups of 100 models, made up.
fn groups() -> Vec<ModelGroup> {
    (0..GROUPS)
        .map(|g| ModelGroup {
            id: format!("group-{g}").into(),
            label: format!("Group {g}").into(),
            models: (0..PER)
                .map(|i| ModelOption {
                    id: format!("model-{g}-{i}").into(),
                    label: format!("Model {g}-{i}").into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
        .collect()
}

/// nsh-base's command alone: the same rows under the same headings,
/// searchable, shown by a button.
#[component]
fn PlainCommand() -> impl IntoElement {
    let open = signal(false);
    let items: Vec<CommandItem> = groups()
        .into_iter()
        .flat_map(|g| {
            let heading = g.label.clone();
            g.models.into_iter().map(move |m| {
                CommandItem::new(format!("model:{}", m.id), m.label).group(heading.clone())
            })
        })
        .collect();
    view()
        .p_4()
        .child(
            nsh_base::button()
                .test_id("picker")
                .on_press(move || open.set(true))
                .child(text("Open")),
        )
        .child(when(
            move || open.get(),
            move || {
                let items = items.clone();
                nsh_base::command()
                    .items(move || items.clone())
                    .placeholder(Some(SharedString::from("Search models")))
                    .search_accessibility_label(Some(SharedString::from("Search models")))
                    .list_class(Some(SharedString::from("max-h-80")))
            },
        ))
}

/// The same command in the picker's popup, a rail of plain rows beside it
/// and a foot of plain rows: the popup and its parts without the picker.
#[component]
fn PopupCommand() -> impl IntoElement {
    use agentui::components::{composer_select, composer_select_content, composer_select_trigger};
    let items: Vec<CommandItem> = groups()
        .into_iter()
        .flat_map(|g| {
            let heading = g.label.clone();
            g.models.into_iter().map(move |m| {
                CommandItem::new(format!("model:{}", m.id), m.label).group(heading.clone())
            })
        })
        .collect();
    view().p_4().child(
        composer_select()
            .page(true)
            .child(
                composer_select_trigger()
                    .test_id(Some("picker".into()))
                    .child(text("Model 0-0")),
            )
            .child(
                composer_select_content()
                    .title(SharedString::from("Model"))
                    .class(Some(SharedString::from("w-120 p-0")))
                    .child(
                        view()
                            .flex_row()
                            .child(view().w_36().flex_col().p_1().children(
                                (0..GROUPS).map(|g| view().h_8().child(text(format!("Group {g}")))),
                            ))
                            .child(
                                view()
                                    .flex_1()
                                    .flex_col()
                                    .child({
                                        let items = items.clone();
                                        nsh_base::command()
                                            .items(move || items.clone())
                                            .placeholder(Some(SharedString::from("Search models")))
                                            .search_accessibility_label(Some(SharedString::from(
                                                "Search models",
                                            )))
                                            .list_class(Some(SharedString::from("max-h-80")))
                                    })
                                    .child(
                                        view()
                                            .flex_col()
                                            .child(view().h_8().child(text("Thinking")))
                                            .child(view().h_8().child(text("Manage models"))),
                                    ),
                            ),
                    ),
            ),
    )
}

/// agentui's ModelPicker: a rail of the groups beside the shown one's list.
#[component]
fn Picker() -> impl IntoElement {
    let value = signal(Some(SharedString::from("model-0-0")));
    view().p_4().child(
        model_picker()
            .test_id(Some("picker".into()))
            .groups(groups())
            .value(move || value.get())
            .on_value_change(move |id: &SharedString| value.set(Some(id.clone()))),
    )
}

/// Open (a press to the first row on screen) and search (the query typed
/// to its match).
fn time<C: Component<Props = ()>>() -> (Duration, Duration) {
    let mut app = start::<C>();
    app.wait_for("id:picker").expect("mounted");
    let started = Instant::now();
    app.press("id:picker").expect("pressed");
    app.wait_for("role:option[Model 0-0]").expect("opened");
    let open = started.elapsed();
    let started = Instant::now();
    app.type_text("label:Search models", QUERY).expect("typed");
    app.wait_for(FOUND).expect("found");
    (open, started.elapsed())
}

fn report<C: Component<Props = ()>>(name: &str) {
    if let Some(n) = std::env::var("ROWS_LOOP")
        .ok()
        .and_then(|n| n.parse::<usize>().ok())
    {
        for _ in 0..n {
            let _ = time::<C>();
        }
        return;
    }
    let _ = time::<C>();
    let runs: Vec<_> = (0..15).map(|_| time::<C>()).collect();
    let open = runs.iter().map(|r| r.0).min().unwrap();
    let search = runs.iter().map(|r| r.1).min().unwrap();
    println!("{name}: open {open:?}, search {search:?}");
}

#[test]
#[ignore = "a measurement, not a check"]
fn rows_of_the_model_picker() {
    let only = std::env::var("ROWS").ok();
    let wanted = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    for (name, f) in [
        (
            "1,000 models, nsh-base's command alone",
            report::<PlainCommand> as fn(&str),
        ),
        (
            "1,000 models, the command in the popup with a rail and foot",
            report::<PopupCommand>,
        ),
        ("1,000 models, ModelPicker", report::<Picker>),
    ] {
        if wanted(name) {
            f(name)
        }
    }
}

/// Both open on their first row and find the one match.
#[test]
fn the_model_picker_rows_open_and_search() {
    let _ = time::<PlainCommand>();
    let _ = time::<PopupCommand>();
    let _ = time::<Picker>();
}
