//! What typing costs in the editor the composer is to be put on (nsh-base's
//! RichEditor, agentui's Lexical), holding 10,000
//! characters: one key at a time, from the key to the commit that shows its
//! change. Run on demand: `cargo test --release --test rows_composer --
//! --ignored --nocapture --test-threads 1`.

use std::time::{Duration, Instant};

use nsh_base::rich_editor::{
    extensions::starter,
    model::Schema,
    state::{EditorState, EditorStateConfig},
    view::{EditorSession, NodeViews, rich_editor},
};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use serde_json::{Value, json};

/// Characters the document holds.
const CHARS: usize = 10_000;
/// Keys typed, each timed.
const KEYS: usize = 200;

/// `paragraphs` paragraphs of made-up words, `CHARS` characters in all.
fn document(paragraphs: usize) -> Value {
    let words = "the quick note about acme and sam on linux-box ";
    let per = CHARS / paragraphs;
    let para: String = words.chars().cycle().take(per).collect();
    let content: Vec<Value> = (0..paragraphs)
        .map(|_| json!({"type": "paragraph", "content": [{"type": "text", "text": para}]}))
        .collect();
    json!({"type": "doc", "content": content})
}

fn session(doc: Value) -> EditorSession {
    let schema = Schema::new(starter::schema_spec()).unwrap();
    let plugins = starter::plugins(&schema);
    let doc = schema.node_from_json(&doc).unwrap();
    let state =
        EditorState::create(EditorStateConfig::new(schema).doc(doc).plugins(plugins)).unwrap();
    EditorSession::new(state, NodeViews::new())
}

#[derive(Clone, PartialEq, Props)]
struct ComposerProps {
    session: Option<EditorSession>,
}

/// The editor at a composer's width, its text's length shown as it changes.
#[component]
fn Composer(props: ComposerProps) -> impl IntoElement {
    let session = props.session.expect("a session");
    let length = {
        let session = session.clone();
        move || session.state().doc().text_content().chars().count()
    };
    let shown = signal(length());
    view()
        .child(
            view().test_id("editor").w(px(720.0)).h(px(400.0)).child(
                rich_editor()
                    .editor(session)
                    .size_full()
                    .on_change(move |_: &_| shown.set(length())),
            ),
        )
        .child(text(move || format!("Length {}", shown.get())))
}

fn start(doc: Value) -> Headless {
    let config = EngineConfig::new(nsh_testing::windowed_root_with::<Composer>(move || {
        ComposerProps {
            session: Some(session(doc.clone())),
        }
    }));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for(&format!("text:Length {CHARS}")).unwrap();
    app
}

/// Each key's time from the key to the commit that shows it, sorted.
fn type_keys(paragraphs: usize) -> Vec<Duration> {
    let mut app = start(document(paragraphs));
    let mut times = Vec::with_capacity(KEYS);
    for i in 1..=KEYS {
        let started = Instant::now();
        app.type_text("id:editor", "a").unwrap();
        app.wait_for(&format!("text:Length {}", CHARS + i)).unwrap();
        times.push(started.elapsed());
    }
    times.sort();
    times
}

fn report(name: &str, times: &[Duration]) {
    let at = |q: f64| times[((times.len() as f64 - 1.0) * q).round() as usize];
    println!(
        "{CHARS} characters, {name}: key to commit median {:?}, p95 {:?}, max {:?}",
        at(0.5),
        at(0.95),
        times[times.len() - 1]
    );
}

#[test]
#[ignore]
fn typing_in_10k_characters() {
    report("one paragraph", &type_keys(1));
    report("100 paragraphs", &type_keys(100));
}

#[test]
fn typing_in_10k_characters_commits_each_key() {
    let mut app = start(document(100));
    app.type_text("id:editor", "ab").unwrap();
    app.wait_for(&format!("text:Length {}", CHARS + 2)).unwrap();
}

/// agentui's composer (crate::components::Composer) holding `CHARS`
/// characters in one line, its value's length shown as it changes: each key
/// goes through the composer's value (`ValueChange`) to the commit.
#[component]
fn RealComposer() -> impl IntoElement {
    use agentui::components::{self, ComposerPart};
    let words = "the quick note about acme and sam on linux-box ";
    let first: String = words.chars().cycle().take(CHARS).collect();
    let value = signal(vec![ComposerPart::text(first)]);
    view()
        .child(
            view().w(px(720.0)).child(
                components::composer()
                    .value(move || Some(value.get()))
                    .on_value_change(move |e: &components::ComposerEvent| {
                        if let components::ComposerEvent::ValueChange(v, _) = e {
                            value.set(v.clone());
                        }
                    })
                    .child(components::composer_editor())
                    .child(components::composer_toolbar().child(components::composer_submit())),
            ),
        )
        .child(text(move || {
            format!(
                "Length {}",
                components::composer_text(&value.get()).chars().count()
            )
        }))
}

fn start_real() -> Headless {
    let root =
        nsh_testing::windowed_root::<RealComposer>().tokens(agentui::theme::snapshot_tokens());
    let mut app = Headless::start(EngineConfig::new(root)).expect("the engine starts");
    app.wait_for(&format!("text:Length {CHARS}")).unwrap();
    app
}

#[test]
#[ignore]
fn typing_in_the_composer_with_10k_characters() {
    let mut app = start_real();
    let mut times = Vec::with_capacity(KEYS);
    for i in 1..=KEYS {
        let started = Instant::now();
        app.type_text("id:composer:editor", "a").unwrap();
        app.wait_for(&format!("text:Length {}", CHARS + i)).unwrap();
        times.push(started.elapsed());
    }
    println!("the composer's first keys: {:?}", &times[..4]);
    times.sort();
    report("the composer", &times);
}

#[test]
fn typing_in_the_composer_commits_each_key() {
    let mut app = start_real();
    app.type_text("id:composer:editor", "ab").unwrap();
    app.wait_for(&format!("text:Length {}", CHARS + 2)).unwrap();
}
