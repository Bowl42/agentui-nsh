// The primitive layer's analysis: DOM sites found by type, sorted into kinds
// and mapped to primitives.
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { domUses } from "../src/core/dom-uses.ts";
import { analyzePrimitives, primitives } from "../src/core/primitive-analysis.ts";
import { createProject } from "../src/core/program.ts";
import { analyzeFile } from "../src/core/react.ts";
import { shadcnPack } from "../src/packs/shadcn/index.ts";
import { reactFixture, skipTs } from "./setup.ts";

describe("primitive analysis", { skip: skipTs }, () => {
  test("sites are sorted into kinds and mapped", () => {
    const project = createProject(reactFixture);
    const irs = project.files.map((f) => analyzeFile(project, f, { packs: [shadcnPack()] }));
    const a = analyzePrimitives(project, domUses(project), irs, { reimplementations: [], libraries: {} });
    const demo = a.sites.filter((s) => s.file.endsWith("dom-demo.tsx"));
    const got = demo.map((s) => `${s.name}:${s.kind}:${s.primitive}`);
    assert.ok(got.includes("ResizeObserver:b:onLayout"), got.join("\n"));
    assert.ok(got.includes("clientWidth:b:onLayout"), got.join("\n"));
    assert.ok(got.includes("addEventListener:b:onKeyDown / keyDownEvents"), got.join("\n"));
    assert.ok(got.includes("key:b:onKeyDown / keyDownEvents"), got.join("\n"));
    assert.ok(got.includes("setTimeout:b:timers"), got.join("\n"));
    assert.ok(got.includes("querySelector:a:(props, context, callbacks)"), got.join("\n"));
    assert.equal(demo.find((s) => s.name === "querySelector")?.refactor, "part");
    // Closers are not sites of their own.
    assert.ok(!demo.some((s) => /^(removeEventListener|disconnect|clearTimeout)$/.test(s.name)));
  });

  test("every primitive names its RN API, nsh API and differences", () => {
    for (const p of primitives) {
      assert.ok(p.rn && p.nsh && p.differs && p.web && p.api && p.source, p.name);
      // What each copies: RN, its desktop forks, a community library, a web platform API, the
      // registry's own component, or the library's own (no maintained library to copy).
      assert.ok(["rn", "rn-desktop", "rn-community", "web", "shadcn", "library"].includes(p.origin), p.name);
    }
    assert.ok(primitives.length >= 20 && primitives.length <= 40);
  });
});
