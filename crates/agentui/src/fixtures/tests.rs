//! The generated fixtures, headless: state, memos, effects and keyed lists
//! behave as the React components do.

use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

use super::counter::{Items, counter};

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(crate::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Counting() -> impl IntoElement {
    let items = signal(vec![
        Items {
            id: "a".into(),
            name: "Apple".into(),
        },
        Items {
            id: "b".into(),
            name: "Pear".into(),
        },
    ]);
    view()
        .child(counter().start(2.0).items(items).test_id("counter"))
        .child(
            nsh_base::button()
                .test_id("drop")
                .on_press(move || {
                    items.update(|v| {
                        v.remove(0);
                    })
                })
                .child("Drop"),
        )
}

#[test]
fn state_memo_and_derived_text_follow_presses() {
    let mut app = start::<Counting>();
    app.wait_for("Count: 2 (4)").unwrap();
    app.wait_for("Counting").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("Count: 3 (6)").unwrap();
}

#[test]
fn keyed_rows_follow_the_list() {
    let mut app = start::<Counting>();
    app.wait_for("Apple").unwrap();
    app.wait_for("Pear").unwrap();
    app.press("id:drop").unwrap();
    app.wait_for_gone("Apple", std::time::Duration::from_secs(1))
        .unwrap();
    app.wait_for("Pear").unwrap();
}

#[component]
fn Toned() -> impl IntoElement {
    let loud = signal(super::tone::Tone::Plain);
    view()
        .child(
            super::tone::tone_provider()
                .tone(loud)
                .child(super::tone_label::tone_label().text("Inside")),
        )
        .child(super::tone_label::tone_label().text("Outside"))
        .child(
            nsh_base::button()
                .test_id("louder")
                .on_press(move || loud.set(super::tone::Tone::Loud))
                .child("Louder"),
        )
}

#[test]
fn a_context_reaches_a_reader_in_another_module_and_follows_its_provider() {
    let mut app = start::<Toned>();
    app.wait_for("Inside").unwrap();
    app.wait_for("Outside").unwrap();
    app.press("id:louder").unwrap();
    app.wait_for("Inside!").unwrap();
    // Outside any provider, the context's default.
    app.wait_for("Outside").unwrap();
}

#[component]
fn Measuring() -> impl IntoElement {
    view()
        .w(px(300.0))
        .child(super::measured::measured().label("Focus me"))
}

#[test]
fn a_resize_observer_is_the_elements_layout() {
    let mut app = start::<Measuring>();
    app.wait_for("wide").unwrap();
    app.press("text:Focus me").unwrap();
}

#[component]
fn Talking() -> impl IntoElement {
    let messages = signal(
        (0..1000)
            .map(|i| super::conversation::Messages {
                id: format!("m{i}").into(),
                text: format!("Message {i}").into(),
                mine: i % 2 == 0,
            })
            .collect::<Vec<_>>(),
    );
    view()
        .h(px(400.0))
        .child(super::conversation::conversation().messages(messages))
        .child(
            nsh_base::button()
                .test_id("prepend")
                .on_press(move || {
                    messages.update(|v| {
                        v.insert(
                            0,
                            super::conversation::Messages {
                                id: "new".into(),
                                text: "Hello first".into(),
                                mine: false,
                            },
                        )
                    })
                })
                .child("Prepend"),
        )
}

#[test]
fn an_unbounded_list_is_virtualized_and_keyed() {
    let mut app = start::<Talking>();
    app.wait_for("Message 0").unwrap();
    // Only the rows near the viewport exist.
    assert!(app.screen().matches("text:Message 900") != Ok(true));
    app.press("id:prepend").unwrap();
    app.wait_for("Hello first").unwrap();
}

#[component]
fn Shopping() -> impl IntoElement {
    fn fruit(id: &str, name: &str, price: f64, tags: &[&str]) -> super::basket::Fruit {
        super::basket::Fruit {
            id: SharedString::from(id.to_string()),
            name: SharedString::from(name.to_string()),
            price,
            tags: tags
                .iter()
                .map(|t| SharedString::from(t.to_string()))
                .collect(),
        }
    }
    let fruits = signal(vec![
        fruit("a", "Apple", 3.0, &["red", "sweet"]),
        fruit("b", "Melon", 12.0, &["big"]),
        fruit("c", "Plum", 4.0, &[]),
    ]);
    view().child(
        super::basket::basket()
            .fruits(fruits)
            .selected(Some("b".into()))
            .extra(Some(super::basket::PartialTotals {
                label: Some("given".into()),
                ..Default::default()
            })),
    )
}

#[test]
fn objects_lists_maps_and_narrowing_compute_as_in_js() {
    let mut app = start::<Shopping>();
    app.wait_for("# · 0 start").unwrap();
    app.wait_for("Sum 19").unwrap();
    // `byId.get(selected)`, narrowed by `pick ? pick.name : ..`.
    app.wait_for("Picked Melon").unwrap();
    app.wait_for("Tags 3").unwrap();
    // `filter(({ price }) => price < LIMIT).map(..)`, spread with the picked name.
    app.wait_for("Cheap Apple, Plum, Melon").unwrap();
    app.wait_for("Dear 12").unwrap();
    // `{ ...emptyTotals, ...extra }`: the given label over the default.
    app.wait_for("Shown given").unwrap();
    app.wait_for("Twice 20").unwrap();
    // `setTotals({ ...totals, count: totals.count + 1, sum: priceOf(..) })`.
    app.press("text:Count").unwrap();
    app.wait_for("# · 1 start").unwrap();
}

#[component]
fn Noticing() -> impl IntoElement {
    use super::notice::{Message, Place, notice};
    let message = signal::<Option<Message>>(None);
    view()
        .child(notice().message(message).test_id("notice"))
        .child(
            nsh_base::button()
                .on_press(move || {
                    message.set(Some(Message {
                        text: "Saved".into(),
                        urgent: false,
                        place: Place::Bottom,
                    }))
                })
                .child("Plain"),
        )
        .child(
            nsh_base::button()
                .on_press(move || {
                    message.update(|m| {
                        if let Some(m) = m {
                            m.urgent = true;
                        }
                    })
                })
                .child("Urgent"),
        )
}

#[test]
fn early_returns_pick_the_branch_their_guards_hold_for() {
    let mut app = start::<Noticing>();
    app.wait_for("Plain").unwrap();
    app.press("text:Plain").unwrap();
    app.wait_for("Saved (below)").unwrap();
    app.press("text:Urgent").unwrap();
    app.wait_for("Urgent: Saved").unwrap();
    app.wait_for_gone("Saved (below)", std::time::Duration::from_secs(1))
        .unwrap();
}

#[component]
fn Copying() -> impl IntoElement {
    view().child(super::copier::copier().text("Hello"))
}

#[test]
fn async_handlers_and_promise_chains_run_as_tasks() {
    let mut app = start::<Copying>();
    app.wait_for("Copy").unwrap();
    app.press("text:Copy").unwrap();
    app.wait_for("Copied").unwrap();
    app.press("text:Save").unwrap();
    app.wait_for_gone("Busy", std::time::Duration::from_secs(1))
        .unwrap();
    app.wait_for("Copied").unwrap();
}

#[component]
fn Shelving() -> impl IntoElement {
    use super::shelf::shelf_provider;
    use super::shelf_item::shelf_item;
    let reported = signal(SharedString::default());
    view()
        .child(
            shelf_provider()
                .size(2.0)
                .on_report(move |name: &SharedString| reported.set(name.clone()))
                .child(shelf_item().name("Jam")),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Reported {}", reported.get()))
        }))
}

