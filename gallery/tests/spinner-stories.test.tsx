// Spinner semantics and composition are verified without depending on animation timing.
import { test, open, expect } from "nsh/test";
test("spinner default exposes its loading name and intrinsic size", async () => {
  const app = await open("fixtures/spinner-stories.tsx", { platform: "macos", reducedMotion: true });
  const spinner = app.layout("id:sizes >> role:progressbar[Loading]")!;
  expect(spinner.width).toBe(16);
  expect(spinner.height).toBe(16);
});
test("spinner sizes retain square sixteen twenty-four and thirty-two point geometry", async () => {
  const app = await open("fixtures/spinner-stories.tsx", { platform: "macos", reducedMotion: true });
  for (const [name, size] of [
    ["Loading", 16],
    ["Loading files", 24],
    ["Loading chats", 32],
  ] as const) {
    const box = app.layout(`id:sizes >> role:progressbar[${name}]`)!;
    expect(box.width).toBe(size);
    expect(box.height).toBe(size);
  }
});
test("spinner buttons keep activity separate from disabled state", async () => {
  const app = await open("fixtures/spinner-stories.tsx", { platform: "macos", reducedMotion: true });
  expect(app.enabled("id:submit")).toBe(true);
  await app.press("id:submit");
  expect(app.texts()).toContain("Actions: 1");
  for (const id of ["disabled", "outline"]) {
    expect(app.enabled(`id:${id}`)).toBe(false);
    await expect(app.press(`id:${id}`)).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
    expect(app.layout(`id:${id}`)!.height).toBe(32);
  }
  expect(app.enabled("role:button[Saving]")).toBe(false);
  expect(app.layout("id:submit")!.height).toBe(32);
});
test("spinner badges keep their indicator and label inside the compact row", async () => {
  const app = await open("fixtures/spinner-stories.tsx", { platform: "macos", reducedMotion: true });
  for (const variant of ["default", "secondary", "destructive", "outline"]) {
    const box = app.layout(`id:badge-${variant}`)!,
      spinner = app.layout(`id:badge-${variant} >> role:progressbar`)!,
      text = app.layout(`id:badge-${variant} >> text:Running`)!;
    expect(box.height).toBe(20);
    expect(spinner.width).toBe(12);
    expect(spinner.y + spinner.height).toBeLessThanOrEqual(box.y + box.height);
    expect(text.x - spinner.x - spinner.width).toBe(4);
  }
});
test("spinner input addon forwards focus to its named editor", async () => {
  const app = await open("fixtures/spinner-stories.tsx", { platform: "macos", reducedMotion: true });
  expect(app.accessibility("id:search")?.name).toBe("Search tools");
  await app.press("role:progressbar[Searching]");
  await app.keyboard.press("a");
  expect(app.value("id:search")).toBe("a");
});
test("spinner empty media centers the loading mark above its message", async () => {
  const app = await open("fixtures/spinner-stories.tsx", { platform: "macos", reducedMotion: true });
  const media = app.layout("id:media")!,
    spinner = app.layout("role:progressbar[Processing]")!;
  expect(spinner.x + spinner.width / 2).toBe(media.x + media.width / 2);
  expect(spinner.y + spinner.height / 2).toBe(media.y + media.height / 2);
  expect(app.texts()).toContain("Processing your request");
  await app.press("role:button[Cancel]");
  expect(app.texts()).toContain("Actions: 1");
});
