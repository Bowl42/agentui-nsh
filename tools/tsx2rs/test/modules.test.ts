// A crate directory's mod.rs lists (rust.ts `moduleLists`): each module
// declared and re-exported once, an explicit re-export left as it is.
import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { moduleLists, namesIn, placeRegistrations, reexportedComponents } from "../src/rust.ts";

const split = `//! Components.

pub mod alpha;
pub mod beta;

pub use alpha::*;
pub use crate::other::{Thing, thing};
pub use beta::*;
pub use alpha::*;
pub use beta::*;
pub use gamma::{Gamma, gamma};
`;

test("a stale second run of re-exports is dropped, not kept beside the first", () => {
  const out = moduleLists(split, ["alpha", "beta", "gamma"]);
  assert.equal(out.match(/^pub use alpha::\*;$/gm)?.length, 1);
  assert.equal(out.match(/^pub use beta::\*;$/gm)?.length, 1);
  assert.match(out, /^pub use crate::other::\{Thing, thing\};$/m);
  assert.match(out, /^pub mod gamma;$/m);
});

test("a module added is re-exported whole unless it is re-exported another way", () => {
  const out = moduleLists(split, ["alpha", "beta", "gamma", "delta"], ["gamma", "delta"]);
  assert.match(out, /^pub use delta::\*;$/m);
  assert.doesNotMatch(out, /^pub use gamma::\*;$/m);
  assert.match(out, /^pub use gamma::\{Gamma, gamma\};$/m);
});

test("an inner glob its module already re-exports whole is dropped, another kept", () => {
  const text = `pub mod alpha;\n\npub use alpha::*;\npub use alpha::inner::*;\npub use alpha::other::*;\n`;
  const out = moduleLists(text, ["alpha"], [], (m) => (m === "alpha" ? ["inner"] : []));
  assert.doesNotMatch(out, /^pub use alpha::inner::\*;$/m);
  assert.match(out, /^pub use alpha::other::\*;$/m);
  assert.match(out, /^pub use alpha::\*;$/m);
});

test("a module whose file is gone is neither declared nor re-exported", () => {
  const out = moduleLists(split, ["alpha"]);
  assert.doesNotMatch(out, /^pub mod beta;$/m);
  assert.doesNotMatch(out, /^pub use beta::\*;$/m);
  assert.equal(out.match(/^pub use alpha::\*;$/gm)?.length, 1);
});

test("a name one glob declares and another's #[component] makes is re-exported explicitly, once", () => {
  const text = `pub mod picker;\npub mod widget;\n\npub use picker::*;\npub use widget::*;\n`;
  const sources: Record<string, string> = {
    picker: "pub struct WidgetElement {\n    pub id: u32,\n}\n",
    widget: "#[component(methods = WidgetMethods)]\npub fn Widget(props: WidgetProps) -> impl IntoElement {}\n",
  };
  assert.deepEqual(namesIn(sources.widget), { own: [], made: ["WidgetElement"] });
  const names = (m: string) => namesIn(sources[m] ?? "");
  const once = moduleLists(text, ["picker", "widget"], [], () => [], names);
  assert.equal(once.match(/^pub use picker::WidgetElement;$/gm)?.length, 1);
  assert.match(once, /^\/\/ `WidgetElement` is picker's, not the element `#\[component\] Widget` makes$/m);
  // After the globs, apart from them.
  assert.ok(once.indexOf("pub use widget::*;\n\n//") > 0);
  assert.equal(moduleLists(once, ["picker", "widget"], [], () => [], names), once);
});

test("a name only made, or declared by two globs, gets no explicit re-export", () => {
  const text = `pub mod a;\npub mod b;\npub mod c;\n\npub use a::*;\npub use b::*;\npub use c::*;\n`;
  const sources: Record<string, string> = {
    a: "pub struct SharedElement;\n#[component]\npub fn Lone(props: LoneProps) -> impl IntoElement {}\n",
    b: "pub struct SharedElement;\n",
    c: "#[component]\npub fn Shared(props: SharedProps) -> impl IntoElement {}\n",
  };
  const out = moduleLists(text, ["a", "b", "c"], [], () => [], (m) => namesIn(sources[m] ?? ""));
  assert.doesNotMatch(out, /^pub use \w+::\w+;$/m);
});

test("a directory's registrations stay where they stood, the hand's lines around them kept", () => {
  const lib = [
    "// Component registry",
    "use nsh_core::prelude::*;",
    "pub fn register(registry: &mut Registry) {",
    "    registry",
    "        // hand additions",
    "        .register::<ui::Beta>()",
    "        .register::<components::Gamma>()",
    "        .module::<components::Gamma>()",
    "        .class::<ui::Controller>();",
    "}",
    "",
  ].join("\n");
  const ui = placeRegistrations(lib, "ui", ["Beta", "Alpha"]);
  assert.match(ui, /\/\/ hand additions\n {8}\.register::<ui::Alpha>\(\)\n {8}\.register::<ui::Beta>\(\)\n {8}\.register::<components::Gamma>\(\)/);
  const both = placeRegistrations(ui, "components", ["Gamma", "Delta"]);
  assert.match(both, /<ui::Beta>\(\)\n {8}\.register::<components::Delta>\(\)\n {8}\.register::<components::Gamma>\(\)\n {8}\.module::<components::Gamma>\(\)\n {8}\.class::<ui::Controller>\(\);/);
  // Run again: the same text.
  assert.equal(placeRegistrations(both, "components", ["Delta", "Gamma"]), both);
  // A directory with none yet: at the end of the chain.
  assert.match(placeRegistrations(lib, "extra", ["Zeta"]), /\.class::<ui::Controller>\(\)\n {8}\.register::<extra::Zeta>\(\);/);
});

test("components a mod.rs re-exports from elsewhere in the crate count as its own", () => {
  const src = mkdtempSync(join(tmpdir(), "reexport-"));
  mkdirSync(join(src, "shell"));
  writeFileSync(join(src, "shell", "fold.rs"), "pub struct FoldProps {}\n#[component(methods = FoldMethods)]\npub fn Fold(props: FoldProps) -> impl IntoElement {}\npub fn fold_helper() {}\n");
  const mod = "pub mod a;\n\npub use crate::shell::fold::{\n    Fold, FoldProps,\n    fold_helper,\n};\npub use crate::missing::Gone;\npub use a::*;\n";
  assert.deepEqual(reexportedComponents(mod, src), ["Fold"]);
});