#[test]
fn a_context_of_functions_is_read_and_called_from_another_module() {
    let mut app = start::<Shelving>();
    app.wait_for("0 of 2").unwrap();
    // Project hooks: `useShelfOrEmpty()` destructured, `useSteps(10)` of it and its own state.
    app.wait_for("Shown 0 of 2, steps 1").unwrap();
    app.press("text:Pick Jam").unwrap();
    app.wait_for("1 of 2").unwrap();
    app.wait_for("Shown 1 of 2, steps 11").unwrap();
    app.press("text:Pick Jam").unwrap();
    app.wait_for("2 of 2").unwrap();
    // Full: `fits(count + 1)` is false, the pick button goes.
    app.wait_for_gone("Pick Jam", std::time::Duration::from_secs(1))
        .unwrap();
    app.press("text:Clear Jam").unwrap();
    app.wait_for("0 of 2").unwrap();
    app.wait_for("Reported Jam").unwrap();
}

#[component]
fn Unshelved() -> impl IntoElement {
    view().child(super::shelf_item::shelf_item().name("Tea"))
}

#[test]
fn a_hook_s_fallback_stands_in_outside_its_provider() {
    let mut app = start::<Unshelved>();
    app.wait_for("Shown empty, steps 1").unwrap();
    app.wait_for("no shelf").unwrap();
}

