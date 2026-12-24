// Checks native layout feedback and focus reveal rather than relying on fixed delays.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/clamp-layout.tsx", { width: 700, height: 900 });
test("CutAsItMounts bounds the first presented content before counting lines", async () => {
  using app = await start();
  await app.waitUntil(() => app.texts().some((t) => t.startsWith("First height: ") && !t.includes("pending")));
  const first = Number(
    app
      .texts()
      .find((t) => t.startsWith("First height: "))!
      .split(": ")[1],
  );
  expect(first).toBeGreaterThan(0);
  expect(first).toBeLessThan(149);
  expect(app.layout("id:mount:content")!.height).toBe(120);
  expect(app.count("id:mount >> role:button[Show all]")).toBe(1);
});
test("WiderWhenLong recounts replaced content and keeps a single footer through width feedback", async () => {
  using app = await start();
  expect(app.count("id:dynamic >> role:button")).toBe(0);
  await app.press("Replace content");
  await app.waitUntil(() => app.layout("id:resizing")!.width === 340);
  expect(app.count("id:dynamic >> role:button[Show all]")).toBe(1);
  expect(app.texts()).toContain("Fold transitions: 1");
  await app.press("id:dynamic >> role:button[Show all]");
  await app.press("id:dynamic >> role:button[Show less]");
  expect(app.texts()).toContain("Fold transitions: 1");
});
