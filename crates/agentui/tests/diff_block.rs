//! DiffBlock from Rust, headless: a unified diff in
//! code blocks, a file each, its counts, numbers, signs and hunk headers,
//! folded past `lines`.

use agentui::components;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const PATCH: &str = "diff --git a/src/app.ts b/src/app.ts
--- a/src/app.ts
+++ b/src/app.ts
@@ -1,2 +1,3 @@
-export const label = \"draft\";
+export const label = \"ready\";
+export const enabled = true;
 export const count = 1;
@@ -10,1 +11,1 @@
-old tail
+new tail
diff --git a/old.txt b/new.txt
similarity index 100%
rename from old.txt
rename to new.txt
";

fn long_patch() -> String {
    let mut p = String::from("--- a/settings.ts\n+++ b/settings.ts\n@@ -1,0 +1,22 @@\n");
    for i in 1..=22 {
        p.push_str(&format!("+export const item{i} = {i};\n"));
    }
    p
}

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Diffs() -> impl IntoElement {
    view()
        .w(px(480.0))
        .p_4()
        .gap_4()
        .child(components::diff_block().diff(PATCH))
        .child(
            components::diff_block()
                .test_id("long")
                .diff(long_patch())
                .lines(Some(12)),
        )
}

#[test]
fn files_show_their_names_counts_lines_and_hunks() {
    let mut app = start::<Diffs>();
    app.wait_for("text:src/app.ts").unwrap();
    // Its counts, the rename's name, both hunks' headers (a file of several).
    for t in [
        "+3 −2",
        "old.txt → new.txt",
        "@@ -1,2 +1,3 @@",
        "@@ -10,1 +11,1 @@",
        "No lines changed",
    ] {
        app.wait_for(&format!("text:{t}")).unwrap();
    }
    // Lines with their numbers (a removed one's in the old file) and signs.
    for t in ["export const enabled = true;", "+", "−", "3", "11"] {
        app.wait_for(&format!("text:{t}")).unwrap();
    }
}

#[test]
fn a_long_file_folds_and_counts_its_lines() {
    let mut app = start::<Diffs>();
    app.wait_for("text:22 lines").unwrap();
    app.wait_for("text:export const item12 = 12;").unwrap();
    assert!(!app.screen().texts().contains(&"export const item13 = 13;"));
    // The text clears the gutter (16pt for two digits), its sign and their gaps: 38pt more.
    let x = |q: &str| app.screen().layout(q).unwrap().unwrap().bounds.origin.x.0;
    let card = x("id:long");
    assert_eq!(x("text:export const item1 = 1;") - card, 1.0 + 16.0 + 38.0);
    assert_eq!(x("text:/^12$/") - card, 1.0 + 12.0);
    app.press("text:Show all").unwrap();
    app.wait_for("text:export const item22 = 22;").unwrap();
}
