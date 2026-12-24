// Source message plays plus native geometry for alignment, grouping and footer composition.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/message-stories.tsx";
test("messages align sent and received bubbles to their conversation edges", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.texts()).toContain("Run the eval suite against the new model.");
  const sent = app.layout("id:sent")!,
    bubble = app.layout("id:sent-bubble")!;
  expect(sent.x + sent.width).toBe(bubble.x + bubble.width);
  expect(app.layout("id:received-bubble")!.x).toBe(app.layout("id:received")!.x);
});
test("message avatars occupy the author side with an eight point gutter", async () => {
  const app = await open(fixture, { platform: "macos" });
  for (const side of ["start", "end"]) {
    const avatar = app.layout(`id:avatar-${side}`)!,
      content = app.layout(`id:content-${side}`)!;
    expect(avatar.width).toBe(32);
    expect(side === "start" ? content.x - avatar.x - avatar.width : avatar.x - content.x - content.width).toBe(8);
  }
  expect(app.count("role:image[Agent]")).toBe(1);
  expect(app.count("role:image[Sam]")).toBe(1);
  expect(app.texts()).toContain("AG");
  expect(app.texts()).toContain("SM");
});
test("grouped messages preserve empty avatar columns and eight point rhythm", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.layout("id:group-first-content")!.x).toBe(app.layout("id:group-second-content")!.x);
  const a = app.layout("id:group-first")!,
    b = app.layout("id:group-second")!;
  expect(b.y - a.y - a.height).toBe(8);
});
test("group chat exposes a named polite status fallback beside author text", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.accessibility("id:checking")?.role).toBe("group");
  expect(app.accessibility("id:checking")?.name).toBe("Checking the logs");
  expect(app.texts()).toContain("Checking the logs...");
  expect(app.texts()).toContain("Sam");
  expect(app.texts()).toContain("The search tool timed out after 30s.");
});
test("message header and footer share insets and Undo is the first keyboard action", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Undo: 1");
  expect(app.layout("id:header")!.x).toBe(app.layout("id:footer")!.x);
  const avatar = app.layout("id:footer-avatar")!,
    message = app.layout("id:with-footer")!;
  expect(message.y + message.height - avatar.y - avatar.height).toBe(32);
});
test("message response action invokes exactly once without activating bubble", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("role:button[Good response]");
  expect(app.texts()).toContain("Good: 1");
  expect(app.texts()).toContain("Undo: 0");
});
test("message attachment keeps file metadata and independent download action", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.texts()).toContain("eval-report.pdf");
  expect(app.texts()).toContain("PDF · 2.4 MB");
  const attachment = app.layout("id:attachment")!,
    action = app.layout("role:button[Download eval-report.pdf]")!;
  expect(action.x + action.width).toBeLessThanOrEqual(attachment.x + attachment.width);
  await app.press("role:button[Download eval-report.pdf]");
  expect(app.texts()).toContain("Downloads: 1");
});