#[component]
fn Tallying() -> impl IntoElement {
    use super::tally::{TallyLabels, tally, tally_rows};
    let items = signal(vec![SharedString::from("a")]);
    view()
        .child(tally().items(items).total(4.0))
        .child(tally_rows().items(vec!["a".into(), "b".into()]))
        .child(tally().items(vec![]).total(2.0).labels(TallyLabels {
            count: crate::func::Func(std::rc::Rc::new(|n: f64| format!("{n} rows").into())),
            ..Default::default()
        }))
        .child(
            nsh_base::button()
                .on_press(move || items.update(|v| v.push("b".into())))
                .child("Add"),
        )
}

#[test]
fn labels_hold_text_and_functions_with_agentuis_defaults() {
    let mut app = start::<Tallying>();
    app.wait_for("1 item").unwrap();
    app.wait_for("1 of 4").unwrap();
    // A caller's partial labels: its title, the defaults' functions.
    app.wait_for("Rows").unwrap();
    // A Rust caller's function label.
    app.wait_for("0 rows").unwrap();
    app.press("text:Add").unwrap();
    app.wait_for("2 of 4").unwrap();
}

#[component]
fn Naming() -> impl IntoElement {
    use super::namer::{NamerEvent, namer};
    let held = stored(None::<crate::answer::Reply<()>>);
    let asked = signal(SharedString::default());
    view()
        .child(
            namer()
                .parent("~/code/app")
                .on_create(move |e: &NamerEvent| {
                    let NamerEvent::Create {
                        parent,
                        name,
                        reply,
                    } = e;
                    asked.set(format!("Asked {parent}/{name}").into());
                    held.replace(Some(reply.clone()));
                }),
        )
        .child(nsh_core::prelude::text(move || asked.get()))
        .child(
            nsh_base::button()
                .on_press(move || {
                    if let Some(r) = held.replace(None) {
                        r.fail("The folder exists");
                    }
                })
                .child("Refuse"),
        )
        .child(
            nsh_base::button()
                .on_press(move || {
                    if let Some(r) = held.replace(None) {
                        r.ok(());
                    }
                })
                .child("Allow"),
        )
}

#[test]
fn an_awaited_callback_is_an_event_the_app_answers() {
    let mut app = start::<Naming>();
    app.wait_for("Create").unwrap();
    app.press("text:Create").unwrap();
    app.wait_for("Asked ~/code/app/untitled").unwrap();
    app.wait_for("Creating").unwrap();
    app.press("text:Refuse").unwrap();
    app.wait_for("The folder exists").unwrap();
    app.wait_for_gone("Creating", std::time::Duration::from_secs(1))
        .unwrap();
    app.press("text:Create").unwrap();
    app.wait_for("Creating").unwrap();
    app.press("text:Allow").unwrap();
    app.wait_for("Created").unwrap();
}

#[component]
fn Lit() -> impl IntoElement {
    use super::lamp::{LampState, lamp, lamp_bulb, lamp_switch};
    let state = signal(LampState::Off);
    let resets = signal(0u32);
    view()
        .child(
            lamp()
                .state(state)
                .on_toggle(move |on: &bool| {
                    state.set(if *on { LampState::On } else { LampState::Off })
                })
                .on_reset(move || resets.update(|n| *n += 1))
                .child(lamp_bulb().test_id("bulb"))
                .child(lamp_switch().child("Switch")),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Resets {}", resets.get()))
        }))
}

#[test]
fn a_context_of_optional_callbacks_from_a_memo_reaches_parts_through_a_throwing_hook() {
    let mut app = start::<Lit>();
    // `labels[state]` while off; the switch named by its label, a part wrapping a part.
    app.wait_for("Off").unwrap();
    app.press("label:Toggle").unwrap();
    // On: the bulb is a button that resets (its `onReset` is given), named by `labels.on`.
    app.wait_for("label:On").unwrap();
    app.press("label:On").unwrap();
    app.wait_for("Resets 1").unwrap();
    app.press("label:Toggle").unwrap();
    app.wait_for("Off").unwrap();
}

