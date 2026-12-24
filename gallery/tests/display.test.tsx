// Checks native display wrappers against agentui interaction and accessibility behavior.
import { test, expect, open } from "nsh/test";

test("collapsible exposes its expanded state and toggles content", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:collapsible");
  expect(app.accessibility("id:disclosure")?.expanded).toBe(false);
  await app.press("id:disclosure");
  await app.waitFor("text:Hidden details");
  expect(app.accessibility("id:disclosure")?.expanded).toBe(true);
  await app.press("id:disclosure");
  await app.wait(400);
  expect(app.accessibility("id:disclosure")?.expanded).toBe(false);
});
test("tabs select panels and skip disabled tabs with the keyboard", async () => {
  const app = await open("fixtures/tabs.tsx", { platform: "macos" });
  expect(app.accessibility("role:tab[Disabled]")?.disabled).toBe(true);
  expect(app.viewStyle("role:tab[Disabled]")?.opacity).toBe(0.5);
  expect(app.accessibility("role:tab[First]")?.selected).toBe(true);
  // The keyboard enters the list at its selected tab after the button (a TSX ref on a Rust
  // component is not its view, so the fixture holds none to focus it).
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.accessibility("role:tab[Last]")?.selected).toBe(true);
  expect(app.accessibility("role:tab[Disabled]")?.selected).toBe(false);
  expect(app.shows("text:Last panel")).toBe(true);
  await app.keyboard.press("right");
  expect(app.shows("text:First panel")).toBe(true);
});
