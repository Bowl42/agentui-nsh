// Native indeterminate progress is a spinner; it never fabricates a percentage.
import { open, test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("AttachmentUploadingUnknown announces uploading and guards Send without blocking editing", async () => {
  const app = await open("./fixtures/composer-upload-unknown.tsx", { width: 800, height: 640, platform: "macos" });
  expect(app.accessibility("id:attachment:notes")?.busy).toBe(true);
  expect(app.shows("role:progressbar[Uploading]")).toBe(true);
  expect(app.texts()).toContain("Uploading");
  expect(app.texts().some((text) => text.includes("%"))).toBe(false);
  expect(app.accessibility("label:Send")?.disabled).toBe(true);
  expect(app.accessibility("label:Send")?.description).toBe("Waiting for 1 upload");
  await app.type("id:composer:editor", "!");
  await expect(app.press("label:Send")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  await app.keyboard.press("enter");
  expect(app.shows("Sent: 0")).toBe(true);
  await app.press("Upload ready");
  await app.press("label:Send");
  await app.waitFor("Sent: 1");
});
test("Touch keeps large auxiliary targets and a thirty-six point Send control", async () => {
  const app = await openPhone("./fixtures/composer-upload-unknown.tsx", { width: 390, height: 844 });
  if (!app) return;
  for (const selector of ["label:Attach files", "label:Expand", "label:Remove notes.txt"]) {
    const box = app.layout(selector)!;
    expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(40);
  }
  expect(app.layout("label:Send")!.width).toBe(36);
  expect(app.layout("label:Send")!.height).toBe(36);
  await app.press("label:Attach files");
  await app.waitFor("Picked: 1");
  await app.press("label:Expand");
  await app.waitFor("id:composer:expanded-header");
  await app.press("label:Collapse");
  await app.press("label:Remove notes.txt");
  await app.waitUntil(() => !app.shows("id:attachment:notes"));
  await app.press("Upload ready");
  await app.press("label:Send");
  await app.waitFor("Sent: 1");
});
