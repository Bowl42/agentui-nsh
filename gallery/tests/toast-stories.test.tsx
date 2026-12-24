// Source Toast WithAction, Promise, Types and TopEnd plays plus rejection coverage.
import { test, open, expect } from "nsh/test";
test("toast action replaces the archived notification exactly once", async () => {
  const app = await open("./fixtures/toast-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:archive");
  await app.wait(200);
  await app.press("id:undo");
  await app.wait(300);
  expect(app.count("text:Chat archived")).toBe(0);
  expect(app.count("text:Chat restored")).toBe(1);
  expect(app.texts()).toContain("Actions: 1 Result: ");
});
test("toast promise replaces loading with fulfillment or rejection", async () => {
  const app = await open("./fixtures/toast-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:start");
  await app.wait(200);
  expect(app.count("text:Starting run")).toBe(1);
  await app.press("id:resolve");
  await app.wait(200);
  expect(app.count("text:Starting run")).toBe(0);
  expect(app.count("text:Deploy agent finished")).toBe(1);
  expect(app.texts()).toContain("Actions: 0 Result: Deploy agent");
  await app.press("id:start");
  await app.press("id:reject");
  await app.wait(200);
  expect(app.count("text:Starting run")).toBe(0);
  expect(app.count("text:Deploy agent finished")).toBe(0);
  expect(app.count("text:The run failed")).toBe(1);
  expect(app.texts()).toContain("Actions: 0 Result: rejected");
});
test("toast severities have individually named dismiss actions", async () => {
  const app = await open("./fixtures/toast-stories.tsx", { platform: "macos", width: 800, height: 640 });
  for (const variant of ["success", "info", "warning", "error"]) {
    await app.press(`id:${variant}`);
    await app.wait(200);
    expect(app.count(`text:A ${variant} toast`)).toBe(1);
    await app.press(`role:button[Dismiss ${variant}]`);
    // agentui's toast exit uses --motion-slide (400ms; old TSX used 150ms motion.hover).
    await app.wait(500);
    expect(app.count(`text:A ${variant} toast`)).toBe(0);
  }
});
test("top-end toast sits below a pinned card and clears the requested inset", async () => {
  const app = await open("./fixtures/toast-stories.tsx", { platform: "macos", width: 800, height: 640 });
  await app.press("id:top");
  const pinned = app.layout("id:pinned")!;
  expect(pinned.y).toBe(16);
  expect(800 - pinned.x - pinned.width).toBe(116);
  await app.press("id:copy");
  await app.wait(500);
  const toast = app.layout("id:copied")!;
  expect(toast.y >= pinned.y + pinned.height).toBe(true);
  expect(toast.y - pinned.y - pinned.height <= 13).toBe(true);
  // agentui's default close button label is "Close toast" (old TSX used "Dismiss notification"),
  // and its exit uses --motion-slide (400ms).
  await app.press("role:button[Close toast]");
  await app.wait(500);
  expect(app.count("text:Copied the link")).toBe(0);
  expect(app.count("id:pinned")).toBe(1);
});
