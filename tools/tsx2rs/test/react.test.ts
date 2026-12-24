// The generic React front end, on plain stateful components and small
// self-contained kit fixtures (fixtures/react/src/components/kit: action,
// pill, frame, modal, popup-menu), with only the shadcn pack.
import assert from "node:assert/strict";
import { before, describe, test } from "node:test";
import { classify } from "../src/core/classify.ts";
import type { ComponentIR, FileIR, JsxIR, VariantsIR } from "../src/core/ir.ts";
import { createProject, diagnostics, type Project } from "../src/core/program.ts";
import { analyzeFile, mergeRenderChildren } from "../src/core/react.ts";
import { shadcnPack } from "../src/packs/shadcn/index.ts";
import { reactFixture, skipTs } from "./setup.ts";

describe("front end on fixtures", { skip: skipTs }, () => {
  let project: Project;
  const files = new Map<string, FileIR>();
  const component = (file: string, name: string) => files.get(file)!.decls.find((d) => d.name === name) as ComponentIR;
  before(() => {
    project = createProject(reactFixture);
    for (const f of project.files) {
      const ir = analyzeFile(project, f, { packs: [shadcnPack()] });
      files.set(ir.file, ir);
    }
  });

  test("the fixtures type-check", () => {
    assert.deepEqual(diagnostics(project), []);
  });

  test("every node is recognised", () => {
    for (const ir of files.values()) assert.equal(ir.stats.unknown, 0, `${ir.file}: ${JSON.stringify(ir.stats.byKind)}`);
  });

  test("a component exported or rendered through memo is the component", () => {
    const ir = files.get("src/components/pieces.tsx")!;
    const row = component("src/components/pieces.tsx", "PiecesRow");
    assert.equal(row.exported, true);
    assert.deepEqual(row.wrappers, ["memo"]);
    assert.equal(ir.decls.some((d) => d.name === "MemoPiecesRow"), false);
    assert.deepEqual(ir.aliases, { MemoPiecesRow: "PiecesRow" });
  });

  test("props get Rust types, defaults and roles", () => {
    const c = component("src/components/counter.tsx", "Counter");
    const start = c.props.find((p) => p.name === "start")!;
    assert.equal(start.type.rust, "Option<f64>");
    assert.equal(start.default, "0");
    const items = c.props.find((p) => p.name === "items")!;
    assert.equal(items.type.rust, "Vec<Items>");
    assert.deepEqual(items.type.defines?.[0].members, ["id: SharedString", "name: SharedString"]);
  });

  test("hooks compile to signals, memos and effects on their deps", () => {
    const c = component("src/components/counter.tsx", "Counter");
    assert.deepEqual(
      c.hooks.map((h) => [h.hook, h.scheme, h.deps]),
      [
        ["useState", "signal", null],
        ["useMemo", "memo", ["count"]],
        ["useEffect", "effect-on-deps", ["count"]],
      ],
    );
    assert.deepEqual(c.locals.map((l) => [l.name, l.form, l.reads]), [["title", "derived", ["label"]]]);
  });

  test("JSX keeps control flow, lists and class conditions", () => {
    const c = component("src/components/counter.tsx", "Counter");
    const root = c.returns[0].jsx as Extract<JsxIR, { k: "el" }>;
    assert.equal(root.tag, "div");
    assert.equal(root.rule, "view()");
    assert.deepEqual(root.attrs[0].class, { k: "cn", fn: "cn", args: [{ k: "lit", v: "flex flex-col gap-2 p-4" }, { k: "cond", test: "count > 9", then: { k: "lit", v: "bg-muted" } }] });
    const forms = root.children.filter((ch) => ch.k === "expr").map((ch) => (ch as { form: string }).form);
    assert.deepEqual(forms, ["cond", "and"]);
    const and = root.children.find((ch) => ch.k === "expr" && ch.form === "and") as Extract<JsxIR, { k: "expr" }>;
    const list = (and.then as Extract<JsxIR, { k: "el" }>).children[0] as Extract<JsxIR, { k: "expr" }>;
    assert.equal(list.form, "map");
    assert.equal(list.key, "item.id");
    // Only the timer is a blocker, and a rule's.
    assert.deepEqual([...new Set(c.blockers.map((b) => `${b.key}:${b.severity}`))], ["dom-timers:rule"]);
  });

  test("cva becomes a variant map with defaults", () => {
    const v = files.get("src/components/kit/action.tsx")!.decls.find((d) => d.kind === "variants") as VariantsIR;
    assert.deepEqual(Object.keys(v.variants), ["kind", "scale"]);
    assert.deepEqual(Object.keys(v.variants.scale), ["compact", "regular", "large", "square"]);
    assert.deepEqual(v.defaults, { kind: "solid", scale: "regular" });
  });

  test("asChild is a polymorphic element, a rule", () => {
    const b = component("src/components/kit/action.tsx", "Action");
    assert.equal(b.rest, "rest");
    assert.ok(b.blockers.some((x) => x.key === "polymorphic-render" && x.severity === "rule"));
    const el = b.returns[0].jsx as Extract<JsxIR, { k: "el" }>;
    assert.equal(el.tag, "button");
    assert.equal(el.rule, "nsh_base::button()");
    assert.deepEqual(el.attrs.find((a) => a.name === "className")?.class, { k: "cn", fn: "cn", args: [{ k: "variants", fn: "actionVariants", args: "{ kind, scale, className }" }] });
  });

  test("Radix primitives map to nsh-base", () => {
    const panel = component("src/components/kit/modal.tsx", "ModalPanel");
    const portal = panel.returns[0].jsx as Extract<JsxIR, { k: "el" }>;
    assert.equal(portal.tagKind, "primitive");
    assert.equal(portal.rule, "drop:");
    const inner = portal.children.find((c) => c.k === "el" && c.tag === "Content") as Extract<JsxIR, { k: "el" }>;
    assert.equal(inner.rule, "merge:dialog content");
    const entry = component("src/components/kit/popup-menu.tsx", "PopupMenuEntry");
    assert.equal((entry.returns[0].jsx as Extract<JsxIR, { k: "el" }>).rule, "element:nsh_base::menu_item()");
    const intent = entry.props.find((p) => p.name === "intent")!;
    assert.deepEqual(intent.type.defines?.[0], { kind: "enum", name: "Intent", members: ["Normal", "Danger"], literals: ["normal", "danger"] });
    const modal = component("src/components/kit/modal.tsx", "Modal");
    assert.ok(modal.props.some((p) => p.name === "open") && modal.props.some((p) => p.name === "onOpenChange"));
    const toggle = component("src/components/kit/popup-menu.tsx", "PopupMenuToggle");
    assert.ok(toggle.props.some((p) => p.name === "checked"));
  });

  test("kit fixtures need rules, and no override", () => {
    const c = classify([...files.values()].filter((ir) => ir.file.includes("/kit/")));
    assert.equal(c.count.override, 0);
    assert.ok(c.count.compilable >= 10, JSON.stringify(c.count));
    // Frame itself is plain: a div with classes.
    assert.deepEqual(component("src/components/kit/frame.tsx", "Frame").blockers, []);
  });
});

