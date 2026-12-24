// PointAtElement: inspection geometry, request focus, screenshot choice, submit identity, and Escape.
import { test, open, expect } from "nsh/test";
test("BrowserWeb PointAtElement: selected element and request reach the caller with screenshot intent", async () => {
  using app = await open("./fixtures/browser-pick.tsx", { platform: "macos", width: 800, height: 700 });
  expect(app.accessibility("role:button[Point at an element]")!.pressed).toBe("false");
  await app.press("role:button[Point at an element]");
  await app.hover("id:browser-pick-layer");
  await app.waitUntil(() => app.count("id:browser-pick-chip") === 1);
  expect(app.accessibility("id:browser-pick-chip")!.name).toBe("button.cta-primary · 94 × 32");
  await app.press("id:browser-pick-layer");
  const card = app.layout("role:group[button.cta-primary]")!,
    chip = app.layout("id:browser-pick-chip")!;
  expect(card.width).toBe(304);
  expect(card.y - chip.y - chip.height).toBe(16);
  await app.keyboard.press("x");
  expect(app.value("id:browser-pick-request")).toBe("x");
  await app.keyboard.press("mod+a");
  await app.type("id:browser-pick-request", "Make this taller");
  await app.press("role:button[With a screenshot]");
  expect(app.accessibility("role:button[With a screenshot]")!.pressed).toBe("true");
  await app.type("id:browser-pick-request", "");
  await app.keyboard.press("enter");
  expect(JSON.parse(app.accessibility("id:picked-result")!.name)).toEqual({
    page: "browser",
    selector: "button.cta-primary",
    request: "Make this taller",
    screenshot: true,
  });
  expect(app.count("id:browser-pick-layer")).toBe(0);
  await app.press("role:button[Point at an element]");
  await app.keyboard.press("escape");
  expect(app.accessibility("role:button[Point at an element]")!.pressed).toBe("false");
});