#[component]
fn Piecing() -> impl IntoElement {
    use super::pieces::{Task, pieces};
    let task = |id: &'static str, title: &'static str, done: bool| Task {
        id: id.into(),
        title: title.into(),
        done,
    };
    let tasks = signal(vec![
        task("a", "Write", false),
        task("b", "Read", true),
        task("c", "Ship", false),
    ]);
    view()
        .child(pieces().tasks(tasks).heading(Some("Tasks".into())))
        .child(
            nsh_base::button()
                .test_id("finish")
                .on_press(move || tasks.update(|v| v[0].done = true))
                .child("Finish"),
        )
        .child(
            nsh_base::button()
                .test_id("clear")
                .on_press(move || tasks.set(Vec::new()))
                .child("Clear"),
        )
}

#[test]
fn a_list_built_by_statements_follows_its_data() {
    let mut app = start::<Piecing>();
    app.wait_for("Tasks").unwrap();
    app.wait_for("1. Write").unwrap();
    app.wait_for("3. Ship").unwrap();
    app.wait_for("Read").unwrap();
    app.wait_for("2 open").unwrap();
    app.press("id:finish").unwrap();
    app.wait_for("1 open").unwrap();
    app.wait_for_gone("1. Write", std::time::Duration::from_secs(1))
        .unwrap();
    // Done, its title is pushed as text now.
    app.wait_for("Write").unwrap();
    app.press("id:clear").unwrap();
    app.wait_for("Nothing yet").unwrap();
}

#[component]
fn Footing() -> impl IntoElement {
    use super::tally_foot::{TallyFootLabels, tally_foot};
    view()
        .child(tally_foot().items(vec!["a".into(), "b".into()]))
        .child(
            tally_foot()
                .items(vec!["c".into()])
                .labels(TallyFootLabels {
                    title: "Rows".into(),
                    ..Default::default()
                }),
        )
}

#[test]
fn intersection_labels_take_each_parts_defaults() {
    let mut app = start::<Footing>();
    // This file's part (`left`) and the other module's (`title`, `count`).
    app.wait_for("8 left").unwrap();
    app.wait_for("Items").unwrap();
    app.wait_for("Rows").unwrap();
    app.wait_for("9 left").unwrap();
}

#[component]
fn Paneling() -> impl IntoElement {
    use super::panel::{panel_provider, panel_toggle};
    let changed = signal(SharedString::from("none"));
    view()
        .child(
            panel_provider()
                .on_open_change(move |open: &bool| changed.set(format!("{open}").into()))
                .child(panel_toggle()),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Changed {}", changed.get()))
        }))
}

#[test]
fn a_provider_s_functions_its_shortcut_and_a_hook_that_requires_it() {
    let mut app = start::<Paneling>();
    app.wait_for("Fold").unwrap();
    app.press("text:Fold").unwrap();
    app.wait_for("Show").unwrap();
    app.wait_for("Is closed").unwrap();
    app.wait_for("Changed false").unwrap();
    // The window's shortcut (`event.metaKey || event.ctrlKey`): either modifier.
    app.press_key("meta+j").unwrap();
    app.wait_for("Fold").unwrap();
    app.press_key("ctrl+j").unwrap();
    app.wait_for("Show").unwrap();
    app.press("text:Open").unwrap();
    app.wait_for("Fold").unwrap();
    app.wait_for("Changed true").unwrap();
    // `useIsMobile() || narrow`: the headless engine's idiom is a phone's.
    app.wait_for("Compact").unwrap();
}

#[component]
fn Paning() -> impl IntoElement {
    use super::pane::{pane, pane_label, pane_provider, pane_toggle};
    pane_provider()
        .child(pane().child(view().test_id("content").child(pane_label())))
        .child(pane_toggle().test_id("toggle").child("Fold it"))
}

#[test]
fn a_group_owner_s_expressions_style_its_parts_and_a_root_s_variables_their_sizes() {
    let mut app = start::<Paning>();
    app.wait_for("Folds the pane.").unwrap();
    let width = |app: &Headless| {
        app.screen()
            .layout("id:content")
            .unwrap()
            .map_or(0.0, |n| n.bounds.size.width.0)
    };
    // `w-(--pane-width)`: the provider's `--pane-width` (10rem).
    assert_eq!(width(&app), 160.0);
    // The toggle is named by its label and calls the context's function.
    let toggle = app
        .screen()
        .accessibility(Some("id:toggle"))
        .unwrap()
        .unwrap();
    assert_eq!(toggle.name, "Fold");
    app.press("id:toggle").unwrap();
    // `data-state={folded ? "folded" : "shown"}`: `group-data-[state=folded]:` holds.
    app.wait_for_gone("Folds the pane.", std::time::Duration::from_secs(1))
        .unwrap();
    assert_eq!(width(&app), 0.0);
}

