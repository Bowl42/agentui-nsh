// The back end on real agentui components (from the agentui checkout beside
// this repository; skipped without one): another module's component.
import assert from "node:assert/strict";
import { join } from "node:path";
import { before, describe, test } from "node:test";
import type { FileIR } from "../src/core/ir.ts";
import { createProject } from "../src/core/program.ts";
import { analyzeFile } from "../src/core/react.ts";
import { emitFile, type EmitResult, todoPlaceholder } from "../src/core/rust/emit.ts";
import { foldableArg } from "../src/core/rust/area-viewers.ts";
import { agentuiPack, agentuiTokens, agentuiUtilities, agentuiVariants } from "../src/packs/agentui/index.ts";
import { reactConfig } from "../src/packs/agentui/project.ts";
import { agentuiTarget } from "../src/packs/agentui/target.ts";
import { shadcnPack } from "../src/packs/shadcn/index.ts";
import { agentuiRoot, skipTs } from "./setup.ts";

const names = ["separator", "button-group", "label", "field", "trace", "button", "tooltip", "dropdown-menu", "empty", "input", "textarea", "input-group"];
const files = [...names.map((n) => `src/components/ui/${n}.tsx`), "src/components/ui/attachment.tsx", "src/components/viewer.tsx", "src/components/qr-code.tsx"];

test("a gap's placeholder panics behind `if true`, leaving the code after it reachable", () => {
  assert.equal(todoPlaceholder('attribute "type"'), "if true {\ntodo!(\"tsx2rs: attribute 'type'\");\n}");
});

test("ViewerPath's foldable is passed as the closure it calls, another read wrapped in one", () => {
  assert.equal(foldableArg("foldable()"), "foldable");
  assert.equal(foldableArg("foldable.get()"), "move || foldable.get()");
  assert.equal(foldableArg("props.foldable.get()"), "move || props.foldable.get()");
});

