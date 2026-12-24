// A panel's consumer (a terminal's stream, say) runs once whichever container shows it.
import { test, open, expect } from "nsh/test";
for (const width of [800, 1440])
  test(`AgentAppPanels mounts its panel once at ${width}pt`, async () => {
    using app = await open("./fixtures/panels-one-consumer.tsx", { platform: "macos", width, height: 900 });
    await app.waitFor("text:Sample panel");
    await new Promise((r) => setTimeout(r, 300));
    expect(app.storage()["panel-live"]).toBe("1");
  });

test("AgentAppPanels never mounts its panel twice while the window crosses the compact width", async () => {
  using app = await open("./fixtures/panels-one-consumer.tsx", { platform: "macos", width: 800, height: 900 });
  await app.waitFor("text:Sample panel");
  for (const width of [1440, 800, 1440, 800]) {
    await app.setViewport(width, 900);
    await new Promise((r) => setTimeout(r, 400));
    expect(app.storage()["panel-live"]).toBe("1");
    expect(app.storage()["panel-peak"]).toBe("1");
  }
});

test("AgentAppPanels hands a closed sheet's panel to the pane once", async () => {
  using app = await open("./fixtures/panels-one-consumer.tsx", { platform: "macos", width: 800, height: 900 });
  await app.waitFor("text:Sample panel");
  await app.keyboard.press("escape");
  await new Promise((r) => setTimeout(r, 600));
  expect(app.storage()["panel-live"]).toBe("1");
  expect(app.storage()["panel-peak"]).toBe("1");
});