#[component]
fn Sending() -> impl IntoElement {
    use super::sender::{nested_form, sender};
    let sends = signal(0u32);
    let nested = signal(0u32);
    view()
        .child(
            sender()
                .on_send(move || sends.update(|n| *n += 1))
                .child(nsh_base::button().child("Inner").on_press(|| {})),
        )
        .child(nested_form().on_send(move || nested.update(|n| *n += 1)))
        .child(text(move || format!("Sends {}", sends.get())))
        .child(text(move || format!("Nested {}", nested.get())))
}

#[test]
fn a_form_submits_on_return_in_a_field_and_by_its_submit_buttons() {
    let mut app = start::<Sending>();
    app.wait_for("Sent 0").unwrap();
    // `type="submit"` inside the form: its onSubmit, then the app's callback.
    app.press("text:Send").unwrap();
    app.wait_for("Sent 1").unwrap();
    app.wait_for("Sends 1").unwrap();
    // Return in its one-line field: HTML's implicit submission.
    app.type_text("label:Message", "hi").unwrap();
    app.submit("label:Message").unwrap();
    app.wait_for("Sent 2").unwrap();
    // `form="sender-form"` outside it: that form.
    app.press("text:Send from outside").unwrap();
    app.wait_for("Sent 3").unwrap();
    // A plain button, and the caller's own button in it, submit nothing.
    app.press("text:Not a submit").unwrap();
    app.press("text:Inner").unwrap();
    app.wait_for("Sent 3").unwrap();
    assert!(app.screen().shows("Sends 3"));
    // A form below the root: seen by its subtree.
    app.press("text:Go").unwrap();
    app.wait_for("Nested 1").unwrap();
    assert!(app.screen().shows("Sent 3"));
}

#[component]
fn Toolboxing() -> impl IntoElement {
    let busy = signal(false);
    let listening = signal(false);
    view()
        .child(
            super::toolbox::toolbox()
                .name("acme")
                .busy(busy)
                .has_new(listening),
        )
        .child(
            nsh_base::button()
                .test_id("busy")
                .on_press(move || busy.update(|b| *b = !*b))
                .child("Toggle busy"),
        )
        .child(
            nsh_base::button()
                .test_id("listen")
                .on_press(move || listening.update(|b| *b = !*b))
                .child("Toggle listening"),
        )
}

#[test]
fn jsx_given_to_slots_comes_and_goes_with_its_condition() {
    let mut app = start::<Toolboxing>();
    app.wait_for("acme").unwrap();
    assert!(
        app.wait_for_gone("New", std::time::Duration::from_millis(50))
            .is_ok()
    );
    app.press("id:listen").unwrap();
    app.wait_for("New").unwrap();
    app.press("id:busy").unwrap();
    app.wait_for("Busy").unwrap();
    app.press("id:busy").unwrap();
    app.wait_for_gone("Busy", std::time::Duration::from_secs(1))
        .unwrap();
    app.press("id:listen").unwrap();
    app.wait_for_gone("New", std::time::Duration::from_secs(1))
        .unwrap();
    app.wait_for("acme").unwrap();
}

#[component]
fn Folding() -> impl IntoElement {
    view()
        .child(
            view()
                .w(px(400.0))
                .child(super::fold::fold().test_id("narrow")),
        )
        .child(
            view()
                .w(px(600.0))
                .child(
                    super::fold::fold()
                        .test_id("wide")
                        .side(Some(super::fold::FoldSide {
                            title: Some("Side".into()),
                            children: Some("More of it".into()),
                        })),
                ),
        )
}