describe("back end on agentui", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  const irs = new Map<string, FileIR>();
  const target = agentuiTarget("test");
  const emitted = new Map<string, EmitResult>();
  before(() => {
    const config = reactConfig(agentuiRoot);
    const project = createProject(config, files.map((f) => join(agentuiRoot!, f)));
    const packs = [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
    for (const f of project.files) irs.set(project.rel(f.fileName), analyzeFile(project, f, { packs }));
    target.component = (module, tag) => {
      const file = `${module.replace(/^@\//, "src/")}.tsx`;
      if (!emitted.has(file) && irs.has(file)) emitted.set(file, emitFile(irs.get(file)!, target));
      return emitted.get(file)?.infos[tag];
    };
  });

  test("Return in a one-line field submits the form around it; a textarea's does not", () => {
    const input = emitFile(irs.get("src/components/ui/input.tsx")!, target).rust;
    assert.ok(input.includes("let form = crate::form::current();"));
    assert.match(input, /\.on_submit\(move \|v: &str\| \{ crate::form::submit\(form\); cx\.emit\(InputEvent::Submit\(/);
    const textarea = emitFile(irs.get("src/components/ui/textarea.tsx")!, target).rust;
    assert.doesNotMatch(textarea, /crate::form::/);
  });

  test("shared: a module reading the idiom imports the crate's, the one JS sees, over the prelude's", () => {
    const textarea = emitFile(irs.get("src/components/ui/textarea.tsx")!, target).rust;
    assert.match(textarea, /\bidiom\(\)/);
    assert.match(textarea, /use crate::\{[^}]*platform::idiom/);
    const label = emitFile(irs.get("src/components/ui/label.tsx")!, target).rust;
    assert.doesNotMatch(label, /platform::/);
  });

  test("a hint's content goes whole to a component made with it, which places it one by one", () => {
    const r = emitFile(irs.get("src/components/ui/tooltip.tsx")!, target).rust;
    // nsh 0.8 places a caller's Rust children one by one only the first time the hint shows.
    assert.match(r, /\.child\(tooltip_runs\(\)\.child\(props\.children\)\)/);
    assert.match(r, /fn TooltipRuns\(props: TooltipRunsProps\)[\s\S]*\.children_each\(props\.children,/);
    assert.doesNotMatch(r.slice(r.indexOf("pub fn Tooltip(")), /children_each/);
  });

  test("another module's component is a call to its constructor", () => {
    const r = emitFile(irs.get("src/components/ui/button-group.tsx")!, target);
    // ButtonGroupSeparator: Separator with its own default, typed as Separator's prop, its classes on its root.
    assert.match(r.rust, /use super::separator::SeparatorOrientation;/);
    assert.match(r.rust, /#\[prop\(default = SeparatorOrientation::Vertical\)\]\s*pub orientation: Prop<SeparatorOrientation>,/);
    assert.match(r.rust, /super::separator::separator\(\)\s*\.orientation\(props\.orientation\)\s*\.relative\(\)/);
    // `data-horizontal:` on it reads the orientation it is given.
    assert.match(r.rust, /props\.orientation\.get\(\) == SeparatorOrientation::Horizontal/);
  });

  test("a shimmer is nsh's shader effect under its owner's state", () => {
    const r = emitFile(irs.get("src/components/ui/trace.tsx")!, target);
    // `data-[status=running]:*:data-[slot=trace-title]:shimmer` on TraceLine: TraceTitle's, while running.
    assert.match(r.rust, /crate::shimmer::shimmer\(\s*move \|\| grp_group\.is_some_and\(\|g\| g\.status\.get\(\) == Some\(TraceLineStatus::Running\)\),\s*14\.0,/);
    assert.ok(!r.gaps.some((g) => /shimmer/.test(g.ts)));
  });

  test("a spread passes the other component's props on as its own", () => {
    const r = emitFile(irs.get("src/components/ui/field.tsx")!, target);
    const label = r.rust.slice(r.rust.indexOf("pub struct FieldLabelProps"), r.rust.indexOf("pub fn FieldTitle"));
    assert.match(label, /pub html_for: Prop<Option<SharedString>>,/);
    assert.match(label, /super::label::label\(\)\s*\.html_for\(props\.html_for\)\s*\.text\(props\.text\)/);
    assert.match(label, /\.child\(props\.children\)/);
  });

  test("a caller's composition of a held popup's parts is the held component", () => {
    const r = emitFile(irs.get("src/components/viewer.tsx")!, target, ["ViewerTool", "ViewerMenu"]);
    // A Tooltip's trigger is its render element, holding the tooltip with the content's children.
    const tool = r.rust.slice(r.rust.indexOf("pub fn ViewerTool("));
    // `variant="ghost"` before the caller's `{...props}`: the prop the caller may set, Ghost unless it does.
    assert.match(r.rust, /#\[prop\(default = ButtonVariant::Ghost\)\]\s*pub variant: Prop<ButtonVariant>,/);
    assert.match(tool, /button::button\(\)\s*\.variant\(props\.variant\)[^]*?\.tooltip\([\w:]*tooltip::tooltip\(\)\s*\.child\(/);
    // A menu is the held DropdownMenu with the content's props, its trigger the Tooltip's (itself held).
    const menu = r.rust.slice(r.rust.indexOf("pub fn ViewerMenu("));
    // The Root's `onOpenChange` (quiet the tooltip) is the held menu's.
    assert.match(menu, /dropdown_menu::dropdown_menu\(\)\s*\.on_open_change\(move \|_?v: &bool\| \{ quiet\.set\(true\); \}\)/);
    assert.match(menu, /dropdown_menu::dropdown_menu\(\)[^]*?\.align\(DropdownMenuAlign::End\)[^]*?\.trigger\([\w:]*button::button\(\)[^]*?\.tooltip\([\w:]*tooltip::tooltip\(\)\s*\.disabled\(/);
    assert.ok(!r.gaps.some((g) => /Tooltip(Trigger|Content)|DropdownMenu(Trigger|Content)/.test(g.what)));
    // `onPointerEnter` on another component that declares none: its root's mouse enter.
    assert.match(menu, /\.on_mouse_enter\(move \|_: &nsh_core::MouseEvent\| \{ quiet\.set\(false\); \}\)/);
  });

  test("a viewer's zoom, filter and find: fields' changes, keys and a lib's steps", () => {
    const r = emitFile(irs.get("src/components/viewer.tsx")!, target, ["ViewerZoom", "ViewerFilter", "ViewerFind", "ViewerTool", "ViewerStatusButton", "ViewerStatusSeparator"]);
    assert.deepEqual(r.gaps.filter((g) => g.kind === "todo").map((g) => g.what), []);
    // `onChange={(event) => onValueChange(event.target.value)}` on a field: its text's event.
    assert.match(r.rust, /\.on_value_change\(move \|v: &SharedString\| \{ cx\.emit\(ViewerFilterEvent::ValueChange\(v\.clone\(\)\)\); \}\)/);
    // `data-size={size}` on another component drives its own `data-[size=sm]:` classes.
    assert.match(r.rust, /if props\.size\.get\(\) == ViewerFilterSize::Sm \{ s\.h_6\(\) \}/);
    // A field's `onKeyDown`: key bindings while the focus is in the find, one per key and modifiers.
    assert.ok(r.rust.includes('on_key_with("shift+enter", KeyOptions { when: When::Always, ..Default::default() }, move |_| { let key = SharedString::from("Enter"); let shift = true;'));
    assert.ok(r.rust.includes('on_key_with("escape", KeyOptions'));
    assert.match(r.rust, /keys_within_el\.on_focus_in\(move \|\| keys_within\.set\(true\)\);/);
    // A callback tested in a condition (`finding || onClose`): its flag.
    assert.match(r.rust, /finding\(\) \|\| props\.has_close\.get\(\)/);
    // lib/zoom: the crate's steps; `Number(step)` JS's number of a text; a number key's bits.
    assert.match(r.rust, /crate::viewers::zoom::next_zoom\(props\.zoom\.get\(\), 1\.0, props\.min\.get\(\), props\.max\.get\(\)\)/);
    assert.ok(r.rust.includes("crate::js::number(&v.clone())"));
    assert.ok(r.rust.includes("|it: &f64| it.to_bits()"));
    // A menu's Trigger beside an sr-only `<output>`: the held menu and the output in a row.
    assert.match(r.rust, /view\(\)\.flex_row\(\)\.items_center\(\)\.child\([\w:]*dropdown_menu::dropdown_menu\(\)/);
    // `Partial<Pick<ViewerLabels, ..>>`: the labels struct.
    assert.match(r.rust, /pub struct ViewerZoomProps[^]*?pub labels: Prop<ViewerLabels>,/);
    // `status !== undefined && status !== null`: the test alone.
    assert.ok(!r.rust.includes("{ true } else { false }"));
  });

  test("a module const of classes is its classes where an element names it", () => {
    const r = emitFile(irs.get("src/components/viewer.tsx")!, target, ["ViewerTool"]);
    // `cn(viewerTool, className)`, viewerTool `cn(viewerToolLook, ..)`, viewerToolLook `cn(touch, ..)`.
    assert.match(r.rust, /\.relative\(\)\s*\.rounded_full\(\)/);
    assert.match(r.rust, /crate::slot::inside\("viewer-tool-group"\)/);
    assert.ok(!r.gaps.some((g) => /class reference viewerTool/.test(g.what)));
  });

  test("a wrapper given children calls the other; defaults that are values or elements", () => {
    const r = emitFile(irs.get("src/components/viewer.tsx")!, target, ["ViewerTool", "ViewerBack", "ViewerUnsupported"]);
    // ViewerTool's `label: string` given to Button's optional aria-label: Some.
    assert.match(r.rust, /pub struct ViewerToolProps \{[^}]*pub label: Prop<SharedString>,/);
    assert.match(r.rust, /\.accessibility_label\(move \|\| Some\(props\.label\.get\(\)\)\)/);
    // ViewerBack: `<ViewerTool label={label} {...props}><Icon/></ViewerTool>`, its default from the labels.
    assert.match(r.rust, /#\[prop\(default = ViewerLabels::default\(\)\.back\)\]\s*pub label: Prop<SharedString>,/);
    assert.match(r.rust, /self::viewer_tool\(\)\s*\.label\(props\.label\)[^]*?\.child\(glyph_stroked\(move \|\| IconName::ArrowLeft01/);
    // ViewerUnsupported: an element prop with a default is an Option, its default placed without one.
    assert.match(r.rust, /pub icon: Prop<Option<Slot>>,/);
    assert.match(r.rust, /props\s*\.title\s*\.get\(\)\s*\.map\(\|s\| s\.element\(\)\.into_element\(\)\)\s*\.unwrap_or_else\(\|\| \{?\s*nsh_core::prelude::text\(ViewerLabels::default\(\)\.unsupported\)/);
    assert.match(r.rust, /unwrap_or_else\(\|\| \{?\s*glyph_stroked\(move \|\| IconName::FileUnknown/);
    assert.ok(!r.gaps.some((g) => g.kind === "todo"));
  });

  test("viewers: uqr's encode is the crate's encoder, an inline svg nsh's svg of its markup", () => {
    const r = emitFile(irs.get("src/components/qr-code.tsx")!, target);
    assert.match(r.rust, /crate::viewers::qr::encode\(&props\.value\.get\(\), crate::viewers::qr::Ecc::from_letter\(props\.level\.get\(\)\.js_name\(\)\)\)\)?\.data/);
    // The plate: the same svg, its viewBox and path formatted in, its size its width and height.
    assert.match(r.rust, /svg\(move \|\| ImageSrc::svg_markup\(&format!\(\s*"<svg xmlns=\\"http:\/\/www\.w3\.org\/2000\/svg\\" viewBox=\\"\{\}\\" width=\\"\{\}\\" height=\\"\{\}\\" shape-rendering=\\"crispEdges\\"><path d=\\"\{\}\\" fill=\\"currentColor\\"\/><\/svg>"/);
    assert.match(r.rust, /\.w\(move \|\| px\(props\.size\.get\(\)\)\)\s*\.h\(move \|\| px\(props\.size\.get\(\)\)\)/);
    assert.match(r.rust, /\.role\(AccessibilityRole::Image\)\s*\.optional_label\(move \|\|/);
    assert.ok(!r.gaps.some((g) => g.kind === "todo"));
  });

  test("shared: element locals, React 19 providers, node contexts, callback flags, text rows", () => {
    const r = emitFile(irs.get("src/components/viewer.tsx")!, target);
    const frame = r.rust.slice(r.rust.indexOf("pub fn ViewerFrame("));
    // `{addToChat}` names an element local: its JSX, made where it is placed.
    assert.match(frame, /when\(move \|\| props\.has_add_to_chat\.get\(\), move \|\| self::viewer_add_to_chat\(\)/);
    // `onClick={onBack}` on another component: this component's own event, shown while given.
    assert.match(frame, /props\.has_back\.get\(\), move \|\| self::viewer_back\(\)[^]*?cx\.emit\(ViewerFrameEvent::Back\)/);
    // `<ViewerFrameEnd value={null}>` around a subtree: provided to that subtree alone via ScopeProvider, one scope per chain.
    assert.match(frame, /crate::node::provided\(move \|\| \{\s*provide_context\(ViewerFrameEnd\(computed\(crate::node::Node::none\)\)\);\s*provide_context\(ViewerFrameTitlebar/);
    // A context of a node: its presence a test, its node made where it is placed.
    assert.match(frame, /dynamic\(move \|\| \{?\s*end\.map_or_else\(crate::node::Node::none, \|m\| m\.get\(\)\)\s*\.place\(\)/);
    // A portal's element (`useState<HTMLElement>`, `ref={setSlot}`): a target it places.
    assert.match(frame, /let slot = crate::node::Target::new\(\);/);
    // `a && (b || c)` keeps its parentheses.
    assert.match(frame, /props\.status_bar\.get\(\) && \(props\.controls\.get\(\)\.is_some\(\) \|\|/);
    // Facts: a list of nodes is their text; rows of text alone are one text.
    assert.match(r.rust, /pub facts: Prop<Vec<SharedString>>/);
    assert.match(r.rust, /\.enumerate\(\)\s*\.map\(\|\(index, it\)\| \{?\s*format!\(\s*"\{\}\{\}",\s*if \(index as f64\) > 0\.0 \{ " · " \} else \{ "" \}/);
    // `inset-y-0`, `start-3`: both insets, the inline start's left.
    const sib = r.rust.slice(r.rust.indexOf("pub fn ViewerSiblings("));
    assert.match(sib, /\.top_0\(\)\s*\.bottom_0\(\)[^]*?\.left_3\(\)/);
  });

  test("a render-composed button's plain form: no button `type`, its host props given (attachment)", () => {
    const r = emitFile(irs.get("src/components/ui/attachment.tsx")!, target);
    assert.ok(!r.gaps.some((g) => g.kind === "todo"));
    const trigger = r.rust.slice(r.rust.indexOf("pub fn AttachmentTrigger("));
    // `pressable=false`: a view with the class and test id the other forms take, no gap.
    assert.match(trigger, /\.otherwise\(move \|\| \{?\s*view\(\)\s*\.app_class\(props\.class\)\s*\.part_test_id\(props\.test_id\)/);
    assert.doesNotMatch(trigger, /todo!/);
  });

  test("a module with a gap keeps its placeholders reachable, with no lint allows", () => {
    // AttachmentTrigger given an attribute nothing takes: a gap in each of its forms.
    const ir = structuredClone(irs.get("src/components/ui/attachment.tsx")!);
    const walk = (v: unknown): void => {
      if (!v || typeof v !== "object") return;
      const el = v as { k?: string; tag?: string; attrs?: { name: string; value?: string; form: string }[] };
      if (el.k === "el" && el.tag === "button" && Array.isArray(el.attrs)) el.attrs.push({ name: "formAction", value: "action", form: "value" });
      for (const x of Object.values(v)) walk(x);
    };
    walk(ir.decls.find((d) => d.name === "AttachmentTrigger"));
    const r = emitFile(ir, target);
    assert.ok(r.gaps.some((g) => g.kind === "todo" && g.component === "AttachmentTrigger"));
    assert.ok(r.rust.includes('if true {\ntodo!("tsx2rs: attribute formAction");\n}'));
    assert.doesNotMatch(r.rust, /let _todo: \(\) = todo!/);
    assert.doesNotMatch(r.rust, /#!\[allow\(/);
  });

  test("ViewerPath's fold wrapping gets its foldable closure itself", () => {
    const r = emitFile(irs.get("src/components/viewer.tsx")!, target);
    const wrapping = r.rust.match(/Fold::new\(\)\.wrapping\(([^;]*)\);/)?.[1] ?? "";
    assert.match(wrapping, /, foldable, move \|\| /);
    assert.doesNotMatch(wrapping, /move \|\| foldable\(\)/);
  });
});

describe("list indexing and partial struct projection (stmt.ts)", { skip: skipTs }, () => {
  test("a list's first item is `first()`; a struct where one of some of its fields is wanted is those fields", async () => {
    const { Tx, parse } = await import("../src/core/rust/stmt.ts");
    const tx = new Tx({
      name: (n) => (n === "xs" ? { read: "props.xs.get()", type: "Vec<f64>", kind: "value" } : n === "all" ? { read: "props.labels.get()", type: "AllLabels", kind: "value" } : undefined),
      struct: (t) => (t === "AllLabels" ? { back: "SharedString", stop: "SharedString" } : t === "FrameLabels" ? { back: "SharedString" } : undefined),
    });
    assert.equal(tx.expr(parse("xs[0]")).code, "props.xs.get().first().cloned()");
    assert.equal(tx.exprAs(parse("all"), "FrameLabels").code, "{ let v = props.labels.get(); FrameLabels { back: v.back.clone() } }");
  });
});

describe("the crate's files", () => {
  test("a module's own directory is not read as a module; its parts define components", async () => {
    const { mkdtempSync, mkdirSync, writeFileSync } = await import("node:fs");
    const { tmpdir } = await import("node:os");
    const { rustFiles } = await import("../src/rust.ts");
    const dir = mkdtempSync(join(tmpdir(), "tsx2rs-"));
    writeFileSync(join(dir, "mod.rs"), "");
    writeFileSync(join(dir, "composer.rs"), "");
    mkdirSync(join(dir, "composer"));
    writeFileSync(join(dir, "composer", "voice.rs"), "");
    assert.deepEqual(rustFiles(dir).sort(), ["composer.rs", "mod.rs"]);
    assert.deepEqual(rustFiles(dir, true).sort(), ["composer.rs", join("composer", "voice.rs"), "mod.rs"]);
  });
});

describe("the crate's registrations (rust.ts)", () => {
  test("a directory's components include its submodules'; a directory is no module", async () => {
    const { mkdtempSync, mkdirSync, writeFileSync } = await import("node:fs");
    const { tmpdir } = await import("node:os");
    const { definedComponents } = await import("../src/rust.ts");
    const d = mkdtempSync(join(tmpdir(), "tsx2rs-"));
    mkdirSync(join(d, "panel"));
    writeFileSync(join(d, "panel.rs"), "pub fn Panel(props: PanelProps) -> impl IntoElement {}\nfn helper() {}\n");
    writeFileSync(join(d, "panel", "voice.rs"), "pub fn PanelVoice(props: PanelVoiceProps) -> impl IntoElement {}\n");
    assert.deepEqual([...definedComponents(d)].sort(), ["Panel", "PanelVoice"]);
  });
});

describe("Button touch hit slop (elements.json, emit.ts)", { skip: skipTs || (!agentuiRoot && "no agentui checkout") }, () => {
  test("Button forwards hit_slop and pointer-coarse:after:-inset-N / touch-target lower to it", async () => {
    const { readFileSync } = await import("node:fs");
    const { repoRoot } = await import("../src/packs/agentui/project.ts");
    const button = readFileSync(join(repoRoot, "crates", "agentui", "src", "ui", "button.rs"), "utf8");
    assert.ok(button.includes("pub hit_slop: Prop<f32>") && button.includes(".hit_slop(props.hit_slop)"));
    const viewer = readFileSync(join(repoRoot, "crates", "agentui", "src", "components", "viewer.rs"), "utf8");
    assert.ok(viewer.includes("8.0") && viewer.includes(".hit_slop("));
    const divider = readFileSync(join(repoRoot, "crates", "agentui", "src", "components", "message_divider.rs"), "utf8");
    assert.ok(divider.includes(".hit_slop(EdgeInsets::all(px(if !matches!(idiom(), Idiom::Desktop) {") && divider.includes("12.0"));
  });

  test("components spreading onto a TextInputMethods component forward TextInputMethods via TextInputSlot", async () => {
    const { readFileSync } = await import("node:fs");
    const { repoRoot } = await import("../src/packs/agentui/project.ts");
    const inputGroup = readFileSync(join(repoRoot, "crates", "agentui", "src", "ui", "input_group.rs"), "utf8");
    assert.ok(inputGroup.includes("#[component(methods = TextInputMethods)]") && inputGroup.includes("TextInputMethods::from_slot"));
    const viewer = readFileSync(join(repoRoot, "crates", "agentui", "src", "components", "viewer.rs"), "utf8");
    assert.ok(viewer.includes("#[component(methods = TextInputMethods)]\npub fn ViewerFilter"));
  });
});
