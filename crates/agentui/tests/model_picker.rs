//! agentui's ModelPicker from Rust, headless: the trigger says the model
//! and its thinking, the list chooses, the thinking changes by its switch.

use agentui::components::{
    ModelEffort, ModelGroup, ModelOption, ModelPickerPage, ModelUnset, effort_slider, model_picker,
};
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(640.0), px(600.0));
    Headless::start(config).expect("the engine starts")
}

fn groups() -> Vec<ModelGroup> {
    vec![ModelGroup {
        id: "acme".into(),
        label: "acme".into(),
        models: vec![
            ModelOption {
                id: "small".into(),
                label: "Small".into(),
                ..Default::default()
            },
            ModelOption {
                id: "large".into(),
                label: "Large".into(),
                efforts: vec![
                    ModelEffort {
                        value: "off".into(),
                        label: "Off".into(),
                    },
                    ModelEffort {
                        value: "on".into(),
                        label: "On".into(),
                    },
                ],
                effort_toggle: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    }]
}

#[component]
fn Picker() -> impl IntoElement {
    let value = signal(Some(SharedString::from("small")));
    let effort = signal(None::<SharedString>);
    view().p_4().child(
        model_picker()
            .test_id(Some("picker".into()))
            .groups(groups)
            .value(move || value.get())
            .effort(move || effort.get())
            .chooses_effort(true)
            .on_value_change(move |id: &SharedString| value.set(Some(id.clone())))
            .on_effort_change(move |e: &SharedString| effort.set(Some(e.clone()))),
    )
}

#[test]
fn a_model_is_chosen_and_its_thinking_turned_on() {
    let mut app = start::<Picker>();
    app.wait_for("label:Model: Small").unwrap();
    app.press("id:picker").unwrap();
    app.wait_for("role:option[Large]").unwrap();
    app.press("role:option[Large]").unwrap();
    app.wait_for("label:Model: Large · Off").unwrap();
    app.press("id:picker").unwrap();
    app.wait_for("role:switch").unwrap();
    app.press("role:switch").unwrap();
    app.wait_for("label:Model: Large · On").unwrap();
}

#[component]
fn ScopedPicker() -> impl IntoElement {
    use agentui::components::{ModelPlace, ModelScope};
    let mut choices = groups();
    choices[0].section = Some("Local".into());
    choices.push(ModelGroup {
        id: "other".into(),
        label: "Other".into(),
        models: vec![ModelOption {
            id: "medium".into(),
            label: "Medium".into(),
            ..Default::default()
        }],
        ..Default::default()
    });
    view().p_4().child(
        model_picker()
            .test_id(Some("picker".into()))
            .scopes(vec![ModelScope {
                id: "personal".into(),
                label: "Personal".into(),
            }])
            .places(vec![ModelPlace {
                id: "here".into(),
                label: "Here".into(),
                ..Default::default()
            }])
            .groups(choices)
            .value(Some("small".into()))
            .folds(true)
            .custom_model(true)
            .custom_input(true),
    )
}

#[test]
fn group_tabs_control_the_named_model_pane() {
    let mut app = start::<ScopedPicker>();
    app.wait_for("id:picker").unwrap();
    app.press("id:picker").unwrap();
    for (tab, model) in [("Local · acme", "Small"), ("Other", "Medium")] {
        let selector = format!("role:tab[{tab}]");
        if tab == "Other" {
            app.press(&selector).unwrap();
        }
        app.wait_for(&format!("role:option[{model}]")).unwrap();
        app.settle();
        let screen = app.screen();
        let panel = "id:model-picker:command";
        assert_eq!(
            screen.accessibility_controls(&selector).unwrap(),
            Some(screen.id(panel).unwrap())
        );
        let pane = screen.accessibility(Some(panel)).unwrap().unwrap();
        assert_eq!(pane.role, Some(AccessibilityRole::TabPanel));
        assert_eq!(pane.label.as_deref(), Some(tab));
        let mut pending = vec![&pane];
        let mut found = false;
        while let Some(node) = pending.pop() {
            assert_ne!(node.role, Some(AccessibilityRole::Tablist));
            if node.role == Some(AccessibilityRole::Option) && node.name == model {
                found = true;
            }
            pending.extend(&node.children);
        }
        assert!(found, "missing {model} in the panel controlled by {tab}");
    }
}

#[test]
fn rails_reach_the_popup_edge_without_extra_actions() {
    let mut app = start::<ScopedPicker>();
    app.wait_for("id:picker").unwrap();
    app.press("id:picker").unwrap();
    app.wait_for("id:model-picker:pane-foot").unwrap();
    app.settle();
    let screen = app.screen();
    let bottom = |q: &str| {
        let b = screen.layout(q).unwrap().unwrap().bounds;
        b.origin.y.0 + b.size.height.0
    };
    let edge = bottom("id:model-picker:popup:content");
    for q in [
        "role:tablist[Scope]",
        "role:tablist[Model groups]",
        "id:model-picker:pane",
    ] {
        assert!(
            (bottom(q) - edge).abs() <= 1.0,
            "{q} ends at {}, expected {edge}",
            bottom(q)
        );
    }
}

#[test]
fn search_and_selected_group_show_keyboard_focus() {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    let mut app = start::<ScopedPicker>();
    app.wait_for("id:picker").unwrap();
    // A popup clips its edges, so the core may move the ring inside.
    let rings = Arc::new(Mutex::new(HashMap::new()));
    let paints = rings.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewStyle { id, style } = item {
                let ring = style
                    .effects
                    .as_ref()
                    .is_some_and(|fx| fx.box_shadows.iter().any(|s| s.spread == px(3.0)));
                paints.lock().unwrap().insert(*id, ring);
            }
        }
    });
    app.press("id:picker").unwrap();
    app.wait_for("label:Search models").unwrap();
    app.settle();
    let screen = app.screen();
    let search = screen.id("label:Search models").unwrap();
    let frame = screen
        .layout_nodes()
        .into_iter()
        .find(|n| n.id == search)
        .unwrap()
        .parent;
    let tab = screen.id("role:tab[Local · acme]").unwrap();
    let ring = |id| rings.lock().unwrap().get(&id).copied().unwrap_or(false);
    assert!(ring(frame));
    app.press_key("left").unwrap();
    app.settle();
    assert!(ring(tab));
    assert!(!ring(frame));
}

