// Shared lowering capabilities (rules.md) on the tool's own
// React fixtures: state lowering, contexts across files, keyed and
// virtualized lists, DOM measurement. The same fixtures are generated into
// the crate and run headless by `cargo test` (crates/agentui/src/fixtures).
import assert from "node:assert/strict";
import { before, describe, test } from "node:test";
import type { FileIR } from "../src/core/ir.ts";
import { createProject } from "../src/core/program.ts";
import { analyzeFile } from "../src/core/react.ts";
import { emitFile, negate } from "../src/core/rust/emit.ts";
import { parse, parseStatements, Tx } from "../src/core/rust/stmt.ts";
import { agentuiPack, agentuiTokens, agentuiUtilities, agentuiVariants } from "../src/packs/agentui/index.ts";
import { agentuiTarget } from "../src/packs/agentui/target.ts";
import { shadcnPack } from "../src/packs/shadcn/index.ts";
import { reactFixture, skipTs } from "./setup.ts";

describe("typed expressions", { skip: skipTs }, () => {
  const tx = () =>
    new Tx({
      name: (n) =>
        (
          ({
            count: { read: "count.get()", type: "f64", kind: "signal", target: "count" },
            setCount: { read: "count", type: "f64", kind: "setter", target: "count" },
            label: { read: "props.label.get()", type: "Option<SharedString>", kind: "value" },
            title: { read: "title()", type: "SharedString", kind: "value" },
            size: { read: "props.size.get()", type: "usize", kind: "value" },
          }) as Record<string, import("../src/core/rust/stmt.ts").Name>
        )[n],
    });

  test("numbers are f64, other numeric types converted where read", () => {
    assert.equal(tx().expr(parse("count * 2")).code, "count.get() * 2.0");
    assert.equal(tx().expr(parse("size + 1")).code, "(props.size.get() as f64) + 1.0");
  });

  test("?? and truthiness follow JS", () => {
    assert.equal(tx().expr(parse(`label ?? "Count"`)).code, `props.label.get().unwrap_or(SharedString::from("Count"))`);
    assert.equal(tx().cond(parse("label")), "props.label.get().as_ref().is_some_and(|v| !v.is_empty())");
    assert.equal(tx().cond(parse("!count")), "!(count.get() != 0.0)");
  });

  test("templates format, string lengths count UTF-16 units", () => {
    assert.equal(tx().expr(parse("`${title}: ${count}`")).code, `SharedString::from(format!("{}: {}", title(), count.get()))`);
    assert.equal(tx().expr(parse("title.length")).code, "js::len(&title())");
  });

  test("a setter's updater reads the value untracked", () => {
    assert.equal(tx().exprStmt(parse("setCount((c) => c + 1)")), "{ let c = count.get_untracked(); count.set(c + 1.0) };");
  });

  test("names Rust cannot take raw take a trailing underscore", async () => {
    const { rustIdent } = await import("../src/core/types.ts");
    const { rustName } = await import("../src/core/rust/stmt.ts");
    assert.equal(rustIdent("self"), "self_");
    assert.equal(rustIdent("type"), "r#type");
    assert.equal(rustName("self"), "self_");
  });

  test("a const array pushed to is mutable; forEach is a loop whose return goes on", () => {
    const b = tx().block(parseStatements(`const xs: string[] = []; [title].forEach((t, i) => { if (i > 0) return; xs.push(t); });`));
    assert.equal(b, `{ let mut xs: Vec<SharedString> = vec![]; for (i, t) in (vec![title()]).iter().enumerate() { if (i as f64) > 0.0 { continue; } xs.push(t.clone()); } }`);
  });

  test("a regular expression's matches: UTF-16 indexes and groups through crate::js", () => {
    const names: Record<string, import("../src/core/rust/stmt.ts").Name> = { re: { read: "&RE", type: "Pattern/g", kind: "value" }, text: { read: "text()", type: "SharedString", kind: "value" } };
    const t = new Tx({ name: (n) => names[n] });
    const b = t.block(parseStatements("let at = 0; for (const m of text.matchAll(re)) { at = m.index + m[0].length; }"));
    assert.equal(b, "{ let mut at: f64 = 0.0; for m in (js::match_all(&text(), &RE)).iter() { at = m.index + js::len(&m.group(0)); } }");
    assert.equal(t.expr(parse("re.test(text)")).code, "RE.test(&text())");
  });

  test("what it cannot type is a Todo", () => {
    assert.throws(() => tx().expr(parse("document.title")), /document/);
  });
});

