// Verifies diagram-adapter failures and deferred streaming without claiming a bundled Mermaid parser.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test("Diagram adapter uses theme colors and toggles unchanged source " + colorScheme, async () => {
    using app = await open("./fixtures/markdown-diagrams.tsx", { colorScheme, width: 700, height: 600 });
    await app.waitFor("role:image[Diagram]");
    expect(
      Number(
        app
          .texts()
          .find((t) => t.startsWith("Calls: "))!
          .slice(7),
      ),
    ).toBeGreaterThanOrEqual(1);
    const palette = JSON.parse(
      app
        .texts()
        .find((t) => t.startsWith("Palette: "))!
        .slice(9),
    );
    for (const key of ["foreground", "background", "border"]) {
      const rgb = palette[key]
        .slice(1, 7)
        .match(/../g)
        .map((channel: string) => parseInt(channel, 16));
      expect(Math.max(...rgb) - Math.min(...rgb)).toBeLessThan(3);
    }
    expect(app.layout("role:image[Diagram]")!.width).toBe(320);
    await app.press("role:button[Show code]");
    expect(app.accessibility("role:button[Show code]")!.pressed).toBe("true");
    expect(app.count("role:image[Diagram]")).toBe(0);
    expect(app.texts().join(" ")).toContain("A[Push] --> B");
    await app.wait(350); // Distinct native clicks, not a double-click on the disclosure.
    await app.press("role:button[Show code]");
    await app.waitFor("role:image[Diagram]");
    if (!(await isHeadless())) await app.screenshot(`out/diagram-adapter-${colorScheme}.png`);
  });
test("DiagramFailed shows a muted failure and code without a diagram toggle", async () => {
  using app = await open("./fixtures/markdown-diagrams.tsx", { width: 700, height: 600 });
  await app.press("Invalid diagram");
  await app.waitFor("text:The diagram could not be drawn.");
  expect(app.count("role:image[Diagram]")).toBe(0);
  expect(app.spanStyle("text:The diagram could not be drawn.").color).toBe(app.spanStyle("text:Muted reference").color);
  expect(app.count("role:button[Show code]")).toBe(0);
  expect(app.texts().join(" ")).toContain("((");
});
test("DiagramStreaming does not ask the renderer for an unfinished fence", async () => {
  using app = await open("./fixtures/markdown-diagrams.tsx", { width: 700, height: 600 });
  await app.waitFor("role:image[Diagram]");
  const calls = app.texts().find((t) => t.startsWith("Calls: "))!;
  await app.press("Stream diagram");
  expect(app.texts()).toContain(calls);
  expect(app.count("role:image[Diagram]")).toBe(0);
  expect(app.texts().join(" ")).toContain("A[Push] --> B");
  await app.press("Finish diagram");
  await app.waitFor("role:image[Diagram]");
  expect(
    Number(
      app
        .texts()
        .find((t) => t.startsWith("Calls: "))!
        .slice(7),
    ),
  ).toBeGreaterThan(Number(calls.slice(7)));
});
test("A late diagram result cannot replace the current failed source", async () => {
  using app = await open("./fixtures/markdown-diagrams.tsx", { width: 700, height: 600 });
  await app.waitFor("role:image[Diagram]");
  await app.press("Slow diagram");
  await app.waitUntil(
    () =>
      Number(
        app
          .texts()
          .find((t) => t.startsWith("Calls: "))!
          .slice(7),
      ) >= 2,
  );
  expect(app.count("role:image[Diagram]")).toBe(0);
  await app.press("Invalid diagram");
  await app.waitFor("text:The diagram could not be drawn.");
  await app.press("Resolve diagram");
  expect(app.count("role:image[Diagram]")).toBe(0);
  expect(app.texts()).toContain("The diagram could not be drawn.");
});