describe("render composition", () => {
  const loc = { line: 1, end: 1 };
  const el = (tag: string, attrs: JsxIR extends infer T ? (T extends { k: "el" } ? T["attrs"] : never) : never = [], children: JsxIR[] = []): JsxIR => ({ k: "el", tag, tagKind: "component", attrs, children, loc });
  test("a part's children go into the element it renders as, through nested render attributes", () => {
    const button = el("Button");
    const trigger = el("DropdownMenuTrigger", [{ name: "render", form: "render", value: "<Button />", jsx: button }]);
    const merged = mergeRenderChildren(trigger, [{ k: "text", v: "Open" }]);
    const inner = (merged as Extract<JsxIR, { k: "el" }>).attrs[0].jsx as Extract<JsxIR, { k: "el" }>;
    assert.deepEqual(inner.children, [{ k: "text", v: "Open" }]);
    assert.equal((merged as Extract<JsxIR, { k: "el" }>).children.length, 0);
    // An element with children of its own keeps them first.
    const own = mergeRenderChildren(el("Button", [], [{ k: "text", v: "A" }]), [{ k: "text", v: "B" }]) as Extract<JsxIR, { k: "el" }>;
    assert.deepEqual(own.children, [{ k: "text", v: "A" }, { k: "text", v: "B" }]);
  });
});