#[test]
fn a_group_s_data_attribute_follows_a_state_set_from_its_width() {
    let mut app = start::<Folding>();
    app.wait_for("id:wide").unwrap();
    app.settle();
    let mark = |id: &str| {
        let nodes = app.screen().layout_nodes();
        let at = nodes
            .iter()
            .find(|n| n.test_id.as_deref() == Some(id))
            .unwrap()
            .id;
        let inner = nodes.iter().find(|n| n.parent == at).unwrap().id;
        let first = nodes.iter().find(|n| n.parent == inner).unwrap();
        first.bounds.size.width.0
    };
    // 30rem is 480pt: narrow at 400, wide at 600.
    assert_eq!(mark("narrow"), 32.0);
    assert_eq!(mark("wide"), 64.0);
    // A struct's nodes, its `children` among them.
    app.wait_for("text:Side").unwrap();
    app.wait_for("text:More of it").unwrap();
}

#[component]
fn Signing() -> impl IntoElement {
    use super::signs::{PartialSignLabels, sign, sign_board, sign_note};
    let shut = signal(SharedString::from("Closed"));
    view()
        // Outside a board: agentui's defaults.
        .child(view().test_id("alone").child(sign().open(true)))
        .child(
            sign_board()
                .test_id("board")
                .labels(PartialSignLabels {
                    open: Some("Welcome".into()),
                    ..Default::default()
                })
                .child(
                    sign_board()
                        .test_id("inner")
                        .labels(move || PartialSignLabels {
                            shut: Some(shut.get()),
                            ..Default::default()
                        })
                        // The inner board's shut over the outer's open.
                        .child(sign().test_id("open").open(true))
                        .child(sign_note().test_id("note"))
                        // Its own over both.
                        .child(sign().open(false).labels(PartialSignLabels {
                            shut: Some("Gone".into()),
                            ..Default::default()
                        })),
                ),
        )
        .child(
            nsh_base::button()
                .test_id("later")
                .on_press(move || shut.set("Locked".into()))
                .child("Lock"),
        )
}

#[test]
fn labels_a_context_gives_merge_level_by_level() {
    let mut app = start::<Signing>();
    app.wait_for("text:Welcome").unwrap();
    let screen = app.screen();
    // Outside any board the defaults; inside, each level's own over the one around it.
    assert_eq!(screen.count("text:Open").unwrap(), 1);
    assert_eq!(screen.count("text:Welcome").unwrap(), 1);
    assert_eq!(screen.count("text:Closed").unwrap(), 1);
    assert_eq!(screen.count("text:Gone").unwrap(), 1);
    assert_eq!(screen.count("text:Shut").unwrap(), 0);
    // The function label, the default's.
    assert_eq!(screen.count("text:2 signs").unwrap(), 2);
    // A board's labels that change reach what it holds.
    app.press("id:later").unwrap();
    app.wait_for("text:Locked").unwrap();
    assert_eq!(app.screen().count("text:Closed").unwrap(), 0);
}

#[component]
fn Picking() -> impl IntoElement {
    use super::facts::{FactLineLevel, pick, picks};
    let shown = signal(true);
    view()
        .child(
            picks().test_id("full").child(
                pick()
                    .test_id("pick")
                    .label("acme")
                    .level(FactLineLevel::High)
                    .current(true)
                    .note(Some("1h ago".into())),
            ),
        )
        .child(
            picks()
                .test_id("none")
                .is_empty(true)
                .empty(text("Nothing here")),
        )
        .child(picks().test_id("bare"))
        .child(picks().is_empty(move || !shown.get()).child(when(
            move || shown.get(),
            || pick().label("sam").level(FactLineLevel::Low),
        )))
        .child(
            nsh_base::button()
                .test_id("hide")
                .on_press(move || shown.set(false))
                .child("Hide"),
        )
}

#[test]
fn a_line_of_runs_is_one_text_and_children_are_tested_as_present() {
    let mut app = start::<Picking>();
    app.wait_for("text:acme").unwrap();
    let screen = app.screen();
    // Present facts only, a dot between them, one line of text.
    assert_eq!(screen.count("text:High · Seen 1h ago").unwrap(), 1);
    assert_eq!(screen.count("text:Low").unwrap(), 1);
    // `aria-current`: nsh-base's selected button.
    assert!(screen.accessibility_state("id:pick").unwrap().selected);
    // No children, or the app saying there are none: its words, else its default.
    assert_eq!(screen.count("text:Nothing here").unwrap(), 1);
    assert_eq!(screen.count("text:None").unwrap(), 1);
    app.press("id:hide").unwrap();
    app.wait_for_gone("text:Low", std::time::Duration::from_secs(1))
        .unwrap();
    assert_eq!(app.screen().count("text:None").unwrap(), 2);
}
