// The shadcn pack's Tailwind analyzer: tokens → typed methods, variants,
// CSS-only constructs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { makeClassAnalyzer, splitVariants } from "../src/packs/shadcn/tailwind.ts";

const tw = makeClassAnalyzer({ tokens: ["success"], utilities: { "motion-fade": { status: "typed", rust: ".transition_opacity()" } } });

test("spacing steps become their step methods", () => {
  assert.equal(tw("px-4").rust, ".px_4()");
  assert.equal(tw("gap-1.5").rust, ".gap_1p5()");
  assert.equal(tw("w-[22px]").rust, ".w(px(22.0))");
  assert.equal(tw("w-full").rust, ".w_full()");
  assert.equal(tw("max-w-xs").rust, ".max_w(px(320.0))");
  assert.equal(tw("inset-x-0").rust, ".left_0().right_0()");
});

test("keywords become methods that exist in nsh-core", () => {
  assert.equal(tw("items-center").rust, ".items_center()");
  assert.equal(tw("rounded-lg").rust, ".rounded_lg()");
  assert.equal(tw("shrink-0").rust, ".flex_shrink_0()");
  assert.equal(tw("font-medium").rust, ".font_weight(FontWeight::MEDIUM)");
  assert.equal(tw("text-xs").rust, ".text_xs()");
  assert.equal(tw("line-clamp-2").rust, ".number_of_lines(2)");
  // nsh has no `order`: not a typed method.
  assert.equal(tw("order-1").status, "css-only");
});

test("colors read theme tokens, with opacity", () => {
  assert.equal(tw("bg-primary").rust, ".bg(theme().primary)");
  assert.equal(tw("bg-primary/50").rust, ".bg(theme().primary.opacity(0.5))");
  assert.equal(tw("text-muted-foreground").rust, ".text_color(theme().muted_foreground)");
  assert.equal(tw("bg-success/10").rust, '.bg(theme().color("success").opacity(0.1))');
  assert.equal(tw("border-border").rust, ".border_color(theme().border)");
  assert.equal(tw("bg-nonsense").status, "unknown");
});

test("typed states wrap the method", () => {
  assert.equal(tw("hover:bg-muted").status, "variant");
  assert.equal(tw("hover:bg-muted").rust, ".hover(|s| s.bg(theme().muted))");
  assert.equal(tw("dark:hover:bg-muted/50").status, "variant");
  assert.equal(tw("focus-visible:ring-[3px]").status, "variant");
});

test("CSS-only constructs are named", () => {
  assert.equal(tw("data-open:animate-in").construct, "data-variant");
  assert.equal(tw("[&_svg]:size-4").construct, "arbitrary-selector");
  assert.equal(tw("has-data-[icon=inline-end]:pr-1").construct, "has");
  assert.equal(tw("group-data-[collapsible=icon]:hidden").construct, "group-data");
  assert.equal(tw("after:absolute").construct, "pseudo-element");
  assert.equal(tw("max-sm:text-base").construct, "breakpoint");
  assert.equal(tw("animate-in").construct, "enter-exit-animation");
  assert.equal(tw("origin-(--transform-origin)").construct, "css-variable");
  assert.equal(tw("sr-only").construct, "sr-only");
});

test("a library's own utilities come from its pack", () => {
  assert.equal(tw("motion-fade").rust, ".transition_opacity()");
});

test("variants split outside brackets", () => {
  assert.deepEqual(splitVariants("dark:[&_svg:not([class*='size-'])]:size-4"), ["dark", "[&_svg:not([class*='size-'])]", "size-4"]);
});

test("a whole share of the parent is an f32 (`top-[100%]`: relative(1.0))", async () => {
  const { lowerToken } = await import("../src/packs/shadcn/lower.ts");
  const o = { colors: new Set<string>(), numbers: new Set<string>(), utilities: {} };
  assert.equal(lowerToken("top-[100%]", o).call?.args[0]?.k === "const" && (lowerToken("top-[100%]", o).call?.args[0] as { rust: string }).rust, "relative(1.0)");
  assert.equal((lowerToken("top-[60%]", o).call?.args[0] as { rust: string }).rust, "relative(0.6)");
});
