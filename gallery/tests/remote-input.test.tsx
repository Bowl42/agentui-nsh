// Native remote input preserves caret placement, composition phases and clipboard representations.
import { test, open, expect, type App } from "nsh/test";
const fixture = "./fixtures/remote-input.tsx",
  options = { platform: "macos" as const, width: 900, height: 700 };
const events = (app: App) => JSON.parse(app.accessibility("id:events")!.name) as any[];
test("BrowserRemote Composition: native marked text and cancellation arrive at the remote caret", async () => {
  using app = await open(fixture, options);
  const root = app.layout("id:browser-remote")!,
    field = app.layout("id:remote-input")!;
  expect(Math.abs(field.x - root.x - (40 * root.width) / 800) < 1).toBe(true);
  expect(Math.abs(field.y - root.y - (120 * root.width) / 800) < 1).toBe(true);
  await app.compose("id:remote-input", "に");
  await app.compose("id:remote-input", "");
  const phases = events(app).filter((e) => e.type === "composition");
  expect(phases.map((e) => [e.action, e.text])).toEqual([
    ["start", ""],
    ["update", "に"],
    ["end", ""],
  ]);
  await app.paste("id:remote-input", { text: "hello@example.com" });
  expect(events(app).filter((e) => e.type === "paste")).toEqual([
    { type: "paste", text: "hello@example.com", files: [] },
  ]);
});
test("BrowserRemote PasteFormats: text HTML files and empty pastes preserve caller data", async () => {
  using app = await open(fixture, options);
  await app.paste("id:remote-input", { text: "Pro plan", html: "<b>Pro</b> plan" });
  await app.paste("id:remote-input", { html: "<img src=a.png>" });
  await app.paste("id:remote-input", { files: ["tests/fixtures/paste-pixel.png"] });
  await app.paste("id:remote-input", {});
  expect(events(app).filter((e) => e.type === "paste")).toEqual([
    { type: "paste", text: "Pro plan", html: "<b>Pro</b> plan", files: [] },
    { type: "paste", text: "", html: "<img src=a.png>", files: [] },
    {
      type: "paste",
      text: "",
      files: [{ name: events(app).filter((e) => e.type === "paste")[2].files[0].name, type: "image/png", size: 67 }],
    },
  ]);
  expect(["paste-pixel.png", "image.png"]).toContain(events(app).filter((e) => e.type === "paste")[2].files[0].name);
  expect(app.value("id:remote-input")).toBe("");
});