describe("objects, destructuring, loops and collections", { skip: skipTs }, () => {
  const structs: Record<string, Record<string, string>> = {
    Size: { width: "f32", height: "f64" },
    PartialSize: { width: "Option<f32>", height: "Option<f64>" },
  };
  const tx = () =>
    new Tx({
      name: (n) =>
        (
          ({
            size: { read: "size()", type: "Size", kind: "value" },
            given: { read: "props.given.get()", type: "Option<PartialSize>", kind: "value" },
            w: { read: "w()", type: "f64", kind: "value" },
            xs: { read: "xs.get()", type: "Vec<f64>", kind: "signal", target: "xs" },
            sizes: { read: "props.sizes.get()", type: "Vec<Size>", kind: "value" },
            pick: { read: "props.pick.get()", type: "Option<Size>", kind: "value" },
            byName: { read: "by_name.get()", type: "HashMap<SharedString, Size>", kind: "signal", target: "by_name" },
          }) as Record<string, import("../src/core/rust/stmt.ts").Name>
        )[n],
      struct: (t) => structs[t],
      fields: (t) => structs[t] && Object.fromEntries(Object.entries(structs[t]).map(([k, v]) => [k, v.replace(/f32/, "f64")])),
    });

  test("an object literal is its struct; a spread of the same type is struct update syntax", () => {
    assert.equal(tx().exprAs(parse("{ width: w, height: 2 }"), "Size").code, "Size { width: (w() as f32), height: 2.0 }");
    assert.equal(tx().exprAs(parse("{ width: w }"), "Size").code, "Size { width: (w() as f32), ..Default::default() }");
    assert.equal(tx().exprAs(parse("{ ...size, height: 1 }"), "Size").code, "Size { height: 1.0, ..size() }");
  });

  test("a later spread of a Partial sets the fields it holds", () => {
    const v = tx().expr(parse("{ ...size, ...given }"));
    assert.equal(v.type, "Size");
    assert.match(v.code, /let mut o = Size \{ \.\.size\(\) \}; if let Some\(s\) = props\.given\.get\(\) \{ if let Some\(v\) = s\.width \{ o\.width = v; \}/);
  });

  test("array literals with spreads, Math.max over a spread, reduce, flatMap", () => {
    assert.equal(tx().expr(parse("[...xs, 1]")).code, "{ let mut v: Vec<f64> = Vec::new(); v.extend(xs.get()); v.push(1.0); v }");
    assert.equal(tx().expr(parse("Math.max(0, ...xs)")).code, "xs.get().iter().fold(f64::NEG_INFINITY.max(0.0), |a, x| a.max(*x))");
    assert.equal(tx().expr(parse("xs.reduce((a, x) => a + x, 0)")).code, "xs.with(|w| w.iter().fold(0.0, |a, x| a + *x))");
    assert.equal(tx().expr(parse("sizes.flatMap(({ height }) => [height, height])")).type, "Vec<f64>");
  });

  test("forEach and C-style for loops; a string built by += is a String", () => {
    const body = tx().lambdaBody(parse("function f() { let d = \"\"; sizes.forEach((s, i) => { for (let x = 0; x < s.height; x++) { if (x === i) continue; d += `${x},` } }); return d }"), "SharedString").code;
    assert.match(body, /let mut d: String = SharedString::from\(""\)\.to_string\(\);/);
    assert.match(body, /props\.sizes\.with\(\|w\| for \(i, s\) in w\.iter\(\)\.enumerate\(\) \{/);
    // The variable steps before each pass but the first, so `continue` steps it as JS's does.
    assert.match(body, /let mut x: f64 = 0\.0; let mut first_x = true; loop \{ if !first_x \{ x \+= 1\.0; \} first_x = false; let go_x: bool = x < s\.height; if !go_x \{ break; \}/);
    assert.match(body, /d\.push_str\(&format!\("\{\},", x\)\);/);
    assert.match(body, /SharedString::from\(d\.clone\(\)\)/);
  });

  test("a list's length and index borrow a name rather than clone it", () => {
    const t = tx();
    const out = t.within({ row: { read: "row.clone()", type: "Vec<bool>", kind: "value" } }, () => [t.expr(parse("row.length")).code, t.expr(parse("row[2]")).code]);
    assert.deepEqual(out, ["(row.len() as f64)", "row.get(2).cloned()"]);
  });

  test("a list's slice with a negative index counts from the end", () => {
    assert.equal(tx().expr(parse("xs.slice(0, -1)")).code, "xs.with(|w| js::slice_list(w, 0.0, Some(-1.0)))");
    assert.equal(tx().expr(parse("xs.slice(1, 3)")).code, "xs.with(|w| w.iter().skip(1).take(3.saturating_sub(1)).cloned().collect::<Vec<_>>())");
  });

  test("destructuring in a declaration, a callback's parameter and a for-of", () => {
    assert.equal(tx().stmt(parseStatements("const { width, height: h } = size")[0]), "let d0 = size(); let width: f64 = (d0.width as f64); let h: f64 = d0.height;");
    assert.match(tx().expr(parse("sizes.some(({ height }) => height > 1)")).code, /iter\(\)\.any\(\|it\| it\.height > 1\.0\)/);
    const loop = tx().block(parseStatements("let n = 0; for (const { height } of sizes) { if (height > 1) continue; n += height }"));
    assert.match(loop, /for x in props\.sizes\.get\(\)\.iter\(\) \{ if x\.height > 1\.0 \{ continue; \} n \+= x\.height; \}/);
  });

  test("Map and Set: collected from entries, read by key", () => {
    const m = tx().expr(parse("new Map(sizes.map((s) => [s.height, s]))"));
    assert.equal(m.type, "HashMap<f64, Size>");
    assert.match(m.code, /\.collect::<HashMap<_, _>>\(\)$/);
    assert.equal(tx().expr(parse(`byName.get("a")`)).code, `by_name.with(|w| w.get(&SharedString::from("a")).cloned())`);
    assert.equal(tx().expr(parse("new Set(xs).has(1)")).code, "(xs.get().into_iter().collect::<HashSet<_>>()).contains(&1.0)");
  });

  test("an optional chain to an optional field is one Option", () => {
    const v = tx().expr(parse("given?.height"));
    assert.equal(v.type, "Option<f64>");
    assert.equal(v.code, "props.given.get().as_ref().and_then(|v| v.height)");
  });

  test("an Option narrowed by its test is its value in the branch", () => {
    assert.equal(tx().expr(parse("pick ? pick.height : 0")).code, "if let Some(pick) = props.pick.get() { pick.height } else { 0.0 }");
    assert.equal(tx().cond(parse("pick !== undefined && pick.height > 1")), "if let Some(pick) = props.pick.get() { pick.height > 1.0 } else { false }");
  });
});

describe("state, contexts, lists and measurement on fixtures", { skip: skipTs }, () => {
  const irs = new Map<string, FileIR>();
  const target = agentuiTarget("test");
  before(() => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    for (const f of project.files) irs.set(project.rel(f.fileName), analyzeFile(project, f, { packs }));
    target.file = (module) => irs.get(`${module.replace(/^@\//, "src/")}.tsx`);
    target.virtualList = (file) => file.endsWith("/conversation.tsx");
  });
  const emit = (name: string) => {
    const r = emitFile(irs.get(`src/components/${name}.tsx`)!, target);
    assert.deepEqual(
      r.gaps.filter((g) => g.kind === "todo").map((g) => g.what),
      [],
    );
    return r.rust;
  };

  test("useState, useMemo, a derived const and an effect on its deps", () => {
    const r = emit("counter");
    assert.match(r, /let count = signal::<f64>\(untracked\(\|\| props\.start\.get\(\)\)\);/);
    assert.match(r, /let doubled = computed\(move \|\| -> f64 \{ count\.get\(\) \* 2\.0 \}\);/);
    assert.match(r, /let title = move \|\| -> SharedString \{ props\.label\.get\(\)\.unwrap_or\(SharedString::from\("Count"\)\) \};/);
    // The deps are read, the body untracked; the returned cleanup is the effect's.
    assert.match(r, /effect\(move \|\| \{ count\.with\(\|_\| \(\)\); untracked\(move \|\| \{/);
    assert.match(r, /cleanup\(move \|\| \{ timer\.cancel\(\); \}\)/);
    assert.match(r, /\.on_press\(move \|\| \{ \{ let c = count\.get_untracked\(\); count\.set\(c \+ 1\.0\) \}; \}\)/);
    assert.match(r, /format!\("\{\}: \{\} \(\{\}\)", title\(\), count\.get\(\), doubled\.get\(\)\)/);
  });

  test("a keyed map is each, its row's fields read without a clone of the row", () => {
    const r = emit("counter");
    assert.match(r, /each\(move \|\| props\.items\.get\(\), \|it: &Items\| it\.id\.clone\(\), move \|item, _\|/);
    assert.match(r, /item\.with\(\|v\| v\.name\.clone\(\)\)/);
  });

  test("a context: its type, its provider, and a reader in another module through its hook", () => {
    const provider = emit("tone");
    assert.match(provider, /pub struct ToneContext\(pub Memo<Tone>\);/);
    assert.match(provider, /provide_context\(ToneContext\(computed\(move \|\| props\.tone\.get\(\)\)\)\);/);
    const reader = emit("tone-label");
    assert.match(reader, /let tone = use_context::<super::tone::ToneContext>\(\)\.map\(\|c\| c\.0\);/);
    assert.match(reader, /tone\.map_or\(Tone::Plain, \|m\| m\.get\(\)\)\) == Tone::Loud/);
  });

  test("a ResizeObserver effect is the element's on_layout; a ref focuses", () => {
    const r = emit("measured");
    assert.match(r, /\.element_ref\(&r#ref\)\s*\.on_layout\(move \|b: &Bounds<Points>\| width\.set\(b\.size\.width\.0 as f64\)\)/);
    assert.doesNotMatch(r, /ResizeObserver|effect\(/);
    assert.match(r, /field\.focus\(\);/);
  });

  test("module consts and functions, objects, destructuring, Map and Set compile (basket)", () => {
    const r = emit("basket");
    assert.match(r, /const LIMIT: f64 = 10\.0;/);
    assert.match(r, /const LIMIT_TWICE: f64 = LIMIT \* 2\.0;/);
    assert.match(r, /fn empty_totals\(\) -> Totals \{/);
    assert.match(r, /fn price_of\(fruits: Vec<Fruit>, picked: Vec<SharedString>\) -> f64/);
    assert.match(r, /let by_id = computed\(move \|\| -> HashMap<SharedString, Fruit>/);
    assert.match(r, /totals\.set\(Totals \{ count: .*\.\.totals\.get\(\) \}\)/s);
  });

  test("early returns are a when per guard; the names a guard tests are narrowed below it", () => {
    const r = emit("notice");
    assert.ok(r.includes("when(move || if props.message.get().is_some() { props.hidden.get() } else { true }, move || view().hidden()).otherwise("));
    assert.match(r, /props\.message\.get\(\)\.unwrap_or_default\(\)\.place == Place::Top/);
  });

  test("an async function is a task; try/catch/finally and then(ok, failed) follow how it settles", () => {
    const r = emit("copier");
    assert.ok(r.includes("let save = move || { spawn(async move {"));
    assert.match(r, /let tried: Result<\(\), \(\)> = async \{ \(async move \{ match set_clipboard\(props\.text\.get\(\)\.to_string\(\)\)\.await \{ ClipboardWrite::Failed => Err\(\(\)\), _ => Ok\(\(\)\) \} \}\)\.await\?; state\.set\(State::Copied\); Ok\(\(\)\) \}\.await; if tried\.is_err\(\) \{ state\.set\(State::Failed\); \}/);
    assert.match(r, /Ok\(_\) => state\.set\(State::Copied\), Err\(_\) => state\.set\(State::Failed\)/);
    assert.ok(r.includes(".on_press(save)"));
  });

  test("a context whose value holds functions is a struct of accessors, called from another module", () => {
    const provider = emit("shelf");
    assert.match(provider, /#\[derive\(Clone, Copy\)\]\npub struct Shelf \{/);
    assert.match(provider, /pub set_count: Stored<std::rc::Rc<dyn Fn\(f64\)>>,/);
    assert.match(provider, /pub struct ShelfContext\(pub Shelf\);/);
    assert.match(provider, /let shelf = Shelf \{ count: computed\(move \|\| count\.get\(\)\),/);
    assert.match(provider, /set_count: stored\(std::rc::Rc::new\(move \|a0: f64\| count\.set\(a0\)\) as std::rc::Rc<dyn Fn\(f64\)>\)/);
    assert.match(provider, /provide_context\(ShelfContext\(shelf\)\);/);
    const reader = emit("shelf-item");
    assert.match(reader, /let shelf = use_context::<super::shelf::ShelfContext>\(\)\.map\(\|c\| c\.0\);/);
    assert.match(reader, /\(shelf\.fits\.get\(\)\)\(shelf\.count\.get\(\) \+ 1\.0\)/);
    assert.match(reader, /if let Some\(v\) = shelf \{ \(v\.pick\.get\(\)\)\(\); \}/);
  });

  test("project hooks are functions of closures; a struct of accessors is returned as it is", () => {
    const provider = emit("shelf");
    assert.match(provider, /pub fn use_shelf_or_empty\(\) -> Shelf \{/);
    assert.match(provider, /shelf\.unwrap_or_else\(\|\| Shelf \{ count: computed\(move \|\| 0\.0\)/);
    const reader = emit("shelf-item");
    assert.match(reader, /pub fn use_steps\(step: impl Fn\(\) -> f64 \+ Copy \+ 'static\) -> impl Fn\(\) -> f64 \+ Copy \+ 'static \{/);
    assert.match(reader, /let steps = use_steps\(move \|\| 10\.0\);/);
    assert.match(reader, /let label_of = super::shelf::use_shelf_or_empty\(\);\nlet label = move \|\| -> SharedString \{ label_of\.label\.get\(\) \};/);
  });

  test("an unbounded list is nsh's virtualized List with its keys", () => {
    const r = emit("conversation");
    assert.match(r, /virtual_list\(move \|\| props\.messages\.with\(\|l\| l\.len\(\)\), move \|at\|/);
    assert.match(r, /\.keys\(move \|\| props\.messages\.with\(\|l\| l\.iter\(\)\.map\(\|it\| it\.id\.clone\(\)\)\.collect::<Vec<_>>\(\)\)\)/);
    assert.match(r, /l\.get\(at\.index\(\)\)\.map\(\|v\| v\.mine\)/);
    // The holder's gap between the rows, its padding around them (and no longer its own).
    assert.match(r, /\.row_gap\(px\(8\.0\)\)\.content_padding_x\(px\(16\.0\)\)\.content_padding_y\(px\(8\.0\)\)\.flex_1\(\)/);
    assert.doesNotMatch(r, /\.px_4\(\)|\.py_2\(\)\.child\(virtual_list/);
  });
  test("labels holding functions are one struct with agentui's defaults; the merge is the prop", () => {
    const r = emit("tally");
    assert.match(r, /#\[derive\(Debug, Clone, PartialEq, JsObject\)\]\npub struct TallyLabels \{/);
    assert.match(r, /#\[prop\(default = TallyLabels::default\(\)\.count\)\]\n    pub count: crate::func::Func<dyn Fn\(f64\) -> SharedString>,/);
    assert.match(r, /impl Default for TallyLabels \{/);
    assert.match(r, /count: crate::func::Func\(std::rc::Rc::new\(move \|n: f64\| /);
    assert.match(r, /#\[prop\(default\)\]\npub labels: Prop<TallyLabels>,/);
    assert.ok(r.includes("let all = move || -> TallyLabels { props.labels.get() };"));
    assert.ok(r.includes("(all().of)(props.items.with(|w| w.len() as f64), props.total.get())"));
    // Another component of the file, given some of the labels.
    assert.ok(r.includes(".labels(move || TallyLabels { title: SharedString::from(\"Rows\"), ..Default::default() })"));
    assert.doesNotMatch(r, /PartialTallyLabels/);
    assert.ok(r.includes("let labels = move || -> TallyLabels { props.labels.get() };"));
    // String children are a text prop; a branch of null is no `otherwise`.
    assert.match(r, /pub struct TallyNoteProps \{\n[^}]*pub children: Prop<SharedString>,/);
    assert.ok(r.includes("view().child(when(move || props.open.get(), move || view().child(nsh_core::prelude::text(move || props.children.get()))))\n}"));
  });
  test("an awaited callback prop is an event with a reply the task awaits; its failure's message is caught", () => {
    const r = emit("namer");
    assert.match(r, /Create \{\n\/\/\/ Its `parent`\.\nparent: SharedString,\n\/\/\/ Its `name`\.\nname: SharedString,\n\/\/\/ The app's answer\.\nreply: crate::answer::Reply<\(\)>,\n\},/);
    assert.ok(r.includes("let tried: Result<(), SharedString> = async { ({ let (reply, replied) = crate::answer::reply::<()>(); cx.emit(NamerEvent::Create { parent: props.parent.get(), name: SharedString::from(name.get().trim().to_string()), reply }); replied }).await?;"));
    assert.ok(r.includes("if let Err(reason) = tried { error.set(if !reason.clone().is_empty() { Some(reason.clone()) }"));
    assert.doesNotMatch(r, /onCreate: |pub on_create/);
  });

  test("a compound's context: optional callbacks from a memo, a throwing hook, parts of parts", () => {
    const r = emit("lamp");
    // The context's value and the context share a name: the context is `<Name>Provided`.
    assert.match(r, /pub struct LampContextProvided\(pub LampContext\);/);
    // `onToggle: ((on: boolean) => void) | undefined`: a memo of an optional function.
    assert.match(r, /pub on_toggle: crate::func::MaybeFunc<dyn Fn\(bool\)>,/);
    // The memo of an object the context gives (`useMemo(() => ({ .. }))`) is its struct, made once;
    // a literal union of the props is their enum.
    assert.match(r, /let context = LampContext \{ state: computed\(move \|\| props\.state\.get\(\)\), on_toggle: computed\(move \|\| Some\(crate::func::Func\(/);
    assert.match(r, /provide_context\(LampContextProvided\(context\)\);/);
    // `{ ...defaultLabels, ...labels }` in a memo: the prop as it is.
    assert.ok(r.includes("let labels = move || -> LampLabels { props.labels.get() };"));
    // A hook that throws outside its provider: the context, required; destructured per field.
    assert.ok(r.includes('let lamp = use_context::<LampContextProvided>().map(|c| c.0).expect("useLamp: outside its provider");'));
    assert.ok(r.includes("state() == LampState::On && lamp.on_reset.get().is_some()"));
    // `onToggle?.(x)`: called while there is one; `onClick={onReset}` the same.
    assert.ok(r.includes("if let Some(f) = lamp.on_toggle.get() { (f)(state() == LampState::Off); }"));
    assert.ok(r.includes(".pressed(move || state() != LampState::Off)"));
    assert.ok(r.includes(".on_press(move || { if let Some(f) = lamp.on_reset.get() { f() } })"));
    // `labels[state]`: a match on the enum.
    assert.ok(r.includes("match state() { LampState::Off => o.off.clone(), LampState::Dim => o.dim.clone(), LampState::On => o.on.clone() }"));
    // A part rendering another part that reads the context: a call of its constructor, its
    // literal and expressions passed (`pressed={state !== "off"}`), not the other's body.
    assert.ok(r.includes("self::lamp_button().accessibility_label(move || Some(labels().toggle)).pressed(move || state() != LampState::Off)"));
    assert.ok(r.includes(".selected(move || props.pressed.get())"));
    // A CSS variable its style sets, read by a part's `scale-[calc(..)]`.
    assert.ok(r.includes("provide_context(LampStyleVars { lamp_glow });"));
    assert.ok(r.includes(".scale(move || (1.0 + (style_vars.map_or(0.0, |v| v.lamp_glow.get())) * 0.5) as f32)"));
    // A root of two forms takes its test id on each; classes and an element held in consts.
    assert.match(r, /nsh_base::button\(\)\.part_test_id\(props\.test_id\)/);
    assert.match(r, /view\(\)\.part_test_id\(props\.test_id\)\.relative\(\)\.size_8\(\)\.rounded_full\(\)/);
    assert.doesNotMatch(r, /let (box|halo) = /);
    // A view's `whitespace-nowrap` reaches its texts; an edge mask is nsh's linear mask.
    assert.ok(r.includes(".whitespace_nowrap()"));
    assert.ok(r.includes(".mask_linear(deg(0.0), [(black(), relative(0.50)), (transparent_black(), relative(1.0))])"));
  });

  test("a list built by statements is a memo of its rows' data, shown as keyed rows of the shape pushed", () => {
    const r = emit("pieces");
    assert.match(r, /enum PiecesParts \{\n    H2 \{ heading: SharedString \},\n    MemoPiecesRow \{ task: Task, index: f64 \},\n    Text\(SharedString\),\n\}/);
    assert.ok(r.includes("let built = computed(move || -> PiecesBuilt { let mut parts: Vec<(crate::keyed::Key, PiecesParts)> = Vec::new();"));
    // Keys: given (text), else by place; forEach is a loop whose return goes on to the next item.
    assert.ok(r.includes("crate::keyed::Key::text(1, task.id.clone())"));
    assert.ok(r.includes("crate::keyed::Key::index(2, parts.len())"));
    assert.match(r, /props\.tasks\.with\(\|w\| for \(index, task\) in w\.iter\(\)\.enumerate\(\) \{ if task\.done \{ continue; \}/);
    // A return among the statements ends the build; the component shows its JSX.
    assert.ok(r.includes("return PiecesBuilt { parts, open, ret: 1 };"));
    assert.ok(r.includes("when(move || built.with(|b| b.ret == 1), move || "));
    // The rows: keyed, made as the element pushed, reading its values from the row; no redraw-all.
    assert.ok(r.includes("each(move || built.with(|b| b.parts.clone()), |it: &(crate::keyed::Key, PiecesParts)| it.0.clone(), move |piece, _| match piece.with_untracked(|p| p.0.shape) {"));
    assert.ok(r.includes("PiecesParts::MemoPiecesRow { task: v, .. } => v.title.clone()"));
    assert.ok(r.includes("built.with(|b| b.open)"));
    assert.doesNotMatch(r, /dynamic\(/);
  });
  test("intersection labels take each part's defaults: this file's consts, another module's struct", () => {
    const r = emit("tally-foot");
    assert.match(r, /pub struct TallyFootLabels \{/);
    assert.ok(r.includes("title: super::tally::TallyLabels::default().title,"));
    assert.match(r, /left: crate::func::Func\(std::rc::Rc::new\(move \|n: f64\|/);
    // `{ ...defaultFootLabels, ...labels }`: the prop holds every field already.
    assert.ok(r.includes("let labels = move || -> TallyFootLabels { props.labels.get() };"));
  });
});

describe("records read by a literal union's value (status mark)", { skip: skipTs }, () => {
  const irs = new Map<string, FileIR>();
  const target = agentuiTarget("test");
  before(() => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    for (const f of project.files) irs.set(project.rel(f.fileName), analyzeFile(project, f, { packs }));
    target.file = (module) => irs.get(`${module.replace(/^@\//, "src/")}.tsx`);
  });
  test("a class record by an enum prop is each entry under its value; a choice of records its condition", () => {
    const r = emitFile(irs.get("src/components/mark.tsx")!, target);
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    assert.ok(r.rust.includes("if props.grey.get() && props.tone.get() == MarkTone::Sharp { s.size_2().rotate(deg(45.0)).bg(color::foreground()) }"));
    assert.ok(r.rust.includes("if !props.grey.get() && props.tone.get() == MarkTone::Calm {"));
    // The screen reader's text of an expression names the mark.
    assert.ok(r.rust.includes(".optional_label(move || Some(props.label.get()))"));
    // A record of another union's values by an Option narrowed by its guard: a match.
    assert.match(r.rust, /pub state: Prop<Option<RowMarkState>>,/);
    assert.ok(r.rust.includes(".tone(move || match props.state.get().unwrap_or_default() { RowMarkState::Idle => MarkTone::Calm, RowMarkState::Busy => MarkTone::Sharp, })"));
  });
});

describe("agentui's Tooltip parts held by their trigger (area-shell.ts)", () => {
  test("the trigger's render element holds the hint of the Tooltip's and the Content's props", async () => {
    const { heldTooltips } = await import("../src/core/rust/area-shell.ts");
    const loc = { line: 1, col: 1 } as never;
    const m = "@/components/ui/tooltip";
    const j = {
      k: "el", tag: "Tooltip", tagKind: "component", module: m, loc,
      attrs: [{ name: "open", form: "reactive", value: "open" }],
      children: [
        { k: "el", tag: "TooltipTrigger", tagKind: "component", module: m, loc, attrs: [{ name: "render", form: "render", jsx: { k: "el", tag: "span", tagKind: "host", loc, attrs: [], children: [] } }, { name: "className", form: "class", class: { k: "lit", v: "absolute inset-0" } }], children: [] },
        { k: "el", tag: "TooltipContent", tagKind: "component", module: m, loc, attrs: [{ name: "side", form: "literal", value: "bottom", str: true }], children: [{ k: "text", v: "Running" }] },
      ],
    } as never;
    const out = heldTooltips(j) as { tag: string; attrs: { name: string; jsx?: { tag: string; attrs: { name: string }[]; children: unknown[] } }[] };
    assert.equal(out.tag, "span");
    const hint = out.attrs.find((a) => a.name === "tooltip")!.jsx!;
    assert.equal(hint.tag, "Tooltip");
    assert.deepEqual(hint.attrs.map((a) => a.name), ["open", "side"]);
    assert.deepEqual(hint.children, [{ k: "text", v: "Running" }]);
    assert.ok(out.attrs.some((a) => a.name === "className"));
  });
});

describe("placeholder lines (skeleton lines)", { skip: skipTs }, () => {
  test("a list by index, a run-time class, a line-tall box, a list default and a name of a prop", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/lines.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    assert.ok(r.rust.includes('#[prop(default = vec![SharedString::from("w-4/5"), SharedString::from("w-3/5")])]'));
    assert.ok(r.rust.includes(".optional_label(move || Some(props.label.get()))"));
    assert.ok(r.rust.includes("|it: &(usize, SharedString)| it.0, move |row, _| view()"));
    assert.ok(r.rust.includes('.child(view().accessibility_elements_hidden(true).w_0().child("\\u{200B}"))'));
    assert.ok(r.rust.includes(".app_class(move || Some(row.with(|r| r.1.clone())))"));
  });
});

describe("a provider of functions with a shortcut, and a hook that requires it (fixture panel)", { skip: skipTs }, () => {
  test("controlled values, pack hooks in expressions, memos of accessors, window keys, required contexts", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/panel.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.filter((g) => g.kind === "todo").map((g) => g.what), []);
    // `openProp ?? own`: the prop is an Option, its absence the state's.
    assert.match(r.rust, /pub open: Prop<Option<bool>>,/);
    assert.ok(r.rust.includes("props.open.get().unwrap_or(own.get())"));
    // `useIsMobile() || narrow`: the pack's value inside the expression.
    assert.ok(r.rust.includes("matches!(idiom(), Idiom::Phone) || props.narrow.get()"));
    // A literal union written out is the module's enum of it.
    assert.ok(r.rust.includes("let state = move || -> State { if open() { State::Shown } else { State::Folded } };"));
    // A memo of a struct of accessors: made once.
    assert.match(r.rust, /let value = PanelState \{\n?\s*state: computed\(state\),/);
    // A window's keydown listener: a binding per modifier.
    assert.ok(r.rust.includes('on_key_with("meta+j", KeyOptions { when: When::Always, ..Default::default() }, move |_| { toggle(); });'));
    assert.ok(r.rust.includes('on_key_with("ctrl+j",'));
    // A hook that throws outside the provider: the value, a panic with its message.
    assert.ok(r.rust.includes('use_context::<PanelContext>().map(|c| c.0).expect("usePanel must be used within a PanelProvider.")'));
  });
});

describe("a pane: group data of expressions, a root's variables, HTML's attributes (fixture pane)", { skip: skipTs }, () => {
  test("group memos among early returns, style consts as variables, calc(), tabIndex, title, a name's default, null defaults", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/pane.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.filter((g) => g.kind === "todo").map((g) => g.what), []);
    // `data-kind={folded ? kind : ""}` on a group root after an early return: a memo per value tested.
    assert.ok(r.rust.includes("let grp_kind_slim = computed(move || !props.hidden.get() && folded() && props.kind.get() == PaneKind::Slim);"));
    assert.ok(r.rust.includes("grp_group.is_some_and(|g| g.state_folded.get())"));
    // `style={{ "--pane-width": PANE_WIDTH }}`: the provider's variable, 10rem; calc() of it.
    assert.match(r.rust, /pane_width: Memo<f32>/);
    assert.ok(r.rust.includes("s.w(px((vars.map_or(160.0, |v| v.pane_width.get())) / 2.0 + 8.0))"));
    // A prop named as the variable (an optional number) sets it, as a caller's `style` would.
    assert.ok(r.rust.includes("let pane_width = computed(move || -> f32 { props.pane_width.get().unwrap_or(160.0) });"));
    // HTML's tabIndex={-1} and title; `aria-label={label}` before the caller's; a context's function as a handler.
    assert.ok(r.rust.includes(".focusable(false)"));
    assert.ok(r.rust.includes(".tooltip(crate::ui::tooltip::tooltip().child(nsh_core::prelude::text(move || props.label.get())))"));
    assert.ok(r.rust.includes(".accessibility_label(move || props.accessibility_label.get().or_else(|| Some(props.label.get())))"));
    assert.ok(r.rust.includes(".on_press(move || { (pane.toggle.get())(); cx.emit(PaneToggleEvent::Press) })"));
    // `note = ".."` with `string | null`: an Option whose default is Some.
    assert.ok(r.rust.includes('#[prop(default = Some("Folds the pane.".into()))]'));
  });
});

describe("agentui's sidebar parts (area-shell.ts)", () => {
  const loc = { line: 1, end: 1 } as never;
  test("a Sheet's content is the held Sheet's; a const variable its style sets is in its classes", async () => {
    const { heldDialogs } = await import("../src/core/rust/area-shell.ts");
    const m = "@/components/ui/sheet";
    const j = {
      k: "el", tag: "Sheet", tagKind: "component", module: m, loc,
      attrs: [{ name: "open", form: "reactive", value: "openMobile" }, { name: "...", form: "spread", value: "props" }],
      children: [{
        k: "el", tag: "SheetContent", tagKind: "component", module: m, loc,
        attrs: [{ name: "ref", form: "ref", value: "sheetRef" }, { name: "data-slot", form: "data", value: "sidebar", str: true }, { name: "className", form: "class", class: { k: "lit", v: "w-(--w) p-0" } }, { name: "style", form: "style", value: '{ "--w": WIDE }' }, { name: "side", form: "reactive", value: "side" }],
        children: [{ k: "text", v: "Nav" }],
      }],
    } as never;
    const out = heldDialogs(j, (n) => (n === "WIDE" ? "18rem" : undefined)) as { tag: string; attrs: { name: string; class?: { v: string } }[]; children: unknown[] };
    assert.equal(out.tag, "Sheet");
    assert.deepEqual(out.attrs.map((a) => a.name), ["open", "className", "side"]);
    assert.equal(out.attrs[1].class!.v, "w-72 p-0");
    assert.deepEqual(out.children, [{ k: "text", v: "Nav" }]);
  });
  test("a bound useRender is its element; returned in agentui's Tooltip parts, it holds the hint", async () => {
    const { boundRender } = await import("../src/core/rust/area-shell.ts");
    const t = "@/components/ui/tooltip";
    const el = { k: "el", tag: "button", tagKind: "host", loc, attrs: [{ name: "render", form: "render", value: "render: !tooltip ? render : <TooltipTrigger render={render} />" }], children: [] };
    const comp = { k: "expr", form: "reactive", text: "comp", loc };
    const c = {
      kind: "component", name: "MenuButton", exported: true, loc, wrappers: [], rest: "props",
      props: [{ name: "tooltip", ts: "string | TooltipProps", type: { rust: "Option<MenuButtonTooltip>" }, optional: true, role: "value" }],
      hooks: [{ hook: "useRender", from: "@base-ui/react/use-render", binds: ["comp"], deps: null, scheme: "x", sound: true, loc, jsx: el }],
      locals: [], unknown: [{ what: "assignment in render", text: "tooltip = { children: tooltip }", loc }], blockers: [],
      returns: [
        { when: "!tooltip", jsx: comp, loc },
        { jsx: { k: "el", tag: "Tooltip", tagKind: "component", module: t, loc, attrs: [], children: [comp, { k: "el", tag: "TooltipContent", tagKind: "component", module: t, loc, attrs: [{ name: "side", form: "literal", value: "right", str: true }, { name: "hidden", form: "reactive", value: "open" }, { name: "...", form: "spread", value: "tooltip" }], children: [] }] }, loc },
      ],
    } as never;
    const out = boundRender(c) as { hooks: unknown[]; unknown: unknown[]; props: { type: { rust: string } }[]; returns: { jsx: { tag: string; attrs: { name: string; value?: string; jsx?: { attrs: { name: string; value?: string }[]; children: { text: string }[] } }[] } }[] };
    assert.equal(out.hooks.length, 0);
    assert.equal(out.unknown.length, 0);
    assert.equal(out.props[0].type.rust, "Option<SharedString>");
    assert.equal(out.returns.length, 1);
    const hint = out.returns[0].jsx.attrs.find((a) => a.name === "tooltip")!.jsx!;
    assert.deepEqual(hint.attrs.map((a) => [a.name, a.value]), [["side", "right"], ["disabled", "(open) || !tooltip"]]);
    assert.equal(hint.children[0].text, "tooltip");
    assert.equal(out.returns[0].jsx.attrs.find((a) => a.name === "render")!.value, "render");
  });
});

describe("pack hooks bound by their argument", () => {
  test("a hook's value per first argument as written, of the type the pack gives", () => {
    const tx = new Tx({
      name: () => undefined,
      hookValue: (hook, args) => (hook === "useMedia" ? ({ COARSE: { read: "!matches!(idiom(), Idiom::Desktop)", type: "bool" }, BOOK: { read: "false", type: "bool" } } as Record<string, { read: string; type: string }>)[args?.[0] ?? ""] : undefined),
    });
    assert.equal(tx.cond(parse("useMedia(COARSE) && !useMedia(BOOK)")), "!matches!(idiom(), Idiom::Desktop) && !false");
    assert.throws(() => tx.expr(parse("useMedia(OTHER)")), /a call/);
  });
});

describe("a component the file does not export (fixture pane)", { skip: skipTs }, () => {
  test("is emitted for the ones that make it, called by its constructor, not registered", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/pane.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.ok(r.rust.includes("pub fn Dot(props: DotProps)"));
    assert.ok(/\.child\((self::)?dot\(\)\)/.test(r.rust));
    assert.ok(!r.components.includes("Dot"));
  });
  test("is left out of a file generated in part (only)", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/pane.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"), ["PaneLabel"]);
    assert.ok(!r.rust.includes("pub fn Dot(props: DotProps)"));
  });
});

describe("HTML's form and its submit buttons (fixture sender)", { skip: skipTs }, () => {
  test("a form provides crate::form; Return in its fields and submit buttons submit it", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/sender.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.filter((g) => g.kind === "todo").map((g) => g.what), []);
    // `<form id onSubmit>`: provided by the component, named by its id; `preventDefault` dropped.
    assert.ok(r.rust.includes("let form_sender_form = crate::form::provide(move || { { let n = sent.get_untracked(); sent.set(n + 1.0) }; cx.emit(SenderEvent::Send); });"));
    // Return in a one-line field in it, and a `type="submit"` button in it: the form around them.
    assert.ok(r.rust.includes(".on_submit({ let form = crate::form::current(); move |_: &str| crate::form::submit(form) })"));
    assert.ok(r.rust.includes('nsh_base::button().child("Send").on_press({ let form = crate::form::current(); move || crate::form::submit(form) })'));
    // `form="sender-form"` from outside it: that form; a plain button submits nothing.
    assert.ok(r.rust.includes('.child("Send from outside").on_press(move || crate::form::submit(Some(form_sender_form)))'));
    assert.ok(r.rust.includes('nsh_base::button().child("Not a submit"))'));
    // A form below the root, with no id: its subtree's alone.
    assert.ok(r.rust.includes("crate::node::scope(move || { crate::form::provide(move || { cx.emit(NestedFormEvent::Send); });"));
  });
});

describe("a condition negated (emit's negate)", () => {
  test("a comparison flips; a disjunction around one is negated whole", () => {
    assert.equal(negate("(shown().len() as f64) > 0.0"), "(shown().len() as f64) <= 0.0");
    assert.equal(negate("open()"), "!open()");
    // `empty:hidden` of a group holding `a`, `b` or a list: hidden while none of them is there.
    assert.equal(negate("a.get() || (b.get() || (shown().len() as f64) > 0.0)"), "!(a.get() || (b.get() || (shown().len() as f64) > 0.0))");
    assert.equal(negate("a.get() && n > 0.0"), "!(a.get() && n > 0.0)");
  });
});

describe("text as a number, a callback tested, a needless bool (stmt.ts)", () => {
  test("Number(text) is JS's; a callback prop in a condition is its flag; `x !== undefined && x !== null` the test", () => {
    const names: Record<string, { read: string; type: string; kind?: "value" | "callback" }> = {
      step: { read: "step", type: "SharedString", kind: "value" },
      onClose: { read: "onClose", type: "Fn", kind: "callback" },
      finding: { read: "finding()", type: "bool", kind: "value" },
      status: { read: "props.status.get()", type: "Option<f64>", kind: "value" },
    };
    const tx = new Tx({ name: (n) => names[n] as never, listens: (n) => (n === "onClose" ? "props.has_close.get()" : undefined) });
    assert.equal(tx.expr(parse("Number(step)")).code, "crate::js::number(&step)");
    assert.equal(tx.cond(parse("finding || onClose")), "finding() || props.has_close.get()");
    assert.equal(tx.cond(parse("status !== undefined && status !== null")), "props.status.get().is_some()");
  });
});

describe("JSX given to another component's slots (fixture toolbox)", { skip: skipTs }, () => {
  test("a node per slot, made once, given while its condition holds; the slot read as the app's or the node", async () => {
    const { slotNodeTakers } = await import("../src/rust.ts");
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const all = project.files.map((f) => analyzeFile(project, f, { packs }));
    const target = agentuiTarget("test");
    target.slotNodes = slotNodeTakers(all);
    assert.ok(target.slotNodes.has("src/components/toolbox.tsx#ToolFrame"));
    assert.ok(!target.slotNodes.has("src/components/toolbox.tsx#Toolbox"));
    const r = emitFile(all.find((f) => f.file === "src/components/toolbox.tsx")!, target);
    assert.deepEqual(r.gaps.filter((g) => g.kind === "todo").map((g) => g.what), []);
    // The callee: one prop more, its slots read through it.
    assert.ok(r.rust.includes("pub slot_nodes: Prop<crate::node::Nodes>,"));
    assert.ok(r.rust.includes('crate::node::place(props.start, props.slot_nodes, "start")'));
    assert.ok(r.rust.includes('when(move || crate::node::given(props.tools, props.slot_nodes, "tools")'));
    // The caller: an unconditional node, and nodes shown while their conditions hold.
    const call = r.rust.slice(r.rust.indexOf(".slot_nodes({"));
    assert.match(call, /^\.slot_nodes\(\{ let slot_start = crate::node::Node::new\(move \|\| /);
    assert.match(call, /let slot_tools = crate::node::shown\(move \|\| props\.has_new\.get\(\), move \|\| /);
    assert.match(call, /let slot_controls = crate::node::shown\(move \|\| props\.busy\.get\(\) && !props\.name\.get\(\)\.is_empty\(\), move \|\| \[/);
    assert.ok(call.includes('move || crate::node::Nodes::of([("start", Some(slot_start.clone())), ("tools", slot_tools.get()), ("controls", slot_controls.get())]) })'));
    // `<img>`: nsh's image of its URL; an empty `alt` decorative, another its name; `object-*` its fit.
    assert.ok(r.rust.includes("image(move || nsh_core::element::ImageSrc::from(props.src.get())).accessible(false)"));
    assert.ok(r.rust.includes(".object_fit(ResizeMode::Cover)"));
    assert.ok(r.rust.includes(".optional_label(move || Some(props.label.get().unwrap_or_default()))") || r.rust.includes(".object_fit(ResizeMode::Contain)"));
    // An app's slot beside other children given to another component: in one view laid out as
    // that component's root, so nsh places the slot in the component that owns it.
    assert.match(r.rust, /self::tool_menu\(\)\.child\(view\(\)\.gap_1\(\)\.min_w_0\(\)\.child\(when\(/);
  });
});

describe("typed parameters (stmt.ts typeOf)", { skip: skipTs }, () => {
  test("the module's structs and enums by name, in Options and lists; literal unions as the module's enum", () => {
    const tx = new Tx({
      name: () => undefined,
      struct: (t) => (t === "TerminalSession" ? { id: "SharedString", status: "crate::node::Content" } : undefined),
      enumOf: (t) => (t === "SortBy" ? "SortBy" : undefined),
      enumOfLiterals: (l) => (l.join() === "top,bottom" ? "Edge" : undefined),
    });
    assert.equal(tx.typeOf("TerminalSession"), "TerminalSession");
    assert.equal(tx.typeOf("readonly TerminalSession[]"), "Vec<TerminalSession>");
    assert.equal(tx.typeOf("TerminalSession | undefined"), "Option<TerminalSession>");
    assert.equal(tx.typeOf("SortBy | null"), "Option<SortBy>");
    assert.equal(tx.typeOf(`"top" | "bottom"`), "Edge");
    assert.equal(tx.typeOf("React.PointerEvent<HTMLDivElement>"), undefined);
    // A node in data, where text is wanted (a viewer's facts): its text; its truthiness, whether it is there.
    assert.equal(tx.coerce({ code: "s.status", type: "crate::node::Content" }, "SharedString"), "s.status.text()");
  });
});

describe("agentui's library hooks on the crate's runtime (area-viewers.ts viewersHook)", { skip: skipTs }, () => {
  test("ANSI lines, a language's lines, and a follower of a list's end", async () => {
    const { viewersHook } = await import("../src/core/rust/area-viewers.ts");
    const tx = new Tx({ name: (n) => (n === "output" ? { read: "props.output.get()", type: "SharedString", kind: "value" } : undefined) });
    const h = (hook: string, from: string, args: string[], binds: string[], pattern?: string) => ({ hook, from, args, binds, pattern, deps: null, scheme: "", sound: true, loc: { line: 1, col: 1 } }) as never;
    const ansi = viewersHook(h("useHighlightedCode", "@/hooks/use-highlighted-code", ["output", '"ansi"'], ["lines"]), tx)!;
    assert.deepEqual(ansi.prelude, ["let lines = crate::viewers::ansi::use_ansi_lines(move || props.output.get());"]);
    assert.equal(ansi.names.lines.type, "Vec<crate::viewers::ansi::AnsiLine>");
    const code = viewersHook(h("useHighlightedCode", "@/hooks/use-highlighted-code", ["output", '"json"'], ["lines"]), tx)!;
    assert.match(code.prelude[0], /crate::conversation::highlight::use_highlighted_code\(move \|\| props\.output\.get\(\), move \|\| SharedString::from\("json"\)\)/);
    const follow = viewersHook(h("useFollowEnd", "@/hooks/use-follow-end", [], ["ref", "atEnd", "scrollToEnd"], "{ ref, atEnd, scrollToEnd }"), tx)!;
    assert.equal(follow.names.ref.kind, "element");
    assert.equal(follow.names.atEnd.read, "follow.at_end()");
    assert.deepEqual(follow.attach!.map((a) => a.method), ["follow_end", "initial_scroll_at_end", "on_scroll"]);
  });
});

describe("props passed on and defaults of props (fixture words)", { skip: skipTs }, () => {
  test("a default reading another prop, an optional prop kept an Option, regions placed as they are", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/words.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    // `label = wide ? .. : ..`: given or the default, read in the body; no attribute reads props.
    assert.ok(r.rust.includes("pub label: Prop<Option<SharedString>>,"));
    assert.ok(r.rust.includes('let label = move || -> SharedString { props.label.get().unwrap_or_else(|| if props.wide.get() { SharedString::from("w-12") } else { SharedString::from("w-1/4") }) };'));
    assert.ok(!r.rust.includes("#[prop(default = if props"));
    // `side` (no default, read as given or not) passed to Line's `side` (which has one): an
    // Option of Line's enum, its absence Line's default; compared as an Option.
    assert.ok(r.rust.includes("pub side: Prop<Option<LineSide>>,"));
    assert.ok(r.rust.includes(".side(move || props.side.get().unwrap_or_default())"));
    assert.ok(r.rust.includes("props.side.get() == Some(LineSide::End)"));
    assert.ok(r.rust.includes("pub note: Prop<Option<SharedString>>,"));
    assert.ok(r.rust.includes(".width(move || props.note.get().unwrap_or_default())"));
    // Regions among a component's children (nsh 0.8.1 places them under children_each): as they are.
    assert.ok(r.rust.includes('.child(when(move || props.side.get().is_some(), move || view()'));
    assert.ok(r.rust.includes('.child(view().child("End"))'));
    // `box-content`: nsh's parser's (the element's class string); `animate-wait-in` a style
    // function made once, outside the element's bound styles.
    assert.ok(r.rust.includes('.app_class(Some(SharedString::from("box-content")))'));
    assert.ok(r.rust.includes("view().h_11().style_with(crate::style::wait_in())"));
    assert.ok(!r.rust.includes("s.style_with(crate::style::wait_in())"));
  });
});

describe("a data attribute of a prop on another component (fixture sized)", { skip: skipTs }, () => {
  test("passed on where its values are the other's, its own enum where they are not", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/sized.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    const wide = r.rust.slice(r.rust.indexOf("pub fn WideBox("), r.rust.indexOf("/// The props of [`SmallBox`]"));
    const small = r.rust.slice(r.rust.indexOf("pub fn SmallBox("));
    // WideBox's `"default" | "lg"` is Frame's: Frame's own `size`, passed on.
    assert.ok(wide.includes(".size(props.size)"));
    // SmallBox's `"default" | "sm"` is not (agentui's ViewerFilter on InputGroup): not passed on.
    assert.ok(!small.includes(".size(props.size)"));
    assert.ok(!r.rust.includes("pub size: Prop<Option<FrameSize>>,"));
    // Its own enum, its own `data-[size=sm]:h-6` reading it.
    assert.ok(r.rust.includes("pub size: Prop<SmallBoxSize>,"));
    assert.ok(small.includes("SmallBoxSize::Sm => s.h_6(),"));
  });
});

describe("a group's data attribute of the component's own state (fixture fold)", { skip: skipTs }, () => {
  test("`group-data-wide/fold:` reads the state; ResizeObserver's computed value is the layout's", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/fold.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    // The width against 30rem (the root's font size nsh's 16), set as the element is laid out.
    assert.ok(r.rust.includes(".on_layout(move |b: &Bounds<Points>| wide.set((b.size.width.0 as f64) >= 30.0 * 16.0))"));
    // `data-wide={wide || undefined}` on the group: its parts' classes read `wide`.
    assert.ok(r.rust.includes(".style_with(move |s| if wide.get() { s.flex_row() } else { s })"));
    assert.ok(r.rust.includes(".style_with(move |s| if wide.get() { s.w_16() } else { s })"));
    // A struct's `children` is a node in data, as its other nodes, placed where `side.children` is.
    assert.ok(r.rust.includes("pub children: Option<crate::node::Content>,"));
    assert.match(r.rust, /dynamic\(move \|\| \{?\s*props\s*\.side\s*\.get\(\)\s*\.unwrap_or_default\(\)\s*\.children\s*\.unwrap_or_default\(\)\s*\.place\(\)/);
  });
});

describe("labels a context gives, merged level by level (fixture signs)", { skip: skipTs }, () => {
  test("`createContext<XLabels>(defaultLabels)` is the labels struct; `useLabels(own)` sets the partial over the provider's", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/signs.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    // The labels struct (agentui's defaults) and its partial with the merge.
    assert.ok(r.rust.includes("impl Default for SignLabels {"));
    assert.ok(r.rust.includes("pub struct PartialSignLabels {"));
    assert.ok(r.rust.includes("pub fn merged(mut self, own: &PartialSignLabels) -> Self {"));
    assert.ok(r.rust.includes("pub struct SignContext(pub Memo<SignLabels>);"));
    // A part's own labels: the partial, set over the ones around it; given to what it holds.
    assert.ok(r.rust.includes("pub labels: Prop<PartialSignLabels>,"));
    assert.ok(r.rust.includes("let labels = computed(move || labels_around.map_or_else(SignLabels::default, |m| m.get()).merged(&props.labels.get()));"));
    assert.ok(r.rust.includes("provide_context(SignContext(computed(move || labels.get())));"));
    // `useLabels()`: the context's, its defaults outside one.
    assert.ok(r.rust.includes("(labels.map_or_else(SignLabels::default, |m| m.get())).shut"));
  });
});

describe("a line of inline runs, ARIA states as classes, children tested (fixture facts)", { skip: skipTs }, () => {
  test("a span of spans is one text; `aria-current` a button's selected state; `!children` the caller's", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/facts.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.map((g) => g.what), []);
    // A type guard keeping the present items: what is in them.
    assert.ok(r.rust.includes("]).into_iter().flatten().collect::<Vec<_>>()"));
    // One text, each row a span; the `before:` dot a span of its own after the first.
    assert.ok(r.rust.includes('text("").flex_shrink(1.0).min_w_0().truncate().child(each(facts,'));
    assert.ok(r.rust.includes('when(move || (index.get() as f64) > 0.0, move || text("").style_with(move |s| s.text_color(color::muted_foreground())).child(nsh_core::prelude::text(move || SharedString::from(" · "))))'));
    // `aria-current={current ? "true" : undefined}` and its `aria-current:` class; `text-start`; `pointer-coarse:`.
    assert.ok(r.rust.includes("nsh_base::button().selected(move || props.current.get()).text_left()"));
    assert.ok(r.rust.includes("let s = if props.current.get() { s.bg(color::muted()) } else { s };"));
    assert.ok(r.rust.includes("if !matches!(idiom(), Idiom::Desktop) { s.min_h_11() } else { s }"));
    // An enum passed on to another's prop: the classes read the other's.
    assert.ok(r.rust.includes("if props.level.get() == FactLineLevel::Low { s.opacity(0.5) } else { s }"));
    // `isEmpty || !children`, and `empty ?? "None"`.
    assert.ok(r.rust.includes("props.is_empty.get() || props.children.get().is_empty()"));
    assert.ok(r.rust.includes('when(move || props.empty.get().is_some(), move || props.empty.place(|e| e)).otherwise(move || nsh_core::prelude::text(move || SharedString::from("None")))'));
  });
});

describe("ids relating elements (fixture disclosure)", { skip: skipTs }, () => {
  test("`aria-controls={id}` names the element `id={id}` marks: its ref, or one of its own", () => {
    const project = createProject(reactFixture);
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    const f = project.files.find((x) => project.rel(x.fileName) === "src/components/disclosure.tsx")!;
    const r = emitFile(analyzeFile(project, f, { packs }), agentuiTarget("test"));
    assert.deepEqual(r.gaps.filter((g) => /aria-controls|\bid\b/.test(g.what)).map((g) => g.what), []);
    // No ref on the marked element: the id is an element ref of its own, which it carries.
    assert.ok(r.rust.includes("let id_el = element_ref();"));
    assert.ok(r.rust.includes(".accessibility_controls(Some(id_el))"));
    assert.ok(r.rust.includes(".element_ref(&id_el)"));
    // A ref on it: the relation reads that one; another module's component names it (a host prop).
    assert.ok(r.rust.includes("self::more().accessibility_controls(Some(r#box))"));
    assert.ok(r.rust.includes("view().element_ref(&r#box).min_w_0()"));
    assert.equal((r.rust.match(/let id_el = element_ref\(\);/g) ?? []).length, 1);
    assert.ok(!r.rust.includes("todo!("));
  });
});
