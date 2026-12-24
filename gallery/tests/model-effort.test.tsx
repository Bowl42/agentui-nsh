// Standalone source Effort and Triggers contracts use native Slider and Switch.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/model-effort.tsx", { platform: "macos", width: 640, height: 700 });
test("Effort traverses every step, toggles on and off, and names the fallback default", async () => {
  const app = await start();
  expect(app.shows("label:Thinking: High")).toBe(true);
  await app.keyboard.press("tab");
  await app.keyboard.press("home");
  await app.keyboard.press("right");
  await app.waitFor("label:Thinking: Minimal");
  expect(app.accessibility("role:switch[Thinking]")?.checked).toBe("true");
  await app.press("role:switch[Thinking]");
  expect(app.accessibility("role:switch[Thinking]")?.checked).toBe("false");
  expect(app.shows("label:Thinking: Medium, the default")).toBe(true);
  expect(app.shows("You picked Max; this model doesn't have it, so it uses its default.")).toBe(true);
});
test("Triggers distinguish thinking off, no thinking, route tags and an explicitly hidden suffix", async () => {
  const app = await start();
  for (const [id, label] of [
    ["with", "Large · High"],
    ["off", "Large · Off"],
    ["none", "Small"],
    // agentui joins a route's tag to the name with a space (`[label, badge].join(" ")`).
    ["route", "Fast Route"],
    ["unset", "Pick a model"],
    ["hidden", "Large"],
  ])
    expect(app.accessibility("id:" + id)?.label).toBe("Model: " + label);
});