#[component]
fn StandaloneEffort() -> impl IntoElement {
    let efforts = vec![
        ModelEffort {
            value: "off".into(),
            label: "Off".into(),
        },
        ModelEffort {
            value: "low".into(),
            label: "Low".into(),
        },
        ModelEffort {
            value: "medium".into(),
            label: "Medium".into(),
        },
        ModelEffort {
            value: "high".into(),
            label: "High".into(),
        },
    ];
    let val = signal(SharedString::from("high"));
    let toggle_val = signal(SharedString::from("on"));
    let steps_val = signal(SharedString::from("low"));
    let toggle_efforts = vec![
        ModelEffort {
            value: "off".into(),
            label: "Off".into(),
        },
        ModelEffort {
            value: "on".into(),
            label: "On".into(),
        },
    ];
    view()
        .p_4()
        .gap_3()
        .child(
            effort_slider()
                .efforts(efforts.clone())
                .value(move || val.get())
                .default_value(Some("medium".into()))
                .warning(Some("Fallback warning".into()))
                .on_value_change(move |v: &SharedString| val.set(v.clone())),
        )
        .child(
            effort_slider()
                .toggle(true)
                .efforts(toggle_efforts)
                .value(move || toggle_val.get())
                .on_value_change(move |v: &SharedString| toggle_val.set(v.clone())),
        )
        .child(
            effort_slider()
                .steps(true)
                .label("Depth")
                .efforts(efforts)
                .value(move || steps_val.get())
                .on_value_change(move |v: &SharedString| steps_val.set(v.clone())),
        )
}

#[test]
fn standalone_effort_slider_supports_slider_toggle_steps_and_reset() {
    let mut app = start::<StandaloneEffort>();
    app.wait_for("label:Thinking: High").unwrap();
    assert!(app.shows("Fallback warning"));
    app.press("role:button[Back to the default, Medium]")
        .unwrap();
    app.wait_for("label:Thinking: Medium, the default").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:switch[Thinking]")
            .unwrap()
            .checked,
        Some(nsh_core::Checked::True)
    );
    app.press("role:switch[Thinking]").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:switch[Thinking]")
            .unwrap()
            .checked,
        Some(nsh_core::Checked::False)
    );
    app.press("role:radio[High]").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:radio[High]")
            .unwrap()
            .checked,
        Some(nsh_core::Checked::True)
    );
}

#[component]
fn AllOnPages() -> impl IntoElement {
    view().p_4().child(
        model_picker()
            .test_id(Some("picker".into()))
            .custom_model(true)
            .custom_input(true)
            .pages(vec![ModelPickerPage {
                id: "linux-box".into(),
                label: "linux-box".into(),
                groups: groups(),
                ..Default::default()
            }]),
    )
}

