// Synthetic pointer cancellation verifies draft widths roll back; native dragging is checked separately.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject synthetic `app.touch` multi-pointer input (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("FilesViewer ColumnsResize: cancelled pointer movement restores the original width", async () => {
  using app = await open("./fixtures/files-columns.tsx", { width: 700, height: 700, platform: "macos" });
  const target = "role:adjustable[Resize acme column]";
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target, position: { x: 2, y: 100 } },
        { type: "move", position: { x: 42, y: 100 } },
        { type: "cancel" },
      ],
    },
  ]);
  expect(Math.round(app.layout("role:listbox[acme]")!.width)).toBe(176);
  await app.drag(target, { x: 40, y: 0 });
  expect(Math.round(app.layout("role:listbox[acme]")!.width)).toBe(216);
  await app.press(target);
  await app.keyboard.press("enter");
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target, position: { x: 2, y: 100 } },
        { type: "move", position: { x: 82, y: 100 } },
      ],
    },
  ]);
  expect(Math.round(app.layout("role:listbox[acme]")!.width)).toBe(256);
  await app.keyboard.press("escape");
  expect(Math.round(app.layout("role:listbox[acme]")!.width)).toBe(176);
});
