// Upload lifecycle preserves the title and removal across native state changes.
import { test, open, expect } from "nsh/test";

test("attachment uploading processing done and error keep a removable title", async () => {
  const app = await open("./fixtures/attachment-states.tsx", { width: 640, height: 480, platform: "macos" });
  expect(app.texts()).toContain("notes.txt");
  expect(app.texts()).toContain("Uploading · 64%");
  for (const [action, state] of [
    ["Process", "processing"],
    ["Finish", "done"],
    ["Fail", "error"],
    ["Upload", "uploading"],
  ]) {
    await app.press("text:" + action);
    expect(app.texts()).toContain(state);
    expect(app.accessibility("id:attachment:notes")?.busy).toBe(state === "uploading" || state === "processing");
    expect(app.texts()).toContain("notes.txt");
  }
  await app.press("text:Fail");
  await app.press("label:Retry notes.txt");
  expect(app.accessibility("id:attachment:notes")?.busy).toBe(true);
  expect(app.shows("label:Retry notes.txt")).toBe(false);
  await app.press("label:Remove notes.txt");
  expect(app.texts()).not.toContain("notes.txt");
});