/// agentui 52c651d: every model on another page, the main page has no
/// groups: no rail or search, "No models yet" with the custom field under
/// it, the popup kept wide for the page's rail, and no first focus.
#[test]
fn a_main_page_with_no_groups_drops_the_rail_and_search() {
    let mut app = start::<AllOnPages>();
    app.wait_for("id:picker").unwrap();
    app.press("id:picker").unwrap();
    app.wait_for("text:No models yet").unwrap();
    app.wait_for("id:model-picker:custom").unwrap();
    assert_eq!(app.screen().matches("label:Search models"), Ok(false));
    let popup = app
        .screen()
        .layout("id:model-picker:popup:content")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        (popup.size.width.0 - 480.0).abs() < 1.0,
        "kept wide (w-120): {}",
        popup.size.width.0
    );
}

#[component]
fn EmptyModelLists() -> impl IntoElement {
    let chosen = signal(SharedString::default());
    let picker = move |id: &'static str, loading: bool| {
        model_picker()
            .test_id(Some(id.into()))
            .loading(loading)
            .error((!loading).then(|| "Models unavailable".into()))
            .unset(Some(ModelUnset {
                label: "Auto".into(),
                ..Default::default()
            }))
            .on_unset_select(move || chosen.set(format!("Selected {id}").into()))
    };
    view()
        .p_4()
        .child(picker("loading", true))
        .child(picker("error", false))
        .child(text(move || chosen.get()))
}

#[test]
fn empty_flat_lists_keep_unset_while_loading_or_showing_an_error() {
    for (id, status) in [
        ("loading", "id:model-picker:refreshing"),
        ("error", "text:Models unavailable"),
    ] {
        let mut app = start::<EmptyModelLists>();
        let trigger = format!("id:{id}");
        app.wait_for(&trigger).unwrap();
        app.press(&trigger).unwrap();
        app.wait_for(status).unwrap();
        app.wait_for("role:option[Auto]").unwrap();
        app.press("role:option[Auto]").unwrap();
        app.wait_for(&format!("text:Selected {id}")).unwrap();
    }
}

#[component]
fn LazyModels() -> impl IntoElement {
    let loaded = signal(false);
    let submitted = signal(String::new());
    view()
        .p_4()
        .child(
            model_picker()
                .test_id(Some("picker".into()))
                .custom_model(true)
                .custom_input(true)
                .unset(Some(ModelUnset {
                    label: "Auto".into(),
                    ..Default::default()
                }))
                .lazy_pages(true)
                .pages(move || {
                    let mut models = Vec::new();
                    if loaded.get() {
                        models = groups();
                        models.push(ModelGroup {
                            id: "local".into(),
                            label: "Local".into(),
                            models: vec![ModelOption {
                                id: "medium".into(),
                                label: "Medium".into(),
                                ..Default::default()
                            }],
                            ..Default::default()
                        });
                    }
                    vec![ModelPickerPage {
                        id: "desktop".into(),
                        label: "Desktop".into(),
                        loading: !loaded.get(),
                        groups: models,
                        ..Default::default()
                    }]
                })
                .on_page_change(move |page: &Option<SharedString>| {
                    if page.is_some() {
                        loaded.set(true);
                    }
                })
                .on_custom_model(move |event: &agentui::components::ModelPickerEvent| {
                    if let agentui::components::ModelPickerEvent::CustomModel {
                        id,
                        group,
                        page,
                        ..
                    } = event
                    {
                        submitted.set(format!("{id} {group:?} {page:?}"));
                    }
                }),
        )
        .child(text(move || submitted.get()))
}

#[test]
fn only_on_a_page_keeps_width_and_clears_group_context_on_back() {
    let mut app = start::<LazyModels>();
    app.wait_for("id:picker").unwrap();
    app.press("id:picker").unwrap();
    let wide = |app: &Headless| {
        let popup = app
            .screen()
            .layout("id:model-picker:popup:content")
            .unwrap()
            .unwrap()
            .bounds;
        assert!((popup.size.width.0 - 480.0).abs() < 1.0);
    };
    app.wait_for("text:No models yet").unwrap();
    wide(&app);
    app.press("label:Desktop").unwrap();
    app.wait_for("label:Local").unwrap();
    wide(&app);
    app.clear_commands();
    app.press("Back").unwrap();
    app.wait_for("text:No models yet").unwrap();
    app.settle();
    assert!(
        !app.screen().sent(&nsh_core::Command::Focus),
        "Back must not move keyboard focus to the empty list"
    );
    assert_eq!(app.screen().matches("id:model-picker:pane"), Ok(false));
    assert_eq!(app.screen().matches("label:Search models"), Ok(false));
    wide(&app);
    app.type_text("label:Another model's id", "custom-model")
        .unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:custom-model None None").unwrap();
}
