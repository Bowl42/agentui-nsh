// Editable node views use a focused native Enter binding before the extension core keymap.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-nodeviews.tsx", { platform: "macos", width: 760, height: 600 });
test("FilesInText renders inline image and intrinsic file and link details", async () => {
  const app = await start();
  await app.waitFor("id:editable-chip:hero:image");
  expect(app.layout("id:editable-chip:spec")!.y - app.layout("id:editable-chip:hero")!.y).toBe(28);
  expect(app.shows("Use the short heading")).toBe(true);
  expect(app.shows("Pricing")).toBe(true);
  expect(app.shows("12 pages")).toBe(true);
  expect(app.shows("example.com")).toBe(true);
  expect(app.layout("id:editable-chip:hero")!.height).toBe(24);
  expect(app.layout("id:editable-chip:spec:name")!.width).toBeLessThan(64);
  expect(app.shows("Building for Production")).toBe(true);
});
test("UploadStates renders proportional foot progress and selects the failed card", async () => {
  const app = await start();
  await app.press("Uploads");
  await app.waitFor("62%");
  const chip = app.layout("id:editable-chip:upload")!,
    bar = app.layout("id:editable-chip:upload:progress")!;
  expect(Math.abs(bar.width / chip.width - 0.62)).toBeLessThan(0.03);
  await app.press("id:editable-chip:failed");
  await app.waitFor("role:button[Retry]");
  expect(app.shows("Too large · 48 MB")).toBe(true);
  await app.press("role:button[Retry]");
  await app.waitFor("Retried: failed");
});
test("editable node views preserve IME Shift Enter and focus after sending", async () => {
  const app = await start();
  await app.press("Empty");
  await app.compose("id:composer:editor", "ni");
  await app.keyboard.press("enter");
  expect(app.shows("Sent: ")).toBe(true);
  await app.compose("id:composer:editor", "");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  await app.type("id:composer:editor", "Hello");
  await app.keyboard.press("shift+enter");
  await app.keyboard.press("w");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: Hello\nw");
  await app.keyboard.press("x");
  await app.keyboard.press("enter");
  await app.waitFor("Sent: x");
});
test("editable node views choose a suggestion before sending", async () => {
  const app = await start();
  await app.press("Empty");
  await app.type("id:composer:editor", "@app");
  await app.waitFor("role:listbox");
  await app.keyboard.press("enter");
  expect(app.shows("Sent: ")).toBe(true);
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.texts().some((text) => text.trim() === "Sent: @app.ts"));
});

test("Attach aligns the icon and keeps native image selection deletion and repeat picking", async () => {
  const app = await start();
  await app.press("Empty");
  const attach = app.layout("label:Attach files")!,
    editor = app.layout("id:composer:editor")!;
  // agentui's leading line: the 28-point button's glyph, 6 points in, on
  // the text's start (composer-leading.test.tsx; the TSX library's was 8).
  expect(Math.abs(attach.x + 6 - editor.x)).toBeLessThanOrEqual(1);
  await app.press("label:Attach files");
  await app.waitFor("Batches: 1");
  await app.waitFor("id:editable-chip:picked-1-1:image");
  expect(app.shows("id:editable-chip:picked-1-0:image")).toBe(false);
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.keyboard.press("backspace");
  await app.keyboard.press("backspace");
  expect(app.shows("id:editable-chip:picked-1-1:image")).toBe(true);
  await app.keyboard.press("backspace");
  await app.waitFor("id:editable-chip:picked-1-1:image", { state: "gone" });
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.texts().some((text) => text.trim() === "Sent: notes.pdf"));
  await app.press("label:Attach files");
  await app.waitFor("Batches: 2");
  await app.waitFor("id:editable-chip:picked-2-1:image");
});

const rgba = (hex: string) =>
  [0, 2, 4, 6].map((offset, i) =>
    i === 3
      ? hex.length > 7
        ? parseInt(hex.slice(7, 9), 16) / 255
        : 1
      : parseInt(hex.slice(1 + offset, 3 + offset), 16),
  );
const over = (ink: number[], fill: number[]) => ink.slice(0, 3).map((v, i) => v * ink[3] + fill[i] * (1 - ink[3]));
const luminance = (rgb: number[]) =>
  rgb
    .slice(0, 3)
    .map((v) => v / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
const contrast = (a: number[], b: number[]) => {
  const x = luminance(a),
    y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};
// Native node views report intrinsic widths; headless places placeholder advances but resolves text colors.
for (const scheme of ["light", "dark"] as const)
  test("ChipLines wraps below line height with readable contrast " + scheme, async () => {
    const app = await start();
    await app.setColorScheme(scheme);
    await app.press("Lines");
    const boxes = [1, 2, 3, 4, 5].map((n) => app.layout(`id:editable-chip:Quote-${n}: release notes`)!);
    for (const box of boxes) expect(box.height).toBe(24);
    let border: string | undefined;
    try {
      border = app.spanStyle("text:Theme border").color!;
    } catch (error) {
      if (!String(error).includes("no span matches") && !String(error).includes("ERR_NSH_TEST_UNSUPPORTED"))
        throw error;
    }
    if (border) {
      const fill = rgba(app.viewStyle("id:editable-chip:Quote-1: release notes")!.backgroundColor!);
      const field = rgba(app.viewStyle("id:composer:frame")!.backgroundColor!);
      const edge = over(rgba(border), fill);
      expect(Math.max(contrast(field, fill), contrast(field, edge))).toBeGreaterThan(1.15);
      expect(
        contrast(
          fill,
          rgba(app.spanStyle("id:editable-chip:Quote-1: release notes >> text:Quote-1: release notes").color!),
        ),
      ).toBeGreaterThan(4.5);
    }
    let native = false;
    try {
      await app.screenshot();
      native = true;
    } catch (error) {
      if (!String(error).includes("a screenshot needs a real platform")) throw error;
    }
    if (native) {
      const tops = [...new Set(boxes.map((b) => b.y))];
      expect(tops.length).toBeGreaterThan(1);
      for (let i = 1; i < tops.length; i++) expect(tops[i] - tops[i - 1]).toBe(28);
      expect(app.layout("id:composer:editor")!.height).toBe((tops.length + 2) * 28 + 16);
    }
  });
