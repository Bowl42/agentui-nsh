// Native phone sizing and condensed bar labels, verified headless only.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("OnAPhone uses a 160 point orb", async () => {
  const app = await openPhone("./fixtures/voice-mode-stories.tsx", { width: 390, height: 844 });
  if (!app) return;
  expect(app.layout("id:voice-panel:orb")!.width).toBe(160);
});
test("BarOnAPhone hides the status word while it is still heard", async () => {
  const app = await openPhone("./fixtures/voice-mode-stories.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("Toggle bar");
  // agentui's `max-sm:sr-only`: the word is clipped out of sight and still heard as the status
  // (agentui names no orb that cannot interrupt).
  const word = app.layout("text:Listening")!;
  expect(word.clipped && word.width <= 1).toBe(true);
  expect(app.accessibility()?.children?.some((n) => n.name === "Listening")).toBe(true);
});
